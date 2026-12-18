//! Worktrees: list, add and remove. Git refuses to remove one with changes, and the app
//! never forces it. A worktree is not a security boundary.

use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf};

use serde_json::{Value, json};

use super::undo::{field, record};
use super::{Done, Repo, commit_id};

fn refused(why: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidInput, why.to_owned())
}

/// Git does not accept the \\?\ form that canonicalize returns on Windows.
/// A share keeps its two slashes: `\\?\UNC\host\share` becomes `\\host\share`.
pub(super) fn plain_text(text: &str) -> String {
    if let Some(share) = text.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{share}");
    }
    text.strip_prefix(r"\\?\").unwrap_or(text).to_owned()
}

#[cfg(test)]
mod tests {
    use super::plain_text;

    #[test]
    fn drops_the_extended_prefix_and_keeps_a_share_name() {
        assert_eq!(plain_text(r"\\?\C:\work\tree"), r"C:\work\tree");
        assert_eq!(plain_text(r"\\?\UNC\host\share\tree"), r"\\host\share\tree");
        assert_eq!(plain_text(r"D:\plain"), r"D:\plain");
    }
}

fn plain(path: &Path) -> String {
    plain_text(&path.to_string_lossy())
}

fn home() -> Option<PathBuf> {
    ["USERPROFILE", "HOME"]
        .iter()
        .filter_map(std::env::var_os)
        .find_map(|home| std::fs::canonicalize(home).ok())
}

impl Repo {
    /// Folder, commit, branch or `null`, and whether it is the main folder.
    pub async fn worktrees(&self) -> io::Result<Vec<Value>> {
        self.required().await?;
        let listed = self.run(&["worktree", "list", "--porcelain", "-z"]).await?;
        let mut found = Vec::new();
        let mut current: Option<Value> = None;
        for line in listed.split(|byte| *byte == 0) {
            let line = String::from_utf8_lossy(line);
            if line.is_empty() {
                found.extend(current.take());
                continue;
            }
            let (key, value) = line.split_once(' ').unwrap_or((&line, ""));
            match key {
                "worktree" => {
                    found.extend(current.take());
                    current = Some(json!({
                        "folder": value,
                        "commit": null,
                        "branch": null,
                        "main": found.is_empty(),
                    }));
                }
                "HEAD" => {
                    if let Some(tree) = current.as_mut() {
                        tree["commit"] = value.into();
                    }
                }
                "branch" => {
                    if let Some(tree) = current.as_mut() {
                        tree["branch"] = value.strip_prefix("refs/heads/").unwrap_or(value).into();
                    }
                }
                _ => {}
            }
        }
        found.extend(current);
        Ok(found)
    }

    /// The parent folder that new worktrees go in by default: `<parent>/<folder>-worktrees`.
    pub fn worktree_place(&self) -> String {
        let name = self
            .folder
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let parent = self.folder.parent().unwrap_or(&self.folder);
        plain(&parent.join(format!("{name}-worktrees")))
    }

    /// Checks a folder for a new worktree and returns it as Git should see it.
    fn worktree_folder(&self, folder: &str) -> io::Result<String> {
        let path = Path::new(folder);
        if !path.is_absolute()
            || path
                .components()
                .any(|part| matches!(part, Component::ParentDir | Component::CurDir))
        {
            return Err(refused("Pick a full folder path for the worktree."));
        }
        // The folder may not exist yet, so resolve the part that does.
        let mut existing = path;
        let mut rest = Vec::new();
        while !existing.exists() {
            rest.push(
                existing
                    .file_name()
                    .ok_or_else(|| refused("Pick another folder."))?,
            );
            existing = existing
                .parent()
                .ok_or_else(|| refused("Pick another folder."))?;
        }
        let mut resolved = std::fs::canonicalize(existing)?;
        resolved.extend(rest.iter().rev());
        if resolved.parent().is_none() {
            return Err(refused("A worktree cannot go at the top of a drive."));
        }
        if resolved.starts_with(&self.folder) {
            return Err(refused("A worktree cannot go inside the opened folder."));
        }
        if self
            .outside
            .iter()
            .any(|folder| resolved.starts_with(folder))
        {
            return Err(refused("A worktree cannot go inside the app data folder."));
        }
        if home().is_some_and(|home| resolved == home) {
            return Err(refused("A worktree cannot be the home folder itself."));
        }
        if resolved.exists()
            && (!resolved.is_dir() || std::fs::read_dir(&resolved)?.next().is_some())
        {
            return Err(refused(
                "Pick a folder that is empty or does not exist yet.",
            ));
        }
        let shown = plain(&resolved);
        // A relative path would make Git put the worktree inside the opened folder.
        if !Path::new(&shown).is_absolute() {
            return Err(refused("Pick a full folder path for the worktree."));
        }
        Ok(shown)
    }

    /// Adds a worktree for `branch`, or for a new branch `new` that starts at `branch`.
    pub async fn add_worktree(
        &self,
        folder: &str,
        branch: &str,
        new: Option<&str>,
    ) -> io::Result<Done> {
        self.expect(&["ready"]).await?;
        self.branch_commit(branch).await?;
        let target = self.worktree_folder(folder)?;
        let start = format!("refs/heads/{branch}");
        let mut args = vec!["worktree", "add", "-q"];
        match new {
            Some(new) => {
                self.branch_name(new).await?;
                args.extend(["-b", new, "--end-of-options", &target, &start]);
            }
            None => args.extend(["--end-of-options", &target, branch]),
        }
        self.run(&args).await?;
        Ok(Done::new(
            json!({ "folder": target }),
            record(
                "Added a worktree".to_owned(),
                json!({ "kind": "worktree_add", "folder": target, "branch": branch, "new": new }),
                json!({ "kind": "remove_worktree", "folder": target }),
            ),
        ))
    }

    /// The listed worktree in `folder`, as Git names it. Refuses the main folder.
    pub(super) async fn listed_worktree(&self, folder: &str) -> io::Result<String> {
        let wanted = std::fs::canonicalize(folder)
            .map_err(|_| io::Error::other("That worktree is not in the list."))?;
        let listed = self.worktrees().await?;
        let found = listed
            .iter()
            .find(|tree| {
                tree["folder"]
                    .as_str()
                    .and_then(|path| std::fs::canonicalize(path).ok())
                    .is_some_and(|path| path == wanted)
            })
            .ok_or_else(|| io::Error::other("That worktree is not in the list."))?;
        if found["main"] == true {
            return Err(io::Error::other("The main folder cannot be removed."));
        }
        Ok(field(found, "folder")?.to_owned())
    }

    /// Removes a worktree with no changes. Its branch and commits stay.
    pub async fn remove_worktree(&self, folder: &str) -> io::Result<Done> {
        self.expect(&["ready"]).await?;
        let folder = self.listed_worktree(folder).await?;
        let tree = self
            .worktrees()
            .await?
            .into_iter()
            .find(|tree| tree["folder"] == folder.as_str())
            .unwrap_or_default();
        let commit = tree["commit"].as_str().unwrap_or_default().to_owned();
        // Git deletes ignored files with the folder, and Undo cannot bring them back.
        let ignored = self
            .run(&["-C", &folder, "status", "--porcelain", "--ignored", "-z"])
            .await?;
        if ignored
            .split(|byte| *byte == 0)
            .any(|line| line.starts_with(b"!! "))
        {
            return Err(io::Error::other(
                "This worktree has ignored files that Git would delete. Move them out first.",
            ));
        }
        let saved = match commit_id(&commit) {
            Ok(()) => Some(self.hide(&commit).await?),
            Err(_) => None,
        };
        if let Err(error) = self.run(&["worktree", "remove", &folder]).await {
            if let Some(saved) = &saved {
                self.unhide(saved).await;
            }
            return Err(error);
        }
        Ok(Done::new(
            json!({ "saved": saved }),
            record(
                "Removed a worktree".to_owned(),
                json!({ "kind": "worktree_remove", "folder": folder }),
                json!({ "kind": "add_worktree", "folder": folder, "branch": tree["branch"], "commit": commit }),
            ),
        ))
    }

    /// Adds a removed worktree back, with the same folder and branch.
    pub(super) async fn readd_worktree(&self, inverse: &Value) -> io::Result<()> {
        self.expect(&["ready"]).await?;
        let target = self.worktree_folder(field(inverse, "folder")?)?;
        match inverse["branch"].as_str() {
            Some(branch) => {
                self.branch_commit(branch).await?;
                self.run(&["worktree", "add", "-q", "--end-of-options", &target, branch])
                    .await?;
            }
            None => {
                let commit = field(inverse, "commit")?;
                commit_id(commit)?;
                self.run(&[
                    "worktree",
                    "add",
                    "-q",
                    "--detach",
                    "--end-of-options",
                    &target,
                    commit,
                ])
                .await?;
            }
        }
        Ok(())
    }
}
