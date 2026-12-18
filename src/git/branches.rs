//! Local branches: list, create, switch and delete a merged one.

use std::collections::HashSet;
use std::io;

use serde_json::{Value, json};

use super::undo::record;
use super::{Done, Repo, commit_id};

impl Repo {
    /// Every local branch, with the current one marked.
    pub async fn branches(&self) -> io::Result<Vec<Value>> {
        self.required().await?;
        let merged: HashSet<String> = if self.has_commit().await {
            self.text(&[
                "for-each-ref",
                "--merged",
                "HEAD",
                "--format=%(refname)",
                "refs/heads/",
            ])
            .await?
            .lines()
            .map(str::to_owned)
            .collect()
        } else {
            HashSet::new()
        };
        let listed = self
            .text(&[
                "for-each-ref",
                "--format=%(refname)%1f%(objectname)%1f%(HEAD)%1f%(worktreepath)%1f%(committerdate:unix)%1e",
                "refs/heads/",
            ])
            .await?;
        Ok(listed
            .split('\u{1e}')
            .filter_map(|line| {
                let mut part = line.trim_start().split('\u{1f}');
                let full = part.next()?;
                let name = full.strip_prefix("refs/heads/")?;
                let (commit, mark, worktree) = (part.next()?, part.next()?, part.next()?);
                let time = part.next()?.parse::<i64>().unwrap_or(0);
                Some(json!({
                    "name": name,
                    "commit": commit,
                    "current": mark == "*",
                    "worktree": (!worktree.is_empty()).then_some(worktree),
                    "merged": merged.contains(full),
                    "time": time,
                }))
            })
            .collect())
    }

    /// Creates a branch at `start`, or at the current commit.
    pub async fn create_branch(&self, name: &str, start: Option<&str>) -> io::Result<Done> {
        self.expect(&["ready", "detached"]).await?;
        self.branch_name(name).await?;
        let commit = match start {
            Some(start) => {
                commit_id(start)?;
                start.to_owned()
            }
            None => self.head().await?,
        };
        self.run(&["branch", "--end-of-options", name, &commit])
            .await?;
        Ok(Done::new(
            json!({ "name": name, "commit": commit }),
            record(
                format!("Created branch {name}"),
                json!({ "kind": "branch_create", "name": name, "start": start }),
                json!({ "kind": "delete_branch", "name": name, "commit": commit }),
            ),
        ))
    }

    /// Git refuses a switch that would lose work. Changes it can carry come along.
    pub async fn switch(&self, name: &str) -> io::Result<Done> {
        self.expect(&["ready", "detached"]).await?;
        self.branch_commit(name).await?;
        let from = self.current().await;
        // Leaving a detached HEAD can orphan its commits, so keep them first.
        if from.is_none() && self.has_commit().await {
            let head = self.head().await?;
            self.hide(&head).await?;
        }
        self.run(&["switch", "--no-guess", "--end-of-options", name])
            .await?;
        let carried = !self.entries().await?.is_empty();
        let facts = json!({ "branch": name, "carried": carried });
        // Going back to a commit with no branch is out of scope, so there is no inverse.
        let Some(from) = from else {
            return Ok(Done { facts, undo: None });
        };
        Ok(Done::new(
            facts,
            record(
                format!("Switched to {name}"),
                json!({ "kind": "switch", "name": name }),
                json!({ "kind": "switch", "to": from }),
            ),
        ))
    }

    /// Deletes a branch that is merged. A hidden ref keeps its commit.
    pub async fn delete_branch(&self, name: &str) -> io::Result<Done> {
        self.expect(&["ready"]).await?;
        let commit = self.branch_commit(name).await?;
        if self
            .current()
            .await
            .is_some_and(|current| current.eq_ignore_ascii_case(name))
        {
            return Err(io::Error::other(
                "This is the current branch. Switch to another branch first.",
            ));
        }
        let saved = self.hide(&commit).await?;
        if let Err(error) = self.run(&["branch", "-d", "--end-of-options", name]).await {
            self.unhide(&saved).await;
            return Err(error);
        }
        Ok(Done::new(
            json!({ "saved": saved }),
            record(
                format!("Deleted branch {name}"),
                json!({ "kind": "branch_delete", "name": name }),
                json!({ "kind": "create_branch", "name": name, "commit": commit }),
            ),
        ))
    }
}
