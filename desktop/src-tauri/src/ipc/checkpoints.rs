use crate::*;

/// One checkpoint operation at a time, because they share a private index.
#[derive(Default)]
pub(crate) struct History(pub(crate) tauri::async_runtime::Mutex<()>);

pub(crate) async fn checkpoints(app: &AppHandle, project: &str) -> Result<Checkpoints, String> {
    let git = discovery::find(Tool::Git).map_err(text)?;
    let data = app
        .path()
        .app_data_dir()
        .map_err(|_| "Could not find the app data folder.".to_owned())?;
    Checkpoints::open(&git, &data, Path::new(project))
        .await
        .map_err(text)
}

pub(crate) fn not_covered(skipped: Vec<messy_bun::checkpoints::Skipped>) -> Vec<Value> {
    skipped
        .into_iter()
        .map(|s| serde_json::json!({ "path": s.path, "reason": s.reason }))
        .collect()
}

#[tauri::command]
pub(crate) async fn list_checkpoints(
    app: AppHandle,
    history: State<'_, History>,
    project: String,
) -> Result<Vec<Value>, String> {
    let _one = history.0.lock().await;
    checkpoints(&app, &project)
        .await?
        .list()
        .await
        .map_err(text)
}

#[tauri::command]
pub(crate) async fn save_checkpoint(
    app: AppHandle,
    history: State<'_, History>,
    project: String,
    label: String,
) -> Result<Value, String> {
    let _one = history.0.lock().await;
    let saved = checkpoints(&app, &project)
        .await?
        .save(&label)
        .await
        .map_err(text)?;
    Ok(serde_json::json!({ "id": saved.id, "skipped": not_covered(saved.skipped) }))
}

#[tauri::command]
pub(crate) async fn compare_checkpoint(
    app: AppHandle,
    history: State<'_, History>,
    project: String,
    id: String,
) -> Result<Vec<Value>, String> {
    let _one = history.0.lock().await;
    checkpoints(&app, &project)
        .await?
        .compare(&id)
        .await
        .map_err(text)
}

/// The files that changed since the checkpoint, with the text on both sides.
#[tauri::command]
pub(crate) async fn review_changes(
    app: AppHandle,
    history: State<'_, History>,
    project: String,
    id: String,
    until: Option<String>,
) -> Result<Value, String> {
    let _one = history.0.lock().await;
    checkpoints(&app, &project)
        .await?
        .review(&id, until.as_deref())
        .await
        .map_err(text)
}

#[tauri::command]
pub(crate) async fn restore_checkpoint(
    app: AppHandle,
    history: State<'_, History>,
    project: String,
    id: String,
    files: Vec<String>,
) -> Result<Value, String> {
    let _one = history.0.lock().await;
    let done = checkpoints(&app, &project)
        .await?
        .restore(&id, Some(&files))
        .await
        .map_err(text)?;
    Ok(serde_json::json!({ "files": done.files, "skipped": not_covered(done.skipped) }))
}
