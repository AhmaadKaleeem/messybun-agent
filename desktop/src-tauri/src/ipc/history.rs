use crate::*;

#[tauri::command]
pub(crate) fn list_tasks(db: State<'_, Db>) -> Result<Vec<Value>, String> {
    db.lock()?.tasks().map_err(text)
}

#[tauri::command]
pub(crate) fn import_tasks(db: State<'_, Db>, tasks: Vec<Value>) -> Result<(), String> {
    db.lock()?.import(&tasks).map_err(text)
}

#[tauri::command]
pub(crate) fn save_decisions(
    db: State<'_, Db>,
    id: String,
    index: usize,
    skipped: bool,
) -> Result<(), String> {
    db.lock()?
        .set_review_skipped(&id, index, skipped)
        .map_err(text)
}

#[tauri::command]
pub(crate) fn delete_chat(db: State<'_, Db>, chat: String) -> Result<(), String> {
    db.lock()?.delete_chat(&chat).map_err(text)
}

#[tauri::command]
pub(crate) fn list_projects(db: State<'_, Db>) -> Result<Vec<Value>, String> {
    db.lock()?.projects().map_err(text)
}

#[tauri::command]
pub(crate) fn open_project(db: State<'_, Db>, path: String) -> Result<(), String> {
    if !Path::new(&path).is_dir() {
        return Err("Could not open that project folder.".to_owned());
    }
    db.lock()?.open_project(&path).map_err(text)
}

/// Deletes what Messy Bun saved for a folder: chats, instructions and notes, and its
/// version history. The folder itself is never touched.
#[tauri::command]
pub(crate) async fn delete_project(
    app: AppHandle,
    db: State<'_, Db>,
    history: State<'_, History>,
    path: String,
) -> Result<(), String> {
    let _one_at_a_time = history.0.lock().await;
    db.lock()?.delete_project_data(&path).map_err(text)?;
    let data = app
        .path()
        .app_data_dir()
        .map_err(|_| "Could not find the app data folder.".to_owned())?;
    messy_bun::checkpoints::forget(&data, Path::new(&path)).map_err(text)
}

#[tauri::command]
pub(crate) fn trust_folder(db: State<'_, Db>, path: String, level: u8) -> Result<(), String> {
    db.lock()?.set_trust(&path, level).map_err(text)
}

#[tauri::command]
pub(crate) fn list_rules(db: State<'_, Db>, path: String) -> Result<Vec<Value>, String> {
    db.lock()?.rules(&path).map_err(text)
}

#[tauri::command]
pub(crate) fn remove_rule(
    db: State<'_, Db>,
    path: String,
    provider: String,
    action: String,
) -> Result<(), String> {
    db.lock()?.forget(&path, &provider, &action).map_err(text)
}

#[tauri::command]
pub(crate) fn set_instructions(db: State<'_, Db>, path: String, instructions: String) -> Result<(), String> {
    db.lock()?
        .set_instructions(&path, &instructions)
        .map_err(text)
}
