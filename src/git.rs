//! The person's own Git repository: what changed, commits, earlier versions of a file.
//! Only the person reaches this. Nothing here contacts a remote.

use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::AsyncReadExt;
use tokio::time::timeout;

use crate::process::{Spec, redact, start};

mod branches;
mod going_back;
mod merge;
mod names;
mod stash;
mod tags;
mod undo;
mod worktrees;

pub use undo::reversed;

/// What a write action did. `undo` is the record that `Repo::reverse` takes to undo it.
#[derive(Debug)]
pub struct Done {
    pub facts: Value,
    pub undo: Option<Value>,
}

impl Done {
    fn new(facts: Value, undo: Value) -> Self {
        Self {
            facts,
            undo: Some(undo),
        }
    }
}

/// Git's two status letters for a file that still needs a decision.
const CONFLICTS: &[([u8; 2], &str)] = &[
    (*b"UU", "both changed"),
    (*b"AA", "both added"),
    (*b"DD", "both deleted"),
    (*b"DU", "deleted by us"),
    (*b"UD", "deleted by them"),
    (*b"AU", "added by us"),
    (*b"UA", "added by them"),
];

const MAX_OUTPUT: u64 = 8 * 1024 * 1024;
const MAX_SHOWN: usize = 200 * 1024;
/// A project's commit hooks may run its tests.
const LIMIT: Duration = Duration::from_secs(600);

/// Any of these would point the commands at some other repository or staging area.
const REDIRECTS: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_NAMESPACE",
];

pub struct Repo {
    git: PathBuf,
    folder: PathBuf,
    /// Folders where a worktree may never go, such as the app data folder.
    outside: Vec<PathBuf>,
}

struct Entry {
    path: String,
    /// Git's two status letters: the staging area, then the folder.
    code: [u8; 2],
}

impl Repo {
    pub async fn open(git: &Path, folder: &Path) -> io::Result<Self> {
        if REDIRECTS
            .iter()
            .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
        {
            return Err(io::Error::other(
                "A Git location setting is set on this computer. Remove it and try again.",
            ));
        }
        Ok(Self {
            git: git.to_owned(),
            folder: std::fs::canonicalize(folder)?,
            outside: Vec::new(),
        })
    }

    /// No worktree may be added inside this folder.
    pub fn keep_out(mut self, folder: &Path) -> Self {
        self.outside
            .push(std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_owned()));
        self
    }

    /// Returns the output, or what Git and the project's hooks said when it failed.
    async fn run(&self, args: &[&str]) -> io::Result<Vec<u8>> {
        self.run_with(&["--literal-pathspecs"], args).await
    }

    /// For a command that takes no paths and that `--literal-pathspecs` breaks.
    /// `stash push --include-untracked` leaves new files behind with it (Git 2.55).
    async fn run_pathless(&self, args: &[&str]) -> io::Result<Vec<u8>> {
        self.run_with(&[], args).await
    }

    async fn run_with(&self, first: &[&str], args: &[&str]) -> io::Result<Vec<u8>> {
        let folder = self.folder.to_string_lossy();
        // Git does not accept the \\?\ form that canonicalize returns on Windows.
        let folder = worktrees::plain_text(&folder);
        let spec = Spec::new(&self.git, &folder)
            .args(first.iter().copied())
            .args([
                "--no-optional-locks",
                "-c",
                "core.fsmonitor=false",
                "-c",
                "core.quotepath=false",
            ])
            .args(args.iter().copied())
            .env("GIT_TERMINAL_PROMPT", "0");
        let mut run = start(&spec)?;
        drop(run.stdin()?);
        let mut stdout = run.stdout()?.take(MAX_OUTPUT);
        let mut stderr = run.stderr()?.take(64 * 1024);
        let work = async {
            let mut output = Vec::new();
            let mut errors = Vec::new();
            let (read, _) = tokio::join!(
                async {
                    stdout.read_to_end(&mut output).await?;
                    // Keep reading past the limit, or Git blocks on a full pipe and never ends.
                    tokio::io::copy(&mut stdout.into_inner(), &mut tokio::io::sink())
                        .await
                        .map(drop)
                },
                stderr.read_to_end(&mut errors)
            );
            read?;
            if run.wait().await?.success() {
                return Ok(output);
            }
            errors.extend_from_slice(&output);
            Err(io::Error::other(explain(&String::from_utf8_lossy(&errors))))
        };
        timeout(LIMIT, work)
            .await
            .map_err(|_| io::Error::new(ErrorKind::TimedOut, "Git took too long"))?
    }

    async fn text(&self, args: &[&str]) -> io::Result<String> {
        Ok(String::from_utf8_lossy(&self.run(args).await?).into_owned())
    }

    /// False when the folder is not tracked. An error when it is part of a larger repository.
    async fn tracked(&self) -> io::Result<bool> {
        let Ok(top) = self.text(&["rev-parse", "--show-toplevel"]).await else {
            return Ok(false);
        };
        let top = top.trim();
        if std::fs::canonicalize(top)? != self.folder {
            return Err(io::Error::other(format!(
                "This folder is part of a larger Git project. Open {top} to commit there."
            )));
        }
        Ok(true)
    }

    async fn required(&self) -> io::Result<()> {
        if self.tracked().await? {
            return Ok(());
        }
        Err(io::Error::other("This folder is not tracked by Git yet."))
    }

    async fn entries(&self) -> io::Result<Vec<Entry>> {
        let listed = self
            .run(&[
                "status",
                "--porcelain=v1",
                "-z",
                "--untracked-files=all",
                "--no-renames",
            ])
            .await?;
        Ok(listed
            .split(|byte| *byte == 0)
            .filter(|entry| entry.len() > 3)
            .map(|entry| Entry {
                code: [entry[0], entry[1]],
                path: String::from_utf8_lossy(&entry[3..]).into_owned(),
            })
            .collect())
    }

    async fn has_commit(&self) -> bool {
        self.run(&["rev-parse", "--verify", "-q", "HEAD"])
            .await
            .is_ok()
    }

    /// The full name of the current commit.
    async fn head(&self) -> io::Result<String> {
        Ok(self
            .text(&["rev-parse", "--verify", "-q", "HEAD"])
            .await
            .map_err(|_| io::Error::other("Make a first commit before this."))?
            .trim()
            .to_owned())
    }

    /// The current branch, or `None` when no branch is checked out.
    async fn current(&self) -> Option<String> {
        let name = self.text(&["symbolic-ref", "-q", "HEAD"]).await.ok()?;
        name.trim().strip_prefix("refs/heads/").map(str::to_owned)
    }

    /// The full name of what `name` points to, or `None` when it does not exist.
    async fn resolve(&self, name: &str) -> Option<String> {
        let id = self
            .text(&["rev-parse", "--verify", "-q", "--end-of-options", name])
            .await
            .ok()?;
        Some(id.trim().to_owned())
    }

    /// One of the states in M17: what the view allows depends on it.
    pub async fn state(&self) -> io::Result<&'static str> {
        if !self.tracked().await? {
            return Ok("untracked");
        }
        let dir = self.text(&["rev-parse", "--absolute-git-dir"]).await?;
        let dir = Path::new(dir.trim());
        let busy = [
            "rebase-merge",
            "rebase-apply",
            "CHERRY_PICK_HEAD",
            "BISECT_LOG",
        ];
        Ok(if busy.iter().any(|name| dir.join(name).exists()) {
            "other"
        } else if dir.join("MERGE_HEAD").exists() {
            "merging"
        } else if dir.join("REVERT_HEAD").exists() {
            "reverting"
        } else if !self.has_commit().await {
            "empty"
        } else if self.current().await.is_none() {
            "detached"
        } else {
            "ready"
        })
    }

    /// Refuses a folder Git does not track and a state that does not allow the action.
    async fn expect(&self, allowed: &[&str]) -> io::Result<&'static str> {
        self.required().await?;
        let state = self.state().await?;
        if allowed.contains(&state) {
            return Ok(state);
        }
        Err(io::Error::other(match state {
            "empty" => "Make a first commit before this.",
            "merging" => "Finish or stop the merge first.",
            "reverting" => "Finish or stop the revert first.",
            "detached" => "Switch to a branch first.",
            "other" => {
                "Another Git program has an operation in progress here. Finish it there first."
            }
            _ => "This is not possible while there is no merge or revert in progress.",
        }))
    }

    /// The files that still need a decision, with what each side did.
    async fn unmerged(&self) -> io::Result<Vec<Value>> {
        Ok(self
            .entries()
            .await?
            .into_iter()
            .filter_map(|entry| {
                let (_, kind) = CONFLICTS.iter().find(|(code, _)| *code == entry.code)?;
                Some(json!({ "path": entry.path, "kind": kind }))
            })
            .collect())
    }

    pub async fn status(&self) -> io::Result<Value> {
        if !self.tracked().await? {
            return Ok(
                json!({ "repository": false, "branch": null, "files": [], "hooks": false, "mergeHooks": false, "state": "untracked", "head": null }),
            );
        }
        let state = self.state().await?;
        let head = self.head().await.ok();
        // Fails in a detached state, which has no branch to name.
        let branch = self.text(&["symbolic-ref", "--short", "-q", "HEAD"]).await;
        let hooks = self.text(&["rev-parse", "--git-path", "hooks"]).await?;
        let hooks = self.folder.join(hooks.trim());
        let runs = [
            "pre-commit",
            "prepare-commit-msg",
            "commit-msg",
            "post-commit",
        ]
        .iter()
        .any(|name| hooks.join(name).is_file());
        // The view names these before Merge and Finish.
        let merge_hooks = [
            "pre-merge-commit",
            "commit-msg",
            "post-checkout",
            "post-merge",
        ]
        .iter()
        .any(|name| hooks.join(name).is_file());
        let files: Vec<Value> = self
            .entries()
            .await?
            .into_iter()
            .map(|entry| {
                let change = match entry.code {
                    [b'U', _] | [_, b'U'] | [b'A', b'A'] | [b'D', b'D'] => "conflict",
                    [b'?', _] | [b'A', _] => "added",
                    [b'D', _] | [_, b'D'] => "removed",
                    _ => "changed",
                };
                json!({ "path": entry.path, "change": change })
            })
            .collect();
        Ok(json!({
            "repository": true,
            "branch": branch.ok().map(|name| name.trim().to_owned()),
            "files": files,
            "hooks": runs,
            "mergeHooks": merge_hooks,
            "state": state,
            "head": head,
        }))
    }

    pub async fn init(&self) -> io::Result<()> {
        if self.tracked().await? {
            return Ok(());
        }
        self.run(&["init", "-q"]).await.map(drop)
    }

    /// Commits the named files as they are now. Everything else stays as it was.
    pub async fn commit(&self, message: &str, files: &[String]) -> io::Result<String> {
        self.required().await?;
        if message.trim().is_empty() || message.len() > 5000 {
            return Err(io::Error::other("Write a short message about the change."));
        }
        if files.is_empty() {
            return Err(io::Error::other("Tick at least one file."));
        }
        // Git commits a tracked file by name alone. A new one has to be added first.
        let new: Vec<String> = self
            .entries()
            .await?
            .into_iter()
            .filter(|entry| entry.code == *b"??" && files.contains(&entry.path))
            .map(|entry| entry.path)
            .collect();
        if !new.is_empty() {
            let mut args = vec!["add", "--"];
            args.extend(new.iter().map(String::as_str));
            self.run(&args).await?;
        }
        let mut args = vec!["commit", "-q", "-m", message, "--"];
        args.extend(files.iter().map(String::as_str));
        if let Err(error) = self.run(&args).await {
            if !new.is_empty() {
                let mut args = vec!["rm", "--cached", "-q", "--"];
                args.extend(new.iter().map(String::as_str));
                let _ = self.run(&args).await;
            }
            return Err(error);
        }
        Ok(self.text(&["rev-parse", "HEAD"]).await?.trim().to_owned())
    }

    /// The last fifty commits, newest first.
    pub async fn log(&self) -> io::Result<Vec<Value>> {
        if !self.tracked().await? || !self.has_commit().await {
            return Ok(Vec::new());
        }
        let listed = self
            .text(&["log", "-n", "50", "--format=%H%x1f%ct%x1f%an%x1f%s%x1e"])
            .await?;
        Ok(listed
            .split('\u{1e}')
            .filter_map(|record| {
                let mut fields = record.trim_start().split('\u{1f}');
                Some(json!({
                    "id": fields.next().filter(|id| !id.is_empty())?,
                    "time": fields.next()?.parse::<i64>().ok()?,
                    "author": fields.next()?,
                    "message": fields.next()?,
                }))
            })
            .collect())
    }

    /// The files a commit changed.
    pub async fn files(&self, id: &str) -> io::Result<Vec<Value>> {
        self.required().await?;
        commit_id(id)?;
        let listed = self
            .run(&[
                "diff-tree",
                "-r",
                "-z",
                "--root",
                "--no-commit-id",
                "--name-status",
                "--no-renames",
                "-m",
                "--first-parent",
                id,
            ])
            .await?;
        let mut parts = listed.split(|byte| *byte == 0).filter(|p| !p.is_empty());
        let mut changed = Vec::new();
        while let (Some(status), Some(path)) = (parts.next(), parts.next()) {
            let change = match status.first() {
                Some(b'A') => "added",
                Some(b'D') => "removed",
                _ => "changed",
            };
            changed.push(json!({ "path": String::from_utf8_lossy(path), "change": change }));
        }
        Ok(changed)
    }

    /// The difference in one file: in a commit, or not yet committed when `id` is `None`.
    pub async fn diff(&self, id: Option<&str>, path: &str) -> io::Result<String> {
        self.required().await?;
        let plain = ["--no-ext-diff", "--no-textconv", "--no-color"];
        let mut shown = match id {
            Some(id) => {
                commit_id(id)?;
                let mut args = vec!["show", "--format=", "-m", "--first-parent"];
                args.extend(plain);
                args.extend([id, "--", path]);
                self.text(&args).await?
            }
            None if self.has_commit().await => {
                let mut args = vec!["diff"];
                args.extend(plain);
                args.extend(["HEAD", "--", path]);
                self.text(&args).await?
            }
            None => String::new(),
        };
        // A new file is in no commit and in no staging area, so there is nothing to compare.
        if id.is_none() && shown.is_empty() {
            let new = self.entries().await?.into_iter().any(|entry| {
                entry.path == path && (entry.code[0] == b'?' || entry.code[0] == b'A')
            });
            if new {
                let bytes = std::fs::read(self.folder.join(path))?;
                shown = String::from_utf8_lossy(&bytes[..bytes.len().min(MAX_SHOWN)])
                    .lines()
                    .map(|line| format!("+{line}\n"))
                    .collect();
            }
        }
        let mut end = shown.len().min(MAX_SHOWN);
        while !shown.is_char_boundary(end) {
            end -= 1;
        }
        shown.truncate(end);
        Ok(shown)
    }

    /// Puts one file in the folder back to how a commit has it. The staging area is not touched.
    pub async fn put_back(&self, id: &str, path: &str) -> io::Result<()> {
        self.required().await?;
        commit_id(id)?;
        let source = format!("--source={id}");
        self.run(&["restore", &source, "--worktree", "--", path])
            .await
            .map(drop)
    }
}

/// Only a full commit name, so it can never be read as an option.
fn commit_id(id: &str) -> io::Result<()> {
    if matches!(id.len(), 40 | 64) && id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Ok(());
    }
    Err(io::Error::new(ErrorKind::InvalidInput, "Unknown commit"))
}

fn explain(said: &str) -> String {
    if said.contains("tell me who you are") {
        return "Git does not know your name yet. Set user.name and user.email in Git, then commit again."
            .to_owned();
    }
    let said = redact(said.trim());
    let lines: Vec<&str> = said.lines().collect();
    let tail = lines[lines.len().saturating_sub(8)..].join("\n");
    if tail.is_empty() {
        "Git refused this.".to_owned()
    } else {
        format!("Git refused this.\n{tail}")
    }
}
