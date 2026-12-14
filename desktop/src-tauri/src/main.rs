#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use messy_bun::accounts::{self, Provider};
use messy_bun::checkpoints::Checkpoints;
use messy_bun::codex::{TurnOptions, Update};
use messy_bun::discovery::{self, Tool};
use messy_bun::git::Repo;
use messy_bun::store::{ExecutionEvidence, NewRun, Store};
use messy_bun::{claude, codex, edits};
use serde_json::Value;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tokio::sync::oneshot;

/// Cancel handles for runs in progress, keyed by the UI's task ID.
#[derive(Default)]
struct Runs(Mutex<HashMap<String, oneshot::Sender<()>>>);

/// The history database, or why it could not be opened. No run starts without it.
struct Db(Result<Mutex<Store>, String>);

impl Db {
    fn open(app: &AppHandle) -> Self {
        let store = app
            .path()
            .app_data_dir()
            .map_err(|_| "Could not find the app data folder.".to_owned())
            .and_then(|folder| Store::open(&folder.join("messy-bun.db")).map_err(text))
            .and_then(|store| store.recover().map(|_| Mutex::new(store)).map_err(text));
        Self(store)
    }

    fn lock(&self) -> Result<MutexGuard<'_, Store>, String> {
        self.0
            .as_ref()
            .map_err(Clone::clone)?
            .lock()
            .map_err(|_| "History is unavailable.".to_owned())
    }
}

fn text(error: std::io::Error) -> String {
    error.to_string()
}

fn accounts_root(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map(|directory| directory.join("accounts"))
        .map_err(|_| "Could not find the app data folder.".to_owned())
}

fn profile(
    app: &AppHandle,
    provider: &str,
    account: &str,
) -> Result<(Provider, Option<PathBuf>), String> {
    let provider = Provider::parse(provider).map_err(text)?;
    let home = accounts::home(&accounts_root(app)?, provider, account).map_err(text)?;
    Ok((provider, home))
}

/// Rejects anything that could be read as a flag or is not a model name.
fn options(model: Option<String>, effort: Option<String>) -> Result<TurnOptions, String> {
    let model = model.filter(|model| !model.is_empty());
    let effort = effort.filter(|effort| !effort.is_empty());
    if let Some(model) = &model {
        let valid = model.len() <= 128
            && !model.starts_with('-')
            && model
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-._:[]/".contains(c));
        if !valid {
            return Err("That model name is not valid.".to_owned());
        }
    }
    // Providers add effort levels over time, so check the shape, not a fixed list.
    if let Some(effort) = &effort
        && !(effort.len() <= 32 && effort.chars().all(|c| c.is_ascii_lowercase()))
    {
        return Err("That effort level is not valid.".to_owned());
    }
    Ok(TurnOptions {
        model,
        effort,
        resume: None,
    })
}

#[tauri::command]
fn list_accounts(app: AppHandle) -> Result<Vec<Value>, String> {
    accounts::list(&accounts_root(&app)?).map_err(text)
}

#[tauri::command]
fn add_account(app: AppHandle, provider: String, name: String) -> Result<(), String> {
    let provider = Provider::parse(&provider).map_err(text)?;
    accounts::add(&accounts_root(&app)?, provider, &name)
        .map(|_| ())
        .map_err(text)
}

#[tauri::command]
fn remove_account(
    app: AppHandle,
    db: State<'_, Db>,
    provider: String,
    account: String,
) -> Result<(), String> {
    let provider = Provider::parse(&provider).map_err(text)?;
    accounts::validate(&account).map_err(text)?;
    db.lock()?
        .forget_account(provider.name(), &account)
        .map_err(text)?;
    accounts::remove(&accounts_root(&app)?, provider, &account).map_err(text)
}

#[tauri::command]
async fn account_status(
    app: AppHandle,
    provider: String,
    account: String,
) -> Result<String, String> {
    let (provider, home) = profile(&app, &provider, &account)?;
    let workspace = std::env::temp_dir();
    let status = match provider {
        Provider::Codex => {
            let executable = discovery::find(Tool::Codex).map_err(text)?;
            codex::probe(&executable, &workspace, home.as_deref())
                .await
                .map_err(text)?
                .label()
        }
        Provider::Claude => {
            let executable = discovery::find(Tool::Claude).map_err(text)?;
            if claude::signed_in(&executable, home.as_deref())
                .await
                .map_err(text)?
            {
                "signed in"
            } else {
                "signed out"
            }
        }
    };
    Ok(status.to_owned())
}

#[tauri::command]
async fn runtime_version(provider: String) -> Result<String, String> {
    let tool = match Provider::parse(&provider).map_err(text)? {
        Provider::Codex => Tool::Codex,
        Provider::Claude => Tool::Claude,
    };
    let executable = discovery::find(tool).map_err(text)?;
    discovery::version(&executable).await.map_err(text)
}

/// Shows a provider sign-in page in the person's own browser. No shell reads the address.
#[tauri::command]
fn open_sign_in(url: String) -> Result<(), String> {
    if !codex::sign_in_page(&url) {
        return Err("That is not a sign in page.".to_owned());
    }
    std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", &url])
        .spawn()
        .map(|_| ())
        .map_err(text)
}

/// Runs the provider's own sign-in with no window of its own. The app never sees the credentials.
/// One at a time: a new one, or `cancel_task("sign-in")`, ends the one before it.
#[tauri::command]
async fn sign_in(
    app: AppHandle,
    runs: State<'_, Runs>,
    provider: String,
    account: String,
    page: Channel<String>,
) -> Result<(), String> {
    let (provider, home) = profile(&app, &provider, &account)?;
    let tool = match provider {
        Provider::Codex => Tool::Codex,
        Provider::Claude => Tool::Claude,
    };
    let executable = discovery::find(tool).map_err(text)?;
    let (cancel, cancelled) = oneshot::channel();
    runs.0
        .lock()
        .map_err(|_| "Run state is unavailable.")?
        .insert("sign-in".to_owned(), cancel);
    let open = |url: &str| {
        let _ = page.send(url.to_owned());
        // The window offers the link too, so a browser that will not open is not fatal.
        let _ = open_sign_in(url.to_owned());
    };
    let run = async {
        match provider {
            Provider::Codex => codex::sign_in(&executable, home.as_deref(), open).await,
            Provider::Claude => claude::sign_in(&executable, home.as_deref(), open).await,
        }
    };
    tokio::select! {
        result = run => result.map_err(text),
        _ = cancelled => Err("cancelled".to_owned()),
    }
}

/// Runs the official winget package in a window the person can read and close.
#[tauri::command]
fn install_tool(provider: String) -> Result<(), String> {
    let tool = match Provider::parse(&provider).map_err(text)? {
        Provider::Codex => Tool::Codex,
        Provider::Claude => Tool::Claude,
    };
    let args = tool
        .install_args()
        .ok_or("That cannot be installed here.")?;
    let winget = discovery::find(Tool::Winget).map_err(text)?;
    // `cmd /K` keeps the window open so an error can still be read.
    let mut command = std::process::Command::new("cmd");
    command.arg("/K").arg(winget).args(args);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x10); // CREATE_NEW_CONSOLE
    command.spawn().map(|_| ()).map_err(text)
}

#[tauri::command]
async fn pick_folder(app: AppHandle) -> Option<String> {
    let folder = app.dialog().file().blocking_pick_folder()?;
    folder
        .into_path()
        .ok()
        .map(|path| path.display().to_string())
}

/// Plan, models and usage windows of one Claude account, as its own CLI reports them.
#[tauri::command]
async fn claude_overview(app: AppHandle, account: String) -> Result<Value, String> {
    let (_, home) = profile(&app, "claude", &account)?;
    let executable = discovery::find(Tool::Claude).map_err(text)?;
    claude::overview(&executable, home.as_deref())
        .await
        .map_err(text)
}

/// Usage windows from the selected Codex account's App Server.
#[tauri::command]
async fn codex_usage(app: AppHandle, account: String) -> Result<Value, String> {
    let (_, home) = profile(&app, "codex", &account)?;
    let executable = discovery::find(Tool::Codex).map_err(text)?;
    codex::usage(&executable, &std::env::temp_dir(), home.as_deref())
        .await
        .map_err(text)
}

#[tauri::command]
async fn git_available() -> bool {
    match discovery::find(Tool::Git) {
        Ok(git) => discovery::version(&git).await.is_ok(),
        Err(_) => false,
    }
}

/// Codex reports its models per account.
#[tauri::command]
async fn codex_models(app: AppHandle, account: String) -> Result<Vec<Value>, String> {
    let (_, home) = profile(&app, "codex", &account)?;
    let executable = discovery::find(Tool::Codex).map_err(text)?;
    codex::models(&executable, &std::env::temp_dir(), home.as_deref())
        .await
        .map_err(text)
}

#[allow(clippy::too_many_arguments)]
#[tauri::command]
async fn run_task(
    app: AppHandle,
    runs: State<'_, Runs>,
    db: State<'_, Db>,
    id: String,
    chat: String,
    question: String,
    provider: String,
    account: String,
    model: Option<String>,
    effort: Option<String>,
    project: String,
    prompt: String,
    on_output: Channel<String>,
    on_step: Channel<String>,
) -> Result<String, String> {
    let (provider, home) = profile(&app, &provider, &account)?;
    let mut options = options(model, effort)?;
    let path = Path::new(&project)
        .canonicalize()
        .map_err(|_| "Could not open that project folder.".to_owned())?;
    if !path.is_dir() {
        return Err("Select a project folder.".to_owned());
    }
    let request = NewRun {
        id: &id,
        chat: &chat,
        provider: provider.name(),
        account: &account,
        model: options.model.as_deref().unwrap_or_default(),
        effort: options.effort.as_deref().unwrap_or_default(),
        project: &project,
        prompt: &question,
        // Providers are read-only until M16 and M14 are qualified.
        may_write: false,
    };
    let (instructions, continuation) = {
        let store = db.lock()?;
        let continuation = store.continuation(&request).map_err(text)?;
        store.open_project(&project).map_err(text)?;
        let instructions = store.project_context(&project).map_err(text)?;
        // Record intent before launch, so a crash leaves evidence.
        store.begin(&request).map_err(text)?;
        (instructions, continuation)
    };
    options.resume = continuation.session;
    let instructions = if instructions.is_empty() {
        String::new()
    } else {
        format!("{instructions}\n\n")
    };
    let prompt = if continuation.context.is_empty() {
        format!("{instructions}{prompt}")
    } else {
        format!("{instructions}{}\n\n{prompt}", continuation.context)
    };
    let (cancel, cancelled) = oneshot::channel();
    runs.0
        .lock()
        .map_err(|_| "Run state is unavailable.")?
        .insert(id.clone(), cancel);
    let mut output = String::new();
    let mut written = Instant::now();
    let mut steps = Vec::new();
    let forward = |update: Update<'_>| match update {
        Update::Text(delta) => {
            let _ = on_output.send(delta.to_owned());
            output.push_str(delta);
            if written.elapsed() > Duration::from_secs(1) {
                written = Instant::now();
                // A missed partial save is repaired by the next one or by the final write.
                let _ = db
                    .lock()
                    .and_then(|store| store.output(&id, &output).map_err(text));
            }
        }
        Update::Step(line) => {
            if steps.len() < 200 {
                let _ = on_step.send(line.to_owned());
                steps.push(line.to_owned());
                let _ = db
                    .lock()
                    .and_then(|store| store.steps(&id, &steps).map_err(text));
            }
        }
        Update::CommandResult { status, exit_code } => {
            let _ = db.lock().and_then(|store| {
                store
                    .record_evidence(
                        &id,
                        &project,
                        ExecutionEvidence::NativeCommand { status, exit_code },
                    )
                    .map_err(text)
            });
        }
    };
    let run = async {
        match provider {
            Provider::Codex => {
                let executable = discovery::find(Tool::Codex)?;
                codex::inspect(
                    &executable,
                    &path,
                    home.as_deref(),
                    &options,
                    &prompt,
                    forward,
                )
                .await
            }
            Provider::Claude => {
                let executable = discovery::find(Tool::Claude)?;
                claude::inspect(
                    &executable,
                    &path,
                    home.as_deref(),
                    &options,
                    &prompt,
                    forward,
                )
                .await
            }
        }
    };
    // Dropping the run future kills the provider's whole process tree.
    let result = tokio::select! {
        result = run => result.map_err(text),
        _ = cancelled => Err("cancelled".to_owned()),
    };
    if let Ok(mut active) = runs.0.lock() {
        active.remove(&id);
    }
    let (status, session, error) = match &result {
        Ok(session) => ("completed", session.as_str(), ""),
        Err(error) if error == "cancelled" => ("cancelled", "", ""),
        Err(error) => ("failed", "", error.as_str()),
    };
    db.lock()?
        .finish(&id, status, &output, session, error)
        .map_err(text)?;
    result
}

#[tauri::command]
fn list_tasks(db: State<'_, Db>) -> Result<Vec<Value>, String> {
    db.lock()?.tasks().map_err(text)
}

#[tauri::command]
fn import_tasks(db: State<'_, Db>, tasks: Vec<Value>) -> Result<(), String> {
    db.lock()?.import(&tasks).map_err(text)
}

#[tauri::command]
fn save_decisions(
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
fn delete_chat(db: State<'_, Db>, chat: String) -> Result<(), String> {
    db.lock()?.delete_chat(&chat).map_err(text)
}

#[tauri::command]
fn list_projects(db: State<'_, Db>) -> Result<Vec<Value>, String> {
    db.lock()?.projects().map_err(text)
}

#[tauri::command]
fn open_project(db: State<'_, Db>, path: String) -> Result<(), String> {
    if !Path::new(&path).is_dir() {
        return Err("Could not open that project folder.".to_owned());
    }
    db.lock()?.open_project(&path).map_err(text)
}

#[tauri::command]
fn set_instructions(db: State<'_, Db>, path: String, instructions: String) -> Result<(), String> {
    db.lock()?
        .set_instructions(&path, &instructions)
        .map_err(text)
}

/// One checkpoint operation at a time, because they share a private index.
#[derive(Default)]
struct History(tauri::async_runtime::Mutex<()>);

async fn checkpoints(app: &AppHandle, project: &str) -> Result<Checkpoints, String> {
    let git = discovery::find(Tool::Git).map_err(text)?;
    let data = app
        .path()
        .app_data_dir()
        .map_err(|_| "Could not find the app data folder.".to_owned())?;
    Checkpoints::open(&git, &data, Path::new(project))
        .await
        .map_err(text)
}

fn not_covered(skipped: Vec<messy_bun::checkpoints::Skipped>) -> Vec<Value> {
    skipped
        .into_iter()
        .map(|s| serde_json::json!({ "path": s.path, "reason": s.reason }))
        .collect()
}

#[tauri::command]
async fn list_checkpoints(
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
async fn save_checkpoint(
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
async fn compare_checkpoint(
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

#[tauri::command]
async fn restore_checkpoint(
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

// The person's own repository. These share the history lock, so a checkpoint and a commit never overlap.
async fn repo(project: &str) -> Result<Repo, String> {
    let git = discovery::find(Tool::Git).map_err(text)?;
    Repo::open(&git, Path::new(project)).await.map_err(text)
}

#[tauri::command]
async fn git_status(history: State<'_, History>, project: String) -> Result<Value, String> {
    let _one = history.0.lock().await;
    repo(&project).await?.status().await.map_err(text)
}

#[tauri::command]
async fn git_init(history: State<'_, History>, project: String) -> Result<(), String> {
    let _one = history.0.lock().await;
    repo(&project).await?.init().await.map_err(text)
}

#[tauri::command]
async fn git_commit(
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
async fn git_log(history: State<'_, History>, project: String) -> Result<Vec<Value>, String> {
    let _one = history.0.lock().await;
    repo(&project).await?.log().await.map_err(text)
}

#[tauri::command]
async fn git_files(
    history: State<'_, History>,
    project: String,
    id: String,
) -> Result<Vec<Value>, String> {
    let _one = history.0.lock().await;
    repo(&project).await?.files(&id).await.map_err(text)
}

#[tauri::command]
async fn git_diff(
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
async fn git_put_back(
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
async fn apply_change(
    app: AppHandle,
    run: String,
    index: usize,
    project: String,
    file: String,
    old: String,
    new: String,
) -> Result<Value, String> {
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
    let done = edits::apply(Path::new(&project), &file, &old, &new).map_err(text)?;
    let decision =
        serde_json::json!({"kept":true,"file":file,"before":done.before,"after":done.after});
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
async fn undo_change(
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
    let after = decision["after"]
        .as_str()
        .ok_or("This Undo record has no saved file contents.")?;
    edits::revert(
        Path::new(&project),
        &file,
        decision["before"].as_str(),
        after,
    )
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

#[tauri::command]
fn cancel_task(runs: State<'_, Runs>, id: String) {
    if let Some(cancel) = runs.0.lock().ok().and_then(|mut active| active.remove(&id)) {
        let _ = cancel.send(());
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Runs::default())
        .manage(History::default())
        .setup(|app| {
            let db = Db::open(app.handle());
            app.manage(db);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_accounts,
            add_account,
            remove_account,
            list_checkpoints,
            save_checkpoint,
            compare_checkpoint,
            restore_checkpoint,
            git_status,
            git_init,
            git_commit,
            git_log,
            git_files,
            git_diff,
            git_put_back,
            account_status,
            sign_in,
            open_sign_in,
            install_tool,
            runtime_version,
            pick_folder,
            codex_models,
            claude_overview,
            codex_usage,
            git_available,
            run_task,
            cancel_task,
            apply_change,
            undo_change,
            list_tasks,
            import_tasks,
            save_decisions,
            delete_chat,
            list_projects,
            open_project,
            set_instructions
        ])
        .run(tauri::generate_context!())
        .expect("Failed to start Messy Bun Agent");
}
