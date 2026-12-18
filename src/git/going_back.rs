//! Going back: undo the last commit, go back to an earlier commit, revert one commit.
//! Each saves a hidden ref to the current commit first.

use std::io;

use serde_json::json;

use super::undo::record;
use super::{Done, Repo, commit_id};

impl Repo {
    /// The last commit goes away. Its changes stay in the folder and the staging area.
    pub async fn undo_commit(&self) -> io::Result<Done> {
        self.expect(&["ready"]).await?;
        let head = self.head().await?;
        let parent = self
            .resolve(&format!("{head}~1"))
            .await
            .ok_or_else(|| io::Error::other("The first commit cannot be undone."))?;
        let branch = self.current().await;
        let saved = self.hide(&head).await?;
        if let Err(error) = self.run(&["reset", "--soft", &parent]).await {
            self.unhide(&saved).await;
            return Err(error);
        }
        Ok(Done::new(
            json!({ "saved": saved }),
            record(
                "Undid the last commit".to_owned(),
                json!({ "kind": "undo_commit" }),
                json!({ "kind": "reset", "mode": "soft", "to": head, "from": parent, "branch": branch }),
            ),
        ))
    }

    /// Moves the branch back to an earlier commit. Git refuses when local work would be lost.
    pub async fn go_back(&self, commit: &str) -> io::Result<Done> {
        self.expect(&["ready"]).await?;
        commit_id(commit)?;
        let head = self.head().await?;
        if commit == head {
            return Err(io::Error::other("This is already the current commit."));
        }
        if self
            .run(&["merge-base", "--is-ancestor", commit, &head])
            .await
            .is_err()
        {
            return Err(io::Error::other(
                "That commit is not an earlier commit on this branch.",
            ));
        }
        let branch = self.current().await;
        let saved = self.hide(&head).await?;
        if let Err(error) = self.run(&["reset", "--keep", commit]).await {
            self.unhide(&saved).await;
            return Err(error);
        }
        Ok(Done::new(
            json!({ "saved": saved }),
            record(
                "Went back to an earlier commit".to_owned(),
                json!({ "kind": "go_back", "commit": commit }),
                json!({ "kind": "reset", "mode": "keep", "to": head, "from": commit, "branch": branch }),
            ),
        ))
    }

    /// Makes one new commit that undoes `commit`. A conflict leaves the `reverting` state.
    pub async fn revert(&self, commit: &str) -> io::Result<Done> {
        self.expect(&["ready"]).await?;
        commit_id(commit)?;
        let parents = self
            .text(&["rev-list", "--parents", "-n", "1", commit])
            .await?;
        if parents.split_whitespace().count() > 2 {
            return Err(io::Error::other(
                "A merge commit cannot be reverted here. It needs a choice of which side to keep, and this view does not offer that yet.",
            ));
        }
        let head = self.head().await?;
        let branch = self.current().await;
        let saved = self.hide(&head).await?;
        if let Err(error) = self.run(&["revert", "--no-edit", commit]).await {
            if self.state().await? == "reverting" {
                let conflicts = self.unmerged().await?;
                let facts = json!({ "state": "reverting", "conflicts": conflicts, "said": error.to_string(), "saved": saved });
                return Ok(Done { facts, undo: None });
            }
            self.unhide(&saved).await;
            return Err(error);
        }
        let after = self.head().await?;
        Ok(Done::new(
            json!({ "state": "ready", "commit": after, "saved": saved }),
            record(
                "Reverted a commit".to_owned(),
                json!({ "kind": "revert", "commit": commit }),
                json!({ "kind": "revert", "to": head, "from": after, "branch": branch }),
            ),
        ))
    }
}
