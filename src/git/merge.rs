//! Merge a branch and review conflicts: take ours, take theirs, abort and finish.
//! The same review works for a revert that stopped on a conflict.

use std::io::{self, ErrorKind};

use serde_json::{Value, json};

use super::undo::record;
use super::{Done, Repo};

const IN_PROGRESS: &[&str] = &["merging", "reverting"];

impl Repo {
    /// Fast forwards when Git can. A conflict or a refused hook leaves the `merging` state.
    pub async fn merge(&self, name: &str) -> io::Result<Done> {
        self.expect(&["ready"]).await?;
        self.branch_commit(name).await?;
        let head = self.head().await?;
        let branch = self.current().await;
        let saved = self.hide(&head).await?;
        let source = format!("refs/heads/{name}");
        if let Err(error) = self
            .run(&[
                "merge",
                "--no-edit",
                "-m",
                &format!("Merge branch '{name}'"),
                "--end-of-options",
                &source,
            ])
            .await
        {
            if self.state().await? == "merging" {
                let conflicts = self.unmerged().await?;
                let facts = json!({ "state": "merging", "conflicts": conflicts, "said": error.to_string(), "saved": saved });
                return Ok(Done { facts, undo: None });
            }
            self.unhide(&saved).await;
            return Err(error);
        }
        let after = self.head().await?;
        let facts = json!({ "state": "ready", "conflicts": [], "commit": after });
        if after == head {
            self.unhide(&saved).await;
            return Ok(Done { facts, undo: None });
        }
        Ok(Done::new(
            facts,
            record(
                format!("Merged {name}"),
                json!({ "kind": "merge", "name": name }),
                json!({ "kind": "reset", "mode": "keep", "to": head, "from": after, "branch": branch }),
            ),
        ))
    }

    /// The files that need a decision during a merge or revert.
    pub async fn conflicts(&self) -> io::Result<Vec<Value>> {
        self.expect(IN_PROGRESS).await?;
        self.unmerged().await
    }

    /// Takes one side's version of a file in conflict. A side that deleted the file removes it.
    pub async fn take(&self, path: &str, side: &str) -> io::Result<Done> {
        self.expect(IN_PROGRESS).await?;
        let flag = match side {
            "ours" => "--ours",
            "theirs" => "--theirs",
            _ => return Err(io::Error::new(ErrorKind::InvalidInput, "Unknown side")),
        };
        let kind = self
            .unmerged()
            .await?
            .into_iter()
            .find(|file| file["path"] == path)
            .and_then(|file| file["kind"].as_str().map(str::to_owned))
            .ok_or_else(|| io::Error::other("That file has no decision to make."))?;
        let deleted = matches!(
            (side, kind.as_str()),
            ("ours", "deleted by us" | "both deleted")
                | ("theirs", "deleted by them" | "both deleted")
        );
        let missing = matches!(
            (side, kind.as_str()),
            ("ours", "added by them") | ("theirs", "added by us")
        );
        if missing {
            return Err(io::Error::other("That side has no version of this file."));
        }
        if deleted {
            self.run(&["rm", "-q", "--", path]).await?;
        } else {
            self.run(&["checkout", flag, "--", path]).await?;
            self.run(&["add", "--", path]).await?;
        }
        let label = if side == "ours" {
            format!("Kept mine in {path}")
        } else {
            format!("Took theirs in {path}")
        };
        Ok(Done::new(
            json!({}),
            record(
                label,
                json!({ "kind": "take", "path": path, "side": side }),
                json!({ "kind": "unresolve", "path": path, "conflict": kind }),
            ),
        ))
    }

    /// Stops the merge or revert. The folder goes back to how it was before it started.
    pub async fn abort(&self) -> io::Result<Done> {
        let state = self.expect(IN_PROGRESS).await?;
        let (command, label) = if state == "merging" {
            ("merge", "Stopped merging")
        } else {
            ("revert", "Stopped reverting")
        };
        self.run(&[command, "--abort"]).await?;
        Ok(Done::new(
            json!({ "state": self.state().await? }),
            record(
                label.to_owned(),
                json!({ "kind": "abort" }),
                json!({ "kind": "restore" }),
            ),
        ))
    }

    /// Commits the merge or revert once every file has a decision. Hooks run.
    pub async fn finish(&self) -> io::Result<Done> {
        let state = self.expect(IN_PROGRESS).await?;
        if !self.unmerged().await?.is_empty() {
            return Err(io::Error::other("Decide each file first."));
        }
        if state == "reverting" && self.run(&["diff", "--cached", "--quiet"]).await.is_ok() {
            return Err(io::Error::other(
                "Your choices leave every file as it is, so there is nothing to commit. Press Stop reverting.",
            ));
        }
        let head = self.head().await?;
        let branch = self.current().await;
        let saved = self.hide(&head).await?;
        if let Err(error) = self.run(&["commit", "--no-edit", "-q"]).await {
            self.unhide(&saved).await;
            return Err(error);
        }
        let after = self.head().await?;
        let label = if state == "merging" {
            "Finished the merge"
        } else {
            "Finished the revert"
        };
        Ok(Done::new(
            json!({ "commit": after, "saved": saved }),
            record(
                label.to_owned(),
                json!({ "kind": "finish" }),
                json!({ "kind": "reset", "mode": "keep", "to": head, "from": after, "branch": branch }),
            ),
        ))
    }
}
