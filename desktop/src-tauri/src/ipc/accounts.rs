use crate::*;

#[tauri::command]
pub(crate) fn list_accounts(app: AppHandle) -> Result<Vec<Value>, String> {
    accounts::list(&accounts_root(&app)?).map_err(text)
}

#[tauri::command]
pub(crate) fn add_account(app: AppHandle, provider: String, name: String) -> Result<(), String> {
    let provider = Provider::parse(&provider).map_err(text)?;
    accounts::add(&accounts_root(&app)?, provider, &name)
        .map(|_| ())
        .map_err(text)
}

#[tauri::command]
pub(crate) fn remove_account(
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
pub(crate) fn account_rules(db: State<'_, Db>) -> Result<Vec<Value>, String> {
    db.lock()?.all_rules().map_err(text)
}

#[tauri::command]
pub(crate) fn set_account_rules(
    db: State<'_, Db>,
    provider: String,
    account: String,
    priority: i64,
    group: String,
    projects: Vec<String>,
    models: Vec<String>,
) -> Result<(), String> {
    let provider = Provider::parse(&provider).map_err(text)?;
    if account != accounts::DEFAULT {
        accounts::validate(&account).map_err(text)?;
    }
    if !(-1000..=1000).contains(&priority) || group.chars().count() > 32 {
        return Err(
            "Use a priority from -1000 to 1000 and a group of 32 characters or fewer.".to_owned(),
        );
    }
    if projects.len() > 50 || models.len() > 50 {
        return Err("Limit an account to 50 folders and 50 models.".to_owned());
    }
    let rules = Rules {
        priority,
        group,
        projects,
        models,
    };
    db.lock()?
        .set_account_rules(provider.name(), &account, &rules)
        .map_err(text)
}

#[tauri::command]
pub(crate) fn accounts_off(db: State<'_, Db>, project: String) -> Result<Vec<Value>, String> {
    db.lock()?.accounts_off(&project).map_err(text)
}

#[tauri::command]
pub(crate) fn set_account_off(
    db: State<'_, Db>,
    provider: String,
    account: String,
    project: String,
    off: bool,
) -> Result<(), String> {
    let provider = Provider::parse(&provider).map_err(text)?;
    if account != accounts::DEFAULT {
        accounts::validate(&account).map_err(text)?;
    }
    db.lock()?
        .set_account_off(provider.name(), &account, &project, off)
        .map_err(text)
}

#[tauri::command]
pub(crate) async fn account_status(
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
            claude::sign_in_state(&executable, home.as_deref())
                .await
                .map_err(text)?
        }
    };
    Ok(status.to_owned())
}

#[tauri::command]
pub(crate) async fn runtime_version(provider: String) -> Result<String, String> {
    let tool = match Provider::parse(&provider).map_err(text)? {
        Provider::Codex => Tool::Codex,
        Provider::Claude => Tool::Claude,
    };
    let executable = discovery::find(tool).map_err(text)?;
    discovery::version(&executable).await.map_err(text)
}

pub(crate) fn open_page(url: &str) -> Result<(), String> {
    let system = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or("Could not find the Windows browser launcher.")?;
    std::process::Command::new(system.join("System32/rundll32.exe"))
        .current_dir(std::env::temp_dir())
        .args(["url.dll,FileProtocolHandler", url])
        .spawn()
        .map(|_| ())
        .map_err(text)
}

/// Shows a provider sign-in page in the person's own browser. No shell reads the address.
#[tauri::command]
pub(crate) fn open_sign_in(url: String) -> Result<(), String> {
    if !codex::sign_in_page(&url) {
        return Err("That is not a sign in page.".to_owned());
    }
    open_page(&url)
}

/// Runs the provider's own sign-in with no window of its own. The app never sees the credentials.
/// One at a time: a new one, or `cancel_task("sign-in")`, ends the one before it.
#[tauri::command]
pub(crate) async fn sign_in(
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
            // Claude Code opens its own page.
            Provider::Claude => claude::sign_in(&executable, home.as_deref()).await,
        }
    };
    tokio::select! {
        result = run => result.map_err(text),
        _ = cancelled => Err("cancelled".to_owned()),
    }
}

/// Runs the official winget package in a window the person can read and close.
#[tauri::command]
pub(crate) async fn install_tool(
    provider: String,
    installer: State<'_, Installer>,
) -> Result<(), String> {
    let _active = installer
        .0
        .try_lock()
        .map_err(|_| "An installation is already running.")?;
    let tool = match Provider::parse(&provider).map_err(text)? {
        Provider::Codex => Tool::Codex,
        Provider::Claude => Tool::Claude,
    };
    let args = tool
        .install_args()
        .ok_or("That cannot be installed here.")?;
    let winget = discovery::find(Tool::Winget).map_err(text)?;
    let mut command = tokio::process::Command::new(winget);
    command.args(args).current_dir(std::env::temp_dir());
    #[cfg(windows)]
    command.creation_flags(0x10); // CREATE_NEW_CONSOLE
    let status = command.status().await.map_err(text)?;
    if !status.success() {
        return Err(format!(
            "Windows could not finish the installation ({status})."
        ));
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn pick_folder(app: AppHandle) -> Option<String> {
    let folder = app.dialog().file().blocking_pick_folder()?;
    folder
        .into_path()
        .ok()
        .map(|path| path.display().to_string())
}

/// Plan, models and usage windows of one Claude account, as its own CLI reports them.
#[tauri::command]
pub(crate) async fn claude_overview(app: AppHandle, account: String) -> Result<Value, String> {
    let (_, home) = profile(&app, "claude", &account)?;
    let executable = discovery::find(Tool::Claude).map_err(text)?;
    claude::overview(&executable, home.as_deref())
        .await
        .map_err(text)
}

/// Usage windows from the selected Codex account's App Server.
#[tauri::command]
pub(crate) async fn codex_usage(app: AppHandle, account: String) -> Result<Value, String> {
    let (_, home) = profile(&app, "codex", &account)?;
    let executable = discovery::find(Tool::Codex).map_err(text)?;
    codex::usage(&executable, &std::env::temp_dir(), home.as_deref())
        .await
        .map_err(text)
}

#[tauri::command]
pub(crate) async fn git_available() -> bool {
    match discovery::find(Tool::Git) {
        Ok(git) => discovery::version(&git).await.is_ok(),
        Err(_) => false,
    }
}

/// Codex reports its models per account.
#[tauri::command]
pub(crate) async fn codex_models(app: AppHandle, account: String) -> Result<Vec<Value>, String> {
    let (_, home) = profile(&app, "codex", &account)?;
    let executable = discovery::find(Tool::Codex).map_err(text)?;
    codex::models(&executable, &std::env::temp_dir(), home.as_deref())
        .await
        .map_err(text)
}
