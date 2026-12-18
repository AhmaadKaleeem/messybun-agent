//! Saves aside (Git stash). A save is always picked by its commit name.

use std::io::{self, ErrorKind};

use serde_json::{Value, json};

use super::undo::record;
use super::{Done, Repo, commit_id};

fn unknown() -> io::Error {
    io::Error::other("That save is no longer in the list.")
}

impl Repo {
    /// Newest first: commit, index, time and text of each save.
    pub async fn stashes(&self) -> io::Result<Vec<Value>> {
        self.required().await?;
        if self.resolve("refs/stash").await.is_none() {
            return Ok(Vec::new());
        }
        let listed = self
            .text(&["stash", "list", "--format=%gd%x1f%H%x1f%ct%x1f%gs%x1e"])
            .await?;
        Ok(listed
            .split('\u{1e}')
            .filter_map(|line| {
                let mut part = line.trim_start().split('\u{1f}');
                let index = part
                    .next()?
                    .strip_prefix("stash@{")?
                    .strip_suffix('}')?
                    .parse::<u64>()
                    .ok()?;
                Some(json!({
                    "commit": part.next()?,
                    "index": index,
                    "time": part.next()?.parse::<i64>().unwrap_or(0),
                    "text": part.next()?,
                }))
            })
            .collect())
    }

    /// The `stash@{n}` and text of a save, found right before it is used.
    async fn find_stash(&self, commit: &str) -> io::Result<(u64, String)> {
        commit_id(commit)?;
        let found = self
            .stashes()
            .await?
            .into_iter()
            .find(|save| save["commit"] == commit)
            .ok_or_else(unknown)?;
        let index = found["index"].as_u64().ok_or_else(unknown)?;
        Ok((index, found["text"].as_str().unwrap_or_default().to_owned()))
    }

    /// Saves staged, unstaged and new files aside. Ignored files stay.
    pub async fn stash_save(&self, text: &str) -> io::Result<Done> {
        self.expect(&["ready"]).await?;
        let text = text.trim();
        if text.len() > 500 || text.chars().any(char::is_control) {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "Write a short note on one line.",
            ));
        }
        let text = if text.is_empty() { "Saved aside" } else { text };
        if self.entries().await?.is_empty() {
            return Err(io::Error::other("There is nothing to save aside."));
        }
        let before = self.resolve("refs/stash").await;
        self.run_pathless(&["stash", "push", "--include-untracked", "-q", "-m", text])
            .await?;
        let commit = self.resolve("refs/stash").await.ok_or_else(unknown)?;
        if Some(&commit) == before.as_ref() {
            return Err(io::Error::other("There is nothing to save aside."));
        }
        Ok(Done::new(
            json!({ "commit": commit }),
            record(
                "Saved work aside".to_owned(),
                json!({ "kind": "stash_save", "text": text }),
                json!({ "kind": "stash_pop", "commit": commit }),
            ),
        ))
    }

    /// Brings a save back, staged files staged. The save stays in the list.
    pub async fn stash_apply(&self, commit: &str) -> io::Result<Done> {
        self.expect(&["ready"]).await?;
        self.find_stash(commit).await?;
        let undo = record(
            "Applied a save".to_owned(),
            json!({ "kind": "stash_apply", "commit": commit }),
            json!({ "kind": "restore" }),
        );
        if let Err(error) = self.run(&["stash", "apply", "--index", "-q", commit]).await {
            let conflicts = self.unmerged().await?;
            if conflicts.is_empty() {
                return Err(error);
            }
            // Unmerged entries would block every later action. Clear them and keep the
            // markers in the files. Undo in Recent actions restores the files.
            self.run(&["reset", "-q"]).await?;
            let said = format!(
                "{} The files have conflict markers. Edit them, or press Undo in Recent actions.",
                error
            );
            let facts =
                json!({ "state": self.state().await?, "conflicts": conflicts, "said": said });
            return Ok(Done::new(facts, undo));
        }
        Ok(Done::new(
            json!({ "state": "ready", "conflicts": [] }),
            undo,
        ))
    }

    /// Drops a save. A hidden ref keeps it, so it can come back.
    pub async fn stash_drop(&self, commit: &str) -> io::Result<Done> {
        self.expect(&["ready"]).await?;
        let (index, text) = self.find_stash(commit).await?;
        let saved = self.hide(commit).await?;
        // Hiding takes a few Git calls. Look again so a save made meanwhile is not dropped.
        if self.find_stash(commit).await?.0 != index {
            self.unhide(&saved).await;
            return Err(unknown());
        }
        let name = format!("stash@{{{index}}}");
        if let Err(error) = self.run(&["stash", "drop", "-q", &name]).await {
            self.unhide(&saved).await;
            return Err(error);
        }
        Ok(Done::new(
            json!({ "saved": saved }),
            record(
                "Deleted a save".to_owned(),
                json!({ "kind": "stash_drop", "commit": commit }),
                json!({ "kind": "stash_store", "commit": commit, "text": text }),
            ),
        ))
    }

    /// Puts a dropped save back in the list.
    pub(super) async fn stash_store(&self, commit: &str, text: &str) -> io::Result<()> {
        self.expect(&["ready"]).await?;
        commit_id(commit)?;
        if self.find_stash(commit).await.is_ok() {
            return Err(io::Error::other("That save is already in the list."));
        }
        self.run(&["stash", "store", "-q", "-m", text, commit])
            .await
            .map(drop)
    }
}
