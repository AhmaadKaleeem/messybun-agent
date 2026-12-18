//! Git commands for the Commits view (M17). Only the renderer calls them, after a click.
//! Every command takes `project` (the folder path) and holds the History lock.
//! Write commands refuse while a run that may write is running in the project, save a
//! checkpoint first when they change files, and keep an Undo record in the database.
//!
//! Errors are plain sentences (a string). Git's own words are untrusted text: show them as text.
//!
//! A write command returns its facts plus `action` (Undo record id or null) and
//! `checkpoint` (checkpoint id or null). Recent actions list the records; `git_reverse` undoes one.
//!
//! | Command | Inputs besides `project` | Returns |
//! |---|---|---|
//! | `git_status` | none | `{repository, branch, files:[{path, change}], hooks, mergeHooks, state, head}`. `state` is `untracked`, `empty`, `ready`, `detached`, `merging`, `reverting` or `other`. `head` is a full commit name or null |
//! | `git_branches` | none | `[{name, commit, current, worktree (folder or null), merged, time}]` |
//! | `git_branch_create` | `name`, `start` (commit or null for the current one) | `{name, commit, action, checkpoint}` |
//! | `git_switch` | `name` | `{branch, carried, action, checkpoint}`. `carried` is true when uncommitted changes came along |
//! | `git_branch_delete` | `name` | `{saved, action, checkpoint}`. `saved` is the hidden ref |
//! | `git_undo_commit` | none | `{saved, action, checkpoint}` |
//! | `git_go_back` | `commit` | `{saved, action, checkpoint}` |
//! | `git_revert` | `commit` | `{state, commit, saved, action, checkpoint}`, or on a conflict `{state: "reverting", conflicts, said, saved, action: null, checkpoint}` |
//! | `git_stashes` | none | `[{commit, index, time, text}]`, newest first |
//! | `git_stash_save` | `text` | `{commit, action, checkpoint}` |
//! | `git_stash_apply` | `commit` | `{state, conflicts:[{path, kind}], said?, action, checkpoint}` |
//! | `git_stash_drop` | `commit` | `{saved, action, checkpoint}` |
//! | `git_merge` | `name` | `{state: "ready", conflicts: [], commit, action, checkpoint}`, or `{state: "merging", conflicts, said, saved, action: null, checkpoint}` after a conflict or a refused hook |
//! | `git_conflicts` | none | `[{path, kind}]`. `kind` is `both changed`, `both added`, `both deleted`, `deleted by us`, `deleted by them`, `added by us` or `added by them` |
//! | `git_take` | `path`, `side` (`ours` or `theirs`) | `{action, checkpoint}` |
//! | `git_abort` | none | `{state, action, checkpoint}` |
//! | `git_finish` | none | `{commit, saved, action, checkpoint}` |
//! | `git_tags` | none | `[{name, commit, text (or null)}]` |
//! | `git_tag_create` | `name`, `commit`, `text` (or null for a light tag) | `{name, action, checkpoint}` |
//! | `git_tag_delete` | `name` | `{saved, action, checkpoint}` |
//! | `git_worktrees` | none | `{worktrees: [{folder, commit, branch (or null), main}], place}`. `place` is the default parent folder; add `/<branch>` |
//! | `git_worktree_add` | `folder`, `branch`, `newBranch` (or null) | `{folder, action, checkpoint}` |
//! | `git_worktree_remove` | `folder` | `{saved, action, checkpoint}` |
//! | `git_actions` | none | `[{id, time, label}]`, newest first, at most 100 |
//! | `git_reverse` | `id` (from `git_actions`) | `{action, checkpoint}` and the facts of the inverse. A restore also gives `files` and `skipped` |

use crate::*;

use super::checkpoints::not_covered;
use messy_bun::git::{Done, reversed};

const BUSY: &str = "An agent is changing files here. Git actions wait until it finishes.";

// The person's own repository. These share the history lock, so a checkpoint and a commit never overlap.
pub(crate) async fn repo(project: &str) -> Result<Repo, String> {
    let git = discovery::find(Tool::Git).map_err(text)?;
    Repo::open(&git, Path::new(project)).await.map_err(text)
}

/// The repository, with the app data folder closed to worktrees.
async fn guarded(app: &AppHandle, project: &str) -> Result<Repo, String> {
    let repo = repo(project).await?;
    Ok(match app.path().app_data_dir() {
        Ok(data) => repo.keep_out(&data),
        Err(_) => repo,
    })
}

/// Refuses while a run that may change files is running in the project.
fn idle(db: &Db, project: &str) -> Result<(), String> {
    if db.lock()?.writing_run(project).map_err(text)? {
        return Err(BUSY.to_owned());
    }
    Ok(())
}

/// Keeps the Undo record and returns the facts with its id.
fn keep(db: &Db, project: &str, done: Done, checkpoint: Option<String>) -> Result<Value, String> {
    let mut facts = match done.facts {
        Value::Object(_) => done.facts,
        _ => json!({}),
    };
    let action = match done.undo {
        Some(mut record) => {
            if let Some(id) = &checkpoint {
                record["checkpoint"] = id.as_str().into();
            }
            Some(db.lock()?.add_git_action(project, &record).map_err(text)?)
        }
        None => None,
    };
    facts["action"] = json!(action);
    facts["checkpoint"] = json!(checkpoint);
    Ok(facts)
}

/// One write action. A checkpoint is saved first when `point` names one. If it fails, Git does not run.
async fn write<F, Fut>(
    app: &AppHandle,
    project: &str,
    point: Option<&str>,
    act: F,
) -> Result<Value, String>
where
    F: FnOnce(Repo) -> Fut,
    Fut: std::future::Future<Output = std::io::Result<Done>>,
{
    let history = app.state::<History>();
    let _one = history.0.lock().await;
    let db = app.state::<Db>();
    idle(db.inner(), project)?;
    let checkpoint = match point {
        Some(label) => Some(
            checkpoints(app, project)
                .await?
                .save(label)
                .await
                .map_err(text)?
                .id,
        ),
        None => None,
    };
    let done = act(guarded(app, project).await?).await.map_err(text)?;
    keep(db.inner(), project, done, checkpoint)
}

#[tauri::command]
pub(crate) async fn git_branches(
    history: State<'_, History>,
    project: String,
) -> Result<Vec<Value>, String> {
    let _one = history.0.lock().await;
    repo(&project).await?.branches().await.map_err(text)
}

#[tauri::command]
pub(crate) async fn git_branch_create(
    app: AppHandle,
    project: String,
    name: String,
    start: Option<String>,
) -> Result<Value, String> {
    write(&app, &project, None, |repo| async move {
        repo.create_branch(&name, start.as_deref()).await
    })
    .await
}

#[tauri::command]
pub(crate) async fn git_switch(
    app: AppHandle,
    project: String,
    name: String,
) -> Result<Value, String> {
    write(
        &app,
        &project,
        Some("Before a branch switch"),
        |repo| async move { repo.switch(&name).await },
    )
    .await
}

#[tauri::command]
pub(crate) async fn git_branch_delete(
    app: AppHandle,
    project: String,
    name: String,
) -> Result<Value, String> {
    write(&app, &project, None, |repo| async move {
        repo.delete_branch(&name).await
    })
    .await
}

#[tauri::command]
pub(crate) async fn git_undo_commit(app: AppHandle, project: String) -> Result<Value, String> {
    write(&app, &project, None, |repo| async move {
        repo.undo_commit().await
    })
    .await
}

#[tauri::command]
pub(crate) async fn git_go_back(
    app: AppHandle,
    project: String,
    commit: String,
) -> Result<Value, String> {
    write(
        &app,
        &project,
        Some("Before going back"),
        |repo| async move { repo.go_back(&commit).await },
    )
    .await
}

#[tauri::command]
pub(crate) async fn git_revert(
    app: AppHandle,
    project: String,
    commit: String,
) -> Result<Value, String> {
    write(&app, &project, Some("Before a revert"), |repo| async move {
        repo.revert(&commit).await
    })
    .await
}

#[tauri::command]
pub(crate) async fn git_stashes(
    history: State<'_, History>,
    project: String,
) -> Result<Vec<Value>, String> {
    let _one = history.0.lock().await;
    repo(&project).await?.stashes().await.map_err(text)
}

#[tauri::command]
pub(crate) async fn git_stash_save(
    app: AppHandle,
    project: String,
    text: String,
) -> Result<Value, String> {
    write(
        &app,
        &project,
        Some("Before saving work aside"),
        |repo| async move { repo.stash_save(&text).await },
    )
    .await
}

#[tauri::command]
pub(crate) async fn git_stash_apply(
    app: AppHandle,
    project: String,
    commit: String,
) -> Result<Value, String> {
    write(
        &app,
        &project,
        Some("Before applying a save"),
        |repo| async move { repo.stash_apply(&commit).await },
    )
    .await
}

#[tauri::command]
pub(crate) async fn git_stash_drop(
    app: AppHandle,
    project: String,
    commit: String,
) -> Result<Value, String> {
    write(&app, &project, None, |repo| async move {
        repo.stash_drop(&commit).await
    })
    .await
}

#[tauri::command]
pub(crate) async fn git_merge(
    app: AppHandle,
    project: String,
    name: String,
) -> Result<Value, String> {
    write(&app, &project, Some("Before a merge"), |repo| async move {
        repo.merge(&name).await
    })
    .await
}

#[tauri::command]
pub(crate) async fn git_conflicts(
    history: State<'_, History>,
    project: String,
) -> Result<Vec<Value>, String> {
    let _one = history.0.lock().await;
    repo(&project).await?.conflicts().await.map_err(text)
}

#[tauri::command]
pub(crate) async fn git_take(
    app: AppHandle,
    project: String,
    path: String,
    side: String,
) -> Result<Value, String> {
    write(
        &app,
        &project,
        Some("Before taking one side"),
        |repo| async move { repo.take(&path, &side).await },
    )
    .await
}

#[tauri::command]
pub(crate) async fn git_abort(app: AppHandle, project: String) -> Result<Value, String> {
    write(
        &app,
        &project,
        Some("Before stopping a merge"),
        |repo| async move { repo.abort().await },
    )
    .await
}

#[tauri::command]
pub(crate) async fn git_finish(app: AppHandle, project: String) -> Result<Value, String> {
    write(
        &app,
        &project,
        None,
        |repo| async move { repo.finish().await },
    )
    .await
}

#[tauri::command]
pub(crate) async fn git_tags(
    history: State<'_, History>,
    project: String,
) -> Result<Vec<Value>, String> {
    let _one = history.0.lock().await;
    repo(&project).await?.tags().await.map_err(text)
}

#[tauri::command]
pub(crate) async fn git_tag_create(
    app: AppHandle,
    project: String,
    name: String,
    commit: String,
    text: Option<String>,
) -> Result<Value, String> {
    write(&app, &project, None, |repo| async move {
        repo.create_tag(&name, &commit, text.as_deref()).await
    })
    .await
}

#[tauri::command]
pub(crate) async fn git_tag_delete(
    app: AppHandle,
    project: String,
    name: String,
) -> Result<Value, String> {
    write(&app, &project, None, |repo| async move {
        repo.delete_tag(&name).await
    })
    .await
}

#[tauri::command]
pub(crate) async fn git_worktrees(
    history: State<'_, History>,
    project: String,
) -> Result<Value, String> {
    let _one = history.0.lock().await;
    let repo = repo(&project).await?;
    let worktrees = repo.worktrees().await.map_err(text)?;
    Ok(json!({ "worktrees": worktrees, "place": repo.worktree_place() }))
}

#[tauri::command]
pub(crate) async fn git_worktree_add(
    app: AppHandle,
    project: String,
    folder: String,
    branch: String,
    new_branch: Option<String>,
) -> Result<Value, String> {
    write(&app, &project, None, |repo| async move {
        repo.add_worktree(&folder, &branch, new_branch.as_deref())
            .await
    })
    .await
}

#[tauri::command]
pub(crate) async fn git_worktree_remove(
    app: AppHandle,
    project: String,
    folder: String,
) -> Result<Value, String> {
    write(&app, &project, None, |repo| async move {
        repo.remove_worktree(&folder).await
    })
    .await
}

#[tauri::command]
pub(crate) async fn git_actions(
    db: State<'_, Db>,
    history: State<'_, History>,
    project: String,
) -> Result<Vec<Value>, String> {
    let _one = history.0.lock().await;
    if repo(&project).await?.state().await.map_err(text)? == "untracked" {
        return Err("This folder is not tracked by Git yet.".to_owned());
    }
    db.lock()?.git_actions(&project).map_err(text)
}

/// A restore point covers the whole folder, so only the newest action may use it.
fn newest_only(newest: Option<i64>, id: i64) -> Result<(), String> {
    if newest == Some(id) {
        return Ok(());
    }
    Err("Later actions came after this one, so it cannot be undone safely. Undo the later actions first.".to_owned())
}

#[cfg(test)]
mod tests {
    use super::newest_only;

    #[test]
    fn only_the_newest_action_may_use_a_restore_point() {
        assert!(newest_only(Some(7), 7).is_ok());
        assert!(
            newest_only(Some(8), 7)
                .unwrap_err()
                .contains("Later actions")
        );
        assert!(newest_only(None, 7).is_err());
    }
}

/// Undoes one Recent action. A checkpoint is saved first. The record of the undo replaces it,
/// so undoing that runs the action again.
#[tauri::command]
pub(crate) async fn git_reverse(app: AppHandle, project: String, id: i64) -> Result<Value, String> {
    let history = app.state::<History>();
    let _one = history.0.lock().await;
    let db = app.state::<Db>();
    idle(db.inner(), &project)?;
    let record = db
        .lock()?
        .git_action(&project, id)
        .map_err(text)?
        .ok_or("This action is no longer in Recent actions.")?;
    // A restore point covers the whole folder, so only the newest action may use it.
    if record["inverse"]["kind"] == "restore" {
        let newest = db.lock()?.git_actions(&project).map_err(text)?;
        newest_only(newest.first().and_then(|first| first["id"].as_i64()), id)?;
    }
    let store = checkpoints(&app, &project).await?;
    let point = store.save("Before an undo").await.map_err(text)?.id;
    let done = if record["inverse"]["kind"] == "restore" {
        let saved = record["checkpoint"]
            .as_str()
            .ok_or("This action has no restore point, so it cannot be undone.")?;
        let restored = store.restore(saved, None).await.map_err(text)?;
        Done {
            facts: json!({ "files": restored.files, "skipped": not_covered(restored.skipped) }),
            undo: Some(reversed(&record)),
        }
    } else {
        guarded(&app, &project)
            .await?
            .reverse(&record)
            .await
            .map_err(text)?
    };
    db.lock()?.remove_git_action(&project, id).map_err(text)?;
    keep(db.inner(), &project, done, Some(point))
}

#[tauri::command]
pub(crate) async fn git_status(
    history: State<'_, History>,
    project: String,
) -> Result<Value, String> {
    let _one = history.0.lock().await;
    repo(&project).await?.status().await.map_err(text)
}

#[tauri::command]
pub(crate) async fn git_init(
    db: State<'_, Db>,
    history: State<'_, History>,
    project: String,
) -> Result<(), String> {
    let _one = history.0.lock().await;
    idle(db.inner(), &project)?;
    repo(&project).await?.init().await.map_err(text)
}

#[tauri::command]
pub(crate) async fn git_commit(
    db: State<'_, Db>,
    history: State<'_, History>,
    project: String,
    message: String,
    files: Vec<String>,
) -> Result<String, String> {
    let _one = history.0.lock().await;
    idle(db.inner(), &project)?;
    repo(&project)
        .await?
        .commit(&message, &files)
        .await
        .map_err(text)
}

#[tauri::command]
pub(crate) async fn git_log(
    history: State<'_, History>,
    project: String,
) -> Result<Vec<Value>, String> {
    let _one = history.0.lock().await;
    repo(&project).await?.log().await.map_err(text)
}

#[tauri::command]
pub(crate) async fn git_files(
    history: State<'_, History>,
    project: String,
    id: String,
) -> Result<Vec<Value>, String> {
    let _one = history.0.lock().await;
    repo(&project).await?.files(&id).await.map_err(text)
}

#[tauri::command]
pub(crate) async fn git_diff(
    history: State<'_, History>,
    project: String,
    id: Option<String>,
    file: String,
) -> Result<String, String> {
    let _one = history.0.lock().await;
    repo(&project)
        .await?
        .diff(id.as_deref(), &file)
        .await
        .map_err(text)
}

/// Saves a checkpoint first, so putting a file back can itself be undone.
#[tauri::command]
pub(crate) async fn git_put_back(
    app: AppHandle,
    db: State<'_, Db>,
    history: State<'_, History>,
    project: String,
    id: String,
    file: String,
) -> Result<(), String> {
    let _one = history.0.lock().await;
    idle(db.inner(), &project)?;
    let saved = checkpoints(&app, &project)
        .await?
        .save("Before putting a file back")
        .await
        .map_err(text)?;
    if saved.skipped.iter().any(|skipped| skipped.path == file) {
        return Err("Version history does not cover this file, so it was left alone.".to_owned());
    }
    repo(&project)
        .await?
        .put_back(&id, &file)
        .await
        .map_err(text)
}

#[tauri::command]
pub(crate) async fn apply_change(
    app: AppHandle,
    run: String,
    index: usize,
    project: String,
    file: String,
    // What the person approved: `old` and `new` for a text change, or `op` (`delete`, `rename`) and `to`.
    change: Value,
) -> Result<Value, String> {
    let field = |name: &str| change[name].as_str().map(str::to_owned);
    let (old, new) = (
        field("old").unwrap_or_default(),
        field("new").unwrap_or_default(),
    );
    let (op, to) = (field("op"), field("to"));
    let history = app.state::<History>();
    let _one = history.0.lock().await;
    let db = app.state::<Db>();
    db.lock()?
        .verify_completed_run(&run, &project)
        .map_err(text)?;
    // A missing checkpoint does not block a change the person approved: Undo still works.
    let saved = match checkpoints(&app, &project).await {
        Ok(store) => store
            .save(&format!("Before a change to {file}"))
            .await
            .is_ok(),
        Err(_) => false,
    };
    let store = db.lock()?;
    store.verify_completed_run(&run, &project).map_err(text)?;
    if store.file_review(&run, index).map_err(text)?.is_some() {
        return Err("This change already has a review decision.".to_owned());
    }
    let folder = Path::new(&project);
    let (done, decision) = match (op.as_deref(), to.as_deref()) {
        (Some("delete"), _) => {
            let done = edits::remove(folder, &file).map_err(text)?;
            let decision = serde_json::json!({"kept":true,"op":"delete","file":file,"before":done.before,"after":done.after});
            (done, decision)
        }
        (Some("rename"), Some(to)) => {
            edits::rename(folder, &file, to).map_err(text)?;
            let done = edits::Applied {
                before: None,
                after: String::new(),
            };
            let decision = serde_json::json!({"kept":true,"op":"rename","file":file,"to":to,"before":null,"after":""});
            (done, decision)
        }
        (Some(_), _) => return Err("Unknown change.".to_owned()),
        (None, _) => {
            let done = edits::apply(folder, &file, &old, &new).map_err(text)?;
            let decision = serde_json::json!({"kept":true,"file":file,"before":done.before,"after":done.after});
            (done, decision)
        }
    };
    let recorded = store
        .finish_file_review(
            &run,
            &project,
            index,
            Some(decision),
            ExecutionEvidence::FileKept(&file),
        )
        .is_ok();
    Ok(
        serde_json::json!({ "before": done.before, "after": done.after, "checkpoint": saved, "recorded": recorded }),
    )
}

#[tauri::command]
pub(crate) async fn undo_change(
    db: State<'_, Db>,
    history: State<'_, History>,
    run: String,
    index: usize,
    project: String,
    file: String,
) -> Result<bool, String> {
    let _one = history.0.lock().await;
    let store = db.lock()?;
    store.verify_completed_run(&run, &project).map_err(text)?;
    let decision = store
        .file_review(&run, index)
        .map_err(text)?
        .filter(|value| value["kept"] == true)
        .ok_or("This change has no saved Undo record.")?;
    if decision["file"].as_str().is_some_and(|saved| saved != file) {
        return Err("This Undo record belongs to another file.".to_owned());
    }
    let folder = Path::new(&project);
    match decision["op"].as_str() {
        Some("delete") => edits::restore(
            folder,
            &file,
            decision["before"]
                .as_str()
                .ok_or("This Undo record has no saved file contents.")?,
        ),
        Some("rename") => edits::unrename(
            folder,
            &file,
            decision["to"]
                .as_str()
                .ok_or("This Undo record has no new name.")?,
        ),
        _ => edits::revert(
            folder,
            &file,
            decision["before"].as_str(),
            decision["after"]
                .as_str()
                .ok_or("This Undo record has no saved file contents.")?,
        ),
    }
    .map_err(text)?;
    Ok(store
        .finish_file_review(
            &run,
            &project,
            index,
            None,
            ExecutionEvidence::FileRestored(&file),
        )
        .is_ok())
}
