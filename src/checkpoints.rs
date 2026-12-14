//! Local version history for a folder, with or without Git in it.
//! Each folder gets a private Git directory in the app data folder. The person's own
//! repository, staging area, history, config, hooks and filters are never used.
//! This is not a security boundary: it cannot undo anything done outside the folder.
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::timeout;

use crate::edits;
use crate::process::{Spec, start};

/// Larger files are left out and listed.
const MAX_FILE: u64 = 10 * 1024 * 1024;
const MAX_FILES: usize = 50_000;
const MAX_OUTPUT: u64 = 64 * 1024 * 1024;
const LIMIT: Duration = Duration::from_secs(300);

pub struct Checkpoints {
    git: PathBuf,
    store: PathBuf,
    folder: PathBuf,
}

/// A file that is not covered, or could not be restored, and why.
#[derive(Debug, PartialEq)]
pub struct Skipped {
    pub path: String,
    pub reason: String,
}

#[derive(Debug)]
pub struct Saved {
    pub id: String,
    pub skipped: Vec<Skipped>,
}

#[derive(Debug)]
pub struct Restored {
    pub files: Vec<String>,
    pub skipped: Vec<Skipped>,
    /// The checkpoint taken just before, so a restore can itself be undone.
    pub safety: String,
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidInput, message)
}

fn skip(path: &str, reason: impl Into<String>) -> Skipped {
    Skipped {
        path: path.to_owned(),
        reason: reason.into(),
    }
}

/// Judged by name only, so a secret kept under an ordinary name is still saved.
fn is_secret(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    let env = (name == ".env" || name.starts_with(".env."))
        && ![".example", ".sample", ".template"]
            .iter()
            .any(|end| name.ends_with(end));
    env || [".pem", ".key", ".pfx", ".p12", ".keystore"]
        .iter()
        .any(|end| name.ends_with(end))
        || matches!(
            name.as_str(),
            "id_rsa"
                | "id_ed25519"
                | ".npmrc"
                | ".pypirc"
                | ".netrc"
                | "credentials.json"
                | "secrets.json"
        )
}

/// True when the file or any folder above it, inside `folder`, is a link or junction.
fn is_linked(folder: &Path, relative: &str) -> bool {
    let mut path = folder.to_path_buf();
    relative.split('/').any(|part| {
        path.push(part);
        fs::symlink_metadata(&path).is_ok_and(|data| data.file_type().is_symlink())
    })
}

/// FNV-1a. It only has to give the same folder name for the same path every time.
fn key(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
    });
    format!("{hash:016x}")
}

fn replace(path: &Path, content: &[u8]) -> io::Result<()> {
    let parent = path.parent().ok_or_else(|| invalid("Bad file path."))?;
    fs::create_dir_all(parent)?;
    let temp = parent.join(format!(".messybun-{}.tmp", std::process::id()));
    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(content)?;
        if let Ok(data) = fs::metadata(path) {
            file.set_permissions(data.permissions())?;
        }
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

impl Checkpoints {
    /// `data` is the app's own folder. `git` is the path found by discovery.
    pub async fn open(git: &Path, data: &Path, folder: &Path) -> io::Result<Self> {
        let folder = folder.canonicalize()?;
        let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
        let is_home = home
            .and_then(|home| Path::new(&home).canonicalize().ok())
            .is_some_and(|home| home.starts_with(&folder));
        if !folder.is_dir() || folder.parent().is_none() || is_home {
            return Err(invalid(
                "Version history needs a project folder, not a drive or your home folder.",
            ));
        }
        fs::create_dir_all(data)?;
        let data = data.canonicalize()?;
        if data.starts_with(&folder) {
            return Err(invalid("This folder holds the app's own data."));
        }
        let name = folder.to_string_lossy().to_lowercase();
        let this = Self {
            git: git.to_path_buf(),
            store: data.join("checkpoints").join(key(&name)),
            folder,
        };
        fs::create_dir_all(this.store.join("hooks"))?;
        fs::write(this.store.join("empty"), "")?;
        if !this.store.join("git").join("HEAD").is_file() {
            this.git(&["init", "--quiet", "--template="], &[]).await?;
        }
        // Stops any .gitattributes in the folder from changing bytes on the way in or out.
        let info = this.store.join("git").join("info");
        fs::create_dir_all(&info)?;
        fs::write(
            info.join("attributes"),
            "* -text -filter -ident -working-tree-encoding\n",
        )?;
        Ok(this)
    }

    async fn git(&self, args: &[&str], input: &[u8]) -> io::Result<Vec<u8>> {
        let plain = |path: PathBuf| {
            // Git does not accept the \\?\ form that canonicalize returns on Windows.
            let text = path.to_string_lossy().into_owned();
            match text.strip_prefix(r"\\?\") {
                Some(rest) if !rest.starts_with("UNC\\") => rest.to_owned(),
                _ => text,
            }
        };
        let dir = plain(self.store.join("git"));
        let empty = plain(self.store.join("empty"));
        let folder = plain(self.folder.clone());
        let mut all = Vec::new();
        for setting in [
            "core.autocrlf=false".to_owned(),
            "core.safecrlf=false".to_owned(),
            "core.fsmonitor=false".to_owned(),
            "core.longpaths=true".to_owned(),
            "core.quotepath=false".to_owned(),
            format!("core.hooksPath={}", plain(self.store.join("hooks"))),
            format!("core.excludesFile={empty}"),
            format!("core.attributesFile={empty}"),
        ] {
            all.push("-c".to_owned());
            all.push(setting);
        }
        all.extend(args.iter().map(|arg| (*arg).to_owned()));
        let mut spec = Spec::new(&self.git, &folder).args(all);
        // Every variable Git reads for locations or config is set, so nothing inherited
        // can point these commands at the person's own repository.
        for (name, value) in [
            ("GIT_DIR", dir.clone()),
            ("GIT_COMMON_DIR", dir.clone()),
            ("GIT_WORK_TREE", folder.clone()),
            ("GIT_INDEX_FILE", format!("{dir}/index")),
            ("GIT_OBJECT_DIRECTORY", format!("{dir}/objects")),
            ("GIT_ALTERNATE_OBJECT_DIRECTORIES", String::new()),
            ("GIT_NAMESPACE", String::new()),
            ("GIT_CONFIG_GLOBAL", empty.clone()),
            ("GIT_CONFIG_SYSTEM", empty.clone()),
            ("GIT_CONFIG_NOSYSTEM", "1".to_owned()),
            ("GIT_CONFIG_COUNT", "0".to_owned()),
            ("GIT_CONFIG_PARAMETERS", String::new()),
            ("GIT_LITERAL_PATHSPECS", "1".to_owned()),
            ("GIT_AUTHOR_NAME", "Messy Bun".to_owned()),
            ("GIT_AUTHOR_EMAIL", "checkpoints@localhost".to_owned()),
            ("GIT_COMMITTER_NAME", "Messy Bun".to_owned()),
            ("GIT_COMMITTER_EMAIL", "checkpoints@localhost".to_owned()),
        ] {
            spec = spec.env(name, value);
        }
        let mut run = start(&spec)?;
        let mut stdin = run.stdin()?;
        let stdout = run.stdout()?;
        let stderr = run.stderr()?;
        let work = async {
            let send = async {
                // A command that reads nothing may close its input first.
                let _ = stdin.write_all(input).await;
                drop(stdin);
            };
            let mut output = Vec::new();
            let mut errors = Vec::new();
            let mut stdout = stdout.take(MAX_OUTPUT);
            let mut stderr = stderr.take(64 * 1024);
            let (_, read, _) = tokio::join!(
                send,
                stdout.read_to_end(&mut output),
                stderr.read_to_end(&mut errors)
            );
            read?;
            if !run.wait().await?.success() {
                let text = String::from_utf8_lossy(&errors);
                let line = text.lines().next().unwrap_or("Git failed");
                return Err(io::Error::other(format!("Version history failed. {line}")));
            }
            Ok(output)
        };
        timeout(LIMIT, work)
            .await
            .map_err(|_| io::Error::new(ErrorKind::TimedOut, "Version history took too long"))?
    }

    async fn line(&self, args: &[&str]) -> io::Result<String> {
        let output = self.git(args, &[]).await?;
        Ok(String::from_utf8_lossy(&output).trim().to_owned())
    }

    /// Records the folder as it is now in a fresh private index and returns the tree.
    async fn snapshot(&self) -> io::Result<(String, Vec<Skipped>)> {
        match fs::remove_file(self.store.join("git").join("index")) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let listed = self
            .git(&["ls-files", "-z", "--others", "--exclude-standard"], &[])
            .await?;
        let mut wanted = Vec::new();
        let mut skipped = Vec::new();
        let mut count = 0;
        for name in listed.split(|byte| *byte == 0).filter(|n| !n.is_empty()) {
            let Ok(path) = std::str::from_utf8(name) else {
                skipped.push(skip(&String::from_utf8_lossy(name), "Unreadable name"));
                continue;
            };
            if path.ends_with('/') {
                skipped.push(skip(path, "Another Git repository inside the folder"));
            } else if is_linked(&self.folder, path) {
                skipped.push(skip(path, "A link"));
            } else if is_secret(path) {
                skipped.push(skip(path, "May hold a secret"));
            } else if fs::metadata(self.folder.join(path)).is_ok_and(|data| data.len() > MAX_FILE) {
                skipped.push(skip(path, "Larger than 10 MB"));
            } else {
                count += 1;
                if count > MAX_FILES {
                    return Err(invalid(
                        "This folder has too many files for version history.",
                    ));
                }
                wanted.extend_from_slice(name);
                wanted.push(0);
            }
        }
        self.git(&["update-index", "--add", "-z", "--stdin"], &wanted)
            .await?;
        Ok((self.line(&["write-tree"]).await?, skipped))
    }

    pub async fn save(&self, label: &str) -> io::Result<Saved> {
        let (tree, skipped) = self.snapshot().await?;
        let id = self.record(&tree, label).await?;
        Ok(Saved { id, skipped })
    }

    async fn record(&self, tree: &str, label: &str) -> io::Result<String> {
        let label: String = label.chars().filter(|c| !c.is_control()).take(80).collect();
        let label = if label.trim().is_empty() {
            "Checkpoint"
        } else {
            label.trim()
        };
        let commit = self.line(&["commit-tree", tree, "-m", label]).await?;
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_millis();
        let short = commit.get(..8).unwrap_or(&commit);
        let id = format!("{millis:015}-{short}");
        let name = format!("refs/checkpoints/{id}");
        self.git(&["update-ref", &name, &commit], &[]).await?;
        Ok(id)
    }

    /// Newest first.
    pub async fn list(&self) -> io::Result<Vec<Value>> {
        let format = "--format=%(refname:lstrip=2)%00%(creatordate:unix)%00%(subject)";
        let output = self
            .git(
                &[
                    "for-each-ref",
                    "--sort=-refname",
                    format,
                    "refs/checkpoints",
                ],
                &[],
            )
            .await?;
        Ok(String::from_utf8_lossy(&output)
            .lines()
            .filter_map(|line| {
                let mut parts = line.split('\0');
                let id = parts.next()?;
                let time: i64 = parts.next()?.parse().ok()?;
                Some(json!({"id": id, "time": time, "label": parts.next()?}))
            })
            .collect())
    }

    async fn tree(&self, id: &str) -> io::Result<String> {
        let plain = !id.is_empty()
            && !id.starts_with('-')
            && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if !plain {
            return Err(invalid("Unknown checkpoint."));
        }
        let name = format!("refs/checkpoints/{id}^{{tree}}");
        self.line(&["rev-parse", "--verify", "--quiet", &name])
            .await
            .map_err(|_| invalid("Unknown checkpoint."))
    }

    /// The raw entries that turn tree `from` into tree `to`: (new mode, new blob, status, path).
    async fn difference(
        &self,
        from: &str,
        to: &str,
    ) -> io::Result<Vec<(String, String, u8, String)>> {
        let output = self
            .git(&["diff-tree", "-r", "-z", "--no-renames", from, to], &[])
            .await?;
        let mut parts = output.split(|byte| *byte == 0);
        let mut changes = Vec::new();
        while let (Some(header), Some(path)) = (parts.next(), parts.next()) {
            let header = String::from_utf8_lossy(header);
            let fields: Vec<&str> = header.split(' ').collect();
            let [_, mode, _, blob, status] = fields[..] else {
                return Err(io::Error::other("Version history gave an unknown answer"));
            };
            changes.push((
                mode.to_owned(),
                blob.to_owned(),
                status.bytes().next().unwrap_or_default(),
                String::from_utf8_lossy(path).into_owned(),
            ));
        }
        Ok(changes)
    }

    /// What has happened in the folder since the checkpoint.
    pub async fn compare(&self, id: &str) -> io::Result<Vec<Value>> {
        let then = self.tree(id).await?;
        let (now, _) = self.snapshot().await?;
        Ok(self
            .difference(&then, &now)
            .await?
            .into_iter()
            .map(|(_, _, status, path)| {
                let change = match status {
                    b'A' => "added",
                    b'D' => "removed",
                    _ => "changed",
                };
                json!({"path": path, "change": change})
            })
            .collect())
    }

    /// Puts back every changed file, or only those in `only`. The current state is saved first.
    pub async fn restore(&self, id: &str, only: Option<&[String]>) -> io::Result<Restored> {
        let then = self.tree(id).await?;
        let (now, mut skipped) = self.snapshot().await?;
        let safety = self.record(&now, "Before restore").await?;
        // Only what a restore would have touched is worth reporting.
        skipped.clear();
        let mut files = Vec::new();
        for (mode, blob, status, path) in self.difference(&now, &then).await? {
            if only.is_some_and(|only| !only.contains(&path)) {
                continue;
            }
            let target = match edits::resolve(&self.folder, &path) {
                Ok(target) if !is_linked(&self.folder, &path) => target,
                _ => {
                    skipped.push(skip(&path, "Not an ordinary file inside the folder"));
                    continue;
                }
            };
            // Not in the current snapshot yet present on disk: it was never saved.
            if status == b'A' && target.symlink_metadata().is_ok() {
                skipped.push(skip(&path, "The file there now is not in version history"));
                continue;
            }
            let done = if status == b'D' {
                fs::remove_file(&target)
            } else if mode.starts_with("100") {
                let content = self.git(&["cat-file", "blob", &blob], &[]).await?;
                replace(&target, &content)
            } else {
                Err(invalid("Not an ordinary file"))
            };
            match done {
                Ok(()) => files.push(path),
                Err(error) => skipped.push(skip(&path, error.to_string())),
            }
        }
        Ok(Restored {
            files,
            skipped,
            safety,
        })
    }
}
