use crate::*;

pub(crate) const NO_SANDBOX: &str = "Set up Codex's protected mode first. Open Codex on this computer and let it set up the Windows sandbox.";

#[tauri::command]
pub(crate) fn request_command(db: State<'_, Db>, project: String, line: String) -> Result<Value, String> {
    db.lock()?
        .request_person_command(&project, line.trim())
        .map_err(text)
}

#[tauri::command]
pub(crate) fn list_commands(db: State<'_, Db>, project: String) -> Result<Vec<Value>, String> {
    db.lock()?.command_requests(&project).map_err(text)
}

#[tauri::command]
pub(crate) fn deny_command(db: State<'_, Db>, id: String) -> Result<(), String> {
    db.lock()?
        .decide_person_command(&id, false)
        .map(drop)
        .map_err(text)
}

/// Runs a command the person has just approved, inside the sandbox, after a checkpoint.
/// `cancel_task` with the request's ID stops it.
#[tauri::command]
pub(crate) async fn run_command(
    app: AppHandle,
    runs: State<'_, Runs>,
    db: State<'_, Db>,
    history: State<'_, History>,
    id: String,
    project: String,
    on_output: Channel<String>,
) -> Result<Value, String> {
    if !commands::set_up() {
        return Err(NO_SANDBOX.to_owned());
    }
    let codex = discovery::find(Tool::Codex).map_err(text)?;
    {
        let _one = history.0.lock().await;
        // No checkpoint, no command. It also refuses a drive or the home folder.
        checkpoints(&app, &project)
            .await?
            .save("Before a command")
            .await
            .map_err(text)?;
    }
    let (folder, line) = db.lock()?.decide_person_command(&id, true).map_err(text)?;
    let (cancel, cancelled) = oneshot::channel();
    runs.0
        .lock()
        .map_err(|_| "Run state is unavailable.")?
        .insert(id.clone(), cancel);
    let spec = commands::sandboxed(&codex, Path::new(&folder), &line);
    // Dropping the run kills the command and everything it started.
    let result = tokio::select! {
        result = commands::run(&spec, |output| {
            let _ = on_output.send(output.to_owned());
        }) => result.map_err(text),
        _ = cancelled => Err("cancelled".to_owned()),
    };
    if let Ok(mut active) = runs.0.lock() {
        active.remove(&id);
    }
    let (status, code) = match &result {
        Ok(code) if *code == Some(0) => ("completed", *code),
        Ok(code) => ("failed", *code),
        Err(error) if error == "cancelled" => ("cancelled", None),
        Err(_) => ("failed", None),
    };
    db.lock()?.finish_command(&id, status, code).map_err(text)?;
    match result {
        Err(error) if error != "cancelled" => Err(error),
        _ => Ok(serde_json::json!({ "status": status, "exitCode": code })),
    }
}
