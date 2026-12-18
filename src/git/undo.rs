//! Undo records and hidden refs. A record names the action, its inputs and its inverse.
//! A hidden ref keeps a commit that an action moved away from safe from garbage collection.

use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use super::{Done, Repo, commit_id};

const HIDDEN: &str = "refs/messy-bun/undo/";
/// Hidden refs kept for each repository. The oldest goes first.
const KEPT: usize = 100;

fn unsafe_now() -> io::Error {
    io::Error::other("This can no longer be undone safely, because something changed since.")
}

/// A text field of a record.
pub(super) fn field<'a>(value: &'a Value, name: &str) -> io::Result<&'a str> {
    value[name]
        .as_str()
        .ok_or_else(|| io::Error::other("This Undo record is damaged."))
}

pub(super) fn record(label: String, action: Value, inverse: Value) -> Value {
    json!({ "label": label, "action": action, "inverse": inverse })
}

/// The record of an undo. Its own inverse is the action again.
pub fn reversed(record: &Value) -> Value {
    let label = record["label"].as_str().unwrap_or("an action");
    let mut chars = label.chars();
    let label = match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => String::new(),
    };
    json!({
        "label": format!("Undo of {label}"),
        "action": record["action"],
        "inverse": { "kind": "redo" },
    })
}

impl Repo {
    /// Saves a hidden ref to `object` and returns its name.
    pub(super) async fn hide(&self, object: &str) -> io::Result<String> {
        let start = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        for step in 0..16 {
            let name = format!("{HIDDEN}{:024}", start + step);
            // An empty old value makes Git refuse a name that is already in use.
            if self.run(&["update-ref", &name, object, ""]).await.is_ok() {
                self.trim_hidden().await?;
                return Ok(name);
            }
        }
        Err(io::Error::other("Could not save a hidden ref."))
    }

    /// Removes a hidden ref that the action did not need after all.
    pub(super) async fn unhide(&self, name: &str) {
        let _ = self.run(&["update-ref", "-d", name]).await;
    }

    async fn trim_hidden(&self) -> io::Result<()> {
        let listed = self
            .text(&["for-each-ref", "--format=%(refname)", HIDDEN])
            .await?;
        let mut names: Vec<&str> = listed.lines().collect();
        names.sort_unstable();
        for name in names.iter().take(names.len().saturating_sub(KEPT)) {
            self.run(&["update-ref", "-d", name]).await?;
        }
        Ok(())
    }

    /// Runs the action of a record again, with the inputs it had.
    async fn act(&self, action: &Value) -> io::Result<Done> {
        let text = |name: &str| field(action, name);
        let maybe = |name: &str| action[name].as_str();
        match text("kind")? {
            "branch_create" => self.create_branch(text("name")?, maybe("start")).await,
            "switch" => self.switch(text("name")?).await,
            "branch_delete" => self.delete_branch(text("name")?).await,
            "undo_commit" => self.undo_commit().await,
            "go_back" => self.go_back(text("commit")?).await,
            "revert" => self.revert(text("commit")?).await,
            "stash_save" => self.stash_save(text("text")?).await,
            "stash_apply" => self.stash_apply(text("commit")?).await,
            "stash_drop" => self.stash_drop(text("commit")?).await,
            "merge" => self.merge(text("name")?).await,
            "take" => self.take(text("path")?, text("side")?).await,
            "abort" => self.abort().await,
            "finish" => self.finish().await,
            "tag_create" => {
                self.create_tag(text("name")?, text("commit")?, maybe("text"))
                    .await
            }
            "tag_delete" => self.delete_tag(text("name")?).await,
            "worktree_add" => {
                // Undo keeps the new branch, so a redo uses it as it is.
                let (branch, new) = match maybe("new") {
                    Some(new) if self.branch_commit(new).await.is_ok() => (new, None),
                    new => (text("branch")?, new),
                };
                self.add_worktree(text("folder")?, branch, new).await
            }
            "worktree_remove" => self.remove_worktree(text("folder")?).await,
            _ => Err(io::Error::other("This Undo record is damaged.")),
        }
    }

    /// Runs the inverse of a record. The inverse `restore` needs a checkpoint, so the caller runs it.
    pub async fn reverse(&self, record: &Value) -> io::Result<Done> {
        let inverse = &record["inverse"];
        let text = |name: &str| field(inverse, name);
        match text("kind")? {
            "redo" => return self.act(&record["action"]).await,
            "delete_branch" => {
                let name = text("name")?;
                if self.branch_commit(name).await? != text("commit")? {
                    return Err(unsafe_now());
                }
                self.delete_branch(name).await?;
            }
            "create_branch" => {
                self.create_branch(text("name")?, Some(text("commit")?))
                    .await?;
            }
            "switch" => {
                self.switch(text("to")?).await?;
            }
            "reset" => self.reset_back(inverse).await?,
            "revert" => {
                let (to, from) = (text("to")?, text("from")?);
                commit_id(to)?;
                self.expect(&["ready"]).await?;
                let same_branch = self.current().await.as_deref() == inverse["branch"].as_str();
                if self.head().await? == from && same_branch {
                    self.reset_back(&json!({ "to": to, "from": from, "mode": "keep", "branch": inverse["branch"] }))
                        .await?;
                } else {
                    let done = self.revert(from).await?;
                    // A conflict leaves a revert to finish. It is not an undo yet.
                    if done.facts["state"] == "reverting" {
                        return Ok(done);
                    }
                }
            }
            "stash_pop" => {
                let commit = text("commit")?;
                let applied = self.stash_apply(commit).await?;
                // Like `git stash pop`: a save that conflicts stays in the list.
                if applied.facts["conflicts"]
                    .as_array()
                    .is_some_and(|c| !c.is_empty())
                {
                    return Err(io::Error::other(
                        "The save conflicts with newer changes. It stays in the list. Fix the files, then delete it.",
                    ));
                }
                self.stash_drop(commit).await?;
            }
            "stash_store" => self.stash_store(text("commit")?, text("text")?).await?,
            "unresolve" => self.unresolve(text("path")?, text("conflict")?).await?,
            "delete_tag" => {
                let name = text("name")?;
                self.tag_name(name).await?;
                if self.resolve(&format!("refs/tags/{name}")).await.as_deref()
                    != Some(text("object")?)
                {
                    return Err(unsafe_now());
                }
                self.run(&["tag", "-d", "--end-of-options", name]).await?;
            }
            "restore_tag" => {
                let (name, object) = (text("name")?, text("object")?);
                self.tag_name(name).await?;
                commit_id(object)?;
                self.run(&["update-ref", &format!("refs/tags/{name}"), object, ""])
                    .await?;
            }
            "remove_worktree" => {
                self.expect(&["ready"]).await?;
                let folder = self.listed_worktree(text("folder")?).await?;
                self.run(&["worktree", "remove", &folder]).await?;
            }
            "add_worktree" => self.readd_worktree(inverse).await?,
            "restore" => {
                return Err(io::Error::other(
                    "This undo needs the restore point that was saved before the action.",
                ));
            }
            _ => return Err(io::Error::other("This Undo record is damaged.")),
        }
        Ok(Done::new(json!({}), reversed(record)))
    }

    /// Puts a conflict back after a side was taken. `checkout -m` needs both sides, so a
    /// conflict where one side deleted the file comes back from Git's resolve-undo record.
    async fn unresolve(&self, path: &str, conflict: &str) -> io::Result<()> {
        self.expect(&["merging", "reverting"]).await?;
        // An old record must not overwrite a file that this merge never had a conflict in.
        let known = self
            .run(&["ls-files", "--resolve-undo", "-z", "--", path])
            .await?;
        if known.is_empty() {
            return Err(unsafe_now());
        }
        let kept = match conflict {
            "deleted by them" => Some("--ours"),
            "deleted by us" => Some("--theirs"),
            "both deleted" => None,
            _ => {
                self.run(&["checkout", "-m", "--", path]).await?;
                return Ok(());
            }
        };
        self.run(&["update-index", "--unresolve", "--", path])
            .await?;
        if let Some(side) = kept {
            self.run(&["checkout", side, "--", path]).await?;
        }
        Ok(())
    }

    /// Moves the branch back to `to`, only while it is still where the action left it.
    async fn reset_back(&self, inverse: &Value) -> io::Result<()> {
        let (to, from) = (field(inverse, "to")?, field(inverse, "from")?);
        let mode = match field(inverse, "mode")? {
            "soft" => "--soft",
            "keep" => "--keep",
            _ => return Err(io::Error::other("This Undo record is damaged.")),
        };
        commit_id(to)?;
        self.expect(&["ready"]).await?;
        if self.head().await? != from
            || self.current().await.as_deref() != inverse["branch"].as_str()
        {
            return Err(unsafe_now());
        }
        let saved = self.hide(from).await?;
        if let Err(error) = self.run(&["reset", mode, to]).await {
            self.unhide(&saved).await;
            return Err(error);
        }
        Ok(())
    }
}
