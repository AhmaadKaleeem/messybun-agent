#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use messy_bun::accounts::{self, Provider};
use messy_bun::checkpoints::Checkpoints;
use messy_bun::codex::{Ask, Policy, TurnOptions, Update};
use messy_bun::discovery::{self, Tool};
use messy_bun::git::Repo;
use messy_bun::process::redact;
use messy_bun::store::{ExecutionEvidence, NewRun, Rules, Store};
use messy_bun::{claude, codex, commands, edits};
use serde_json::{Value, json};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tokio::sync::{mpsc, oneshot};

mod ipc;
use ipc::checkpoints::{History, checkpoints};

/// Cancel handles for runs in progress, keyed by the UI's task ID.
#[derive(Default)]
struct Runs(Mutex<HashMap<String, oneshot::Sender<()>>>);

/// Questions a trusted turn is waiting on, keyed by question ID, with the run that asked.
/// A dropped sender means no.
#[derive(Default)]
struct Approvals(Mutex<HashMap<String, (String, oneshot::Sender<Verdict>)>>);

struct Verdict {
    allow: bool,
    always: bool,
}

#[derive(Default)]
struct Installer(tokio::sync::Mutex<()>);

/// The history database, or why it could not be opened. No run starts without it.
struct Db(Result<OpenHistory, String>);

struct OpenHistory {
    store: Mutex<Store>,
    _lock: File,
}

impl Db {
    fn open(app: &AppHandle) -> Self {
        let store = app
            .path()
            .app_data_dir()
            .map_err(|_| "Could not find the app data folder.".to_owned())
            .and_then(|folder| Self::open_folder(&folder));
        Self(store)
    }

    fn open_folder(folder: &Path) -> Result<OpenHistory, String> {
        std::fs::create_dir_all(folder).map_err(text)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(folder.join("messy-bun.db.lock"))
            .map_err(text)?;
        lock.try_lock().map_err(|error| match error {
            TryLockError::WouldBlock => "History is open in another Messy Bun window.".to_owned(),
            TryLockError::Error(error) => text(error),
        })?;
        let store = Store::open(&folder.join("messy-bun.db")).map_err(text)?;
        store.recover().map_err(text)?;
        Ok(OpenHistory {
            store: Mutex::new(store),
            _lock: lock,
        })
    }

    fn lock(&self) -> Result<MutexGuard<'_, Store>, String> {
        self.0
            .as_ref()
            .map_err(Clone::clone)?
            .store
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
        edits: false,
        ..Default::default()
    })
}

/// The Claude Code program and profile for a folder the person trusts.
fn trusted_claude(
    app: &AppHandle,
    db: &Db,
    account: &str,
    path: &str,
) -> Result<(PathBuf, Option<PathBuf>), String> {
    if db.lock()?.trust_level(path).map_err(text)? == 0 {
        return Err("Trust this folder first.".to_owned());
    }
    let (_, home) = profile(app, "claude", account)?;
    Ok((discovery::find(Tool::Claude).map_err(text)?, home))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Runs::default())
        .manage(Approvals::default())
        .manage(Installer::default())
        .manage(History::default())
        .setup(|app| {
            let db = Db::open(app.handle());
            app.manage(db);
            // The installer puts Node.js, with npm and npx, next to the app.
            if let Ok(resources) = app.path().resource_dir() {
                let node = resources.join("node");
                if node.join("node.exe").is_file() {
                    messy_bun::process::set_node_dir(node);
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ipc::accounts::list_accounts,
            ipc::accounts::add_account,
            ipc::accounts::remove_account,
            ipc::accounts::account_rules,
            ipc::accounts::set_account_rules,
            ipc::accounts::accounts_off,
            ipc::accounts::set_account_off,
            ipc::checkpoints::list_checkpoints,
            ipc::checkpoints::save_checkpoint,
            ipc::checkpoints::compare_checkpoint,
            ipc::checkpoints::restore_checkpoint,
            ipc::checkpoints::review_changes,
            ipc::run::end_review,
            ipc::git::git_status,
            ipc::git::git_init,
            ipc::git::git_commit,
            ipc::git::git_log,
            ipc::git::git_files,
            ipc::git::git_diff,
            ipc::git::git_put_back,
            ipc::git::git_branches,
            ipc::git::git_branch_create,
            ipc::git::git_switch,
            ipc::git::git_branch_delete,
            ipc::git::git_undo_commit,
            ipc::git::git_go_back,
            ipc::git::git_revert,
            ipc::git::git_stashes,
            ipc::git::git_stash_save,
            ipc::git::git_stash_apply,
            ipc::git::git_stash_drop,
            ipc::git::git_merge,
            ipc::git::git_conflicts,
            ipc::git::git_take,
            ipc::git::git_abort,
            ipc::git::git_finish,
            ipc::git::git_tags,
            ipc::git::git_tag_create,
            ipc::git::git_tag_delete,
            ipc::git::git_worktrees,
            ipc::git::git_worktree_add,
            ipc::git::git_worktree_remove,
            ipc::git::git_actions,
            ipc::git::git_reverse,
            ipc::accounts::account_status,
            ipc::accounts::sign_in,
            ipc::accounts::open_sign_in,
            ipc::accounts::install_tool,
            ipc::accounts::runtime_version,
            ipc::accounts::pick_folder,
            ipc::accounts::codex_models,
            ipc::accounts::claude_overview,
            ipc::accounts::codex_usage,
            ipc::accounts::git_available,
            ipc::commands::request_command,
            ipc::commands::list_commands,
            ipc::commands::deny_command,
            ipc::commands::run_command,
            ipc::run::run_task,
            ipc::run::cancel_task,
            ipc::git::apply_change,
            ipc::git::undo_change,
            ipc::history::list_tasks,
            ipc::history::import_tasks,
            ipc::history::save_decisions,
            ipc::history::delete_chat,
            ipc::history::list_projects,
            ipc::history::open_project,
            ipc::history::delete_project,
            ipc::history::set_instructions,
            ipc::history::trust_folder,
            ipc::history::list_rules,
            ipc::history::remove_rule,
            ipc::catalog::claude_servers,
            ipc::catalog::claude_server_sign_in,
            ipc::catalog::claude_server_add,
            ipc::catalog::provider_setup,
            ipc::catalog::catalog,
            ipc::catalog::install_plugin,
            ipc::catalog::plugin_action,
            ipc::catalog::open_connectors,
            ipc::catalog::connectors,
            ipc::catalog::open_connector,
            ipc::catalog::find_servers,
            ipc::context::context_usage,
            ipc::context::compact_chat,
            ipc::context::set_autocompact,
            ipc::context::summarize_chat,
            ipc::catalog::server_add,
            ipc::catalog::server_remove,
            ipc::catalog::connector_sign_in,
            ipc::catalog::connector_enable,
            ipc::run::answer_approval
        ])
        .run(tauri::generate_context!())
        .expect("Failed to start Messy Bun Agent");
}
