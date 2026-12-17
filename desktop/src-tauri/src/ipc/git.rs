use crate::*;

// The person's own repository. These share the history lock, so a checkpoint and a commit never overlap.
pub(crate) async fn repo(project: &str) -> Result<Repo, String> {
    let git = discovery::find(Tool::Git).map_err(text)?;
    Repo::open(&git, Path::new(project)).await.map_err(text)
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
pub(crate) async fn git_init(history: State<'_, History>, project: String) -> Result<(), String> {
    let _one = history.0.lock().await;
    repo(&project).await?.init().await.map_err(text)
}

#[tauri::command]
pub(crate) async fn git_commit(
    history: State<'_, History>,
    project: String,
    message: String,
    files: Vec<String>,
) -> Result<String, String> {
    let _one = history.0.lock().await;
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
    history: State<'_, History>,
    project: String,
    id: String,
    file: String,
) -> Result<(), String> {
    let _one = history.0.lock().await;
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
