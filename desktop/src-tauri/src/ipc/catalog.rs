use super::accounts::open_page;
use crate::*;

/// The provider's own page to connect Gmail, Drive and other services.
#[tauri::command]
pub(crate) fn open_connectors(provider: String) -> Result<(), String> {
    open_page(match provider.as_str() {
        "claude" => "https://claude.ai/customize/connectors",
        _ => "https://chatgpt.com/apps",
    })
}

#[tauri::command]
pub(crate) async fn catalog(app: AppHandle, provider: String, account: String) -> Result<Vec<Value>, String> {
    let (_, home) = profile(&app, &provider, &account)?;
    let listed = if provider == "claude" {
        let executable = discovery::find(Tool::Claude).map_err(text)?;
        claude::catalog(&executable, home.as_deref()).await
    } else {
        let executable = discovery::find(Tool::Codex).map_err(text)?;
        codex::catalog(&executable, home.as_deref()).await
    };
    listed.map_err(text)
}

#[tauri::command]
pub(crate) fn connector_sign_in(
    app: AppHandle,
    account: String,
    id: String,
    server: bool,
) -> Result<(), String> {
    let (_, home) = profile(&app, "claude", &account)?;
    let executable = discovery::find(Tool::Claude).map_err(text)?;
    claude::connector_login(&executable, home.as_deref(), &id, server).map_err(text)
}

#[tauri::command]
pub(crate) async fn connector_enable(
    app: AppHandle,
    account: String,
    id: String,
    enabled: bool,
) -> Result<(), String> {
    let (_, home) = profile(&app, "codex", &account)?;
    let executable = discovery::find(Tool::Codex).map_err(text)?;
    codex::set_connector(&executable, home.as_deref(), &id, enabled)
        .await
        .map_err(text)
}

/// Web servers in the public MCP registry that match the words.
#[tauri::command]
pub(crate) async fn find_servers(words: String) -> Result<Vec<Value>, String> {
    messy_bun::registry::search(&words).await.map_err(text)
}

#[tauri::command]
pub(crate) async fn server_add(
    app: AppHandle,
    provider: String,
    account: String,
    name: String,
    url: String,
) -> Result<(), String> {
    let (_, home) = profile(&app, &provider, &account)?;
    let name = messy_bun::registry::local_name(&name);
    let done = if provider == "claude" {
        let executable = discovery::find(Tool::Claude).map_err(text)?;
        claude::connector_add(&executable, home.as_deref(), &name, &url).await
    } else {
        let executable = discovery::find(Tool::Codex).map_err(text)?;
        codex::connector_add(&executable, home.as_deref(), &name, &url).await
    };
    done.map_err(text)
}

#[tauri::command]
pub(crate) async fn server_remove(
    app: AppHandle,
    provider: String,
    account: String,
    name: String,
) -> Result<(), String> {
    let (_, home) = profile(&app, &provider, &account)?;
    let done = if provider == "claude" {
        let executable = discovery::find(Tool::Claude).map_err(text)?;
        claude::connector_remove(&executable, home.as_deref(), &name).await
    } else {
        let executable = discovery::find(Tool::Codex).map_err(text)?;
        codex::connector_remove(&executable, home.as_deref(), &name).await
    };
    done.map_err(text)
}

/// Opens a connector's own page. Only the provider's https pages open.
#[tauri::command]
pub(crate) fn open_connector(url: String) -> Result<(), String> {
    let allowed = ["https://claude.ai/", "https://chatgpt.com/", "https://platform.openai.com/"];
    if !allowed.iter().any(|start| url.starts_with(start)) || url.contains(char::is_whitespace) {
        return Err("That is not a provider page.".to_owned());
    }
    open_page(&url)
}

#[tauri::command]
pub(crate) async fn connectors(
    app: AppHandle,
    provider: String,
    account: String,
) -> Result<Vec<Value>, String> {
    let (_, home) = profile(&app, &provider, &account)?;
    let listed = if provider == "claude" {
        let executable = discovery::find(Tool::Claude).map_err(text)?;
        claude::connectors(&executable, home.as_deref()).await
    } else {
        let executable = discovery::find(Tool::Codex).map_err(text)?;
        codex::connectors(&executable, home.as_deref()).await
    };
    listed.map_err(text)
}

#[tauri::command]
pub(crate) async fn install_plugin(
    app: AppHandle,
    db: State<'_, Db>,
    provider: String,
    account: String,
    id: String,
    only_in: Option<String>,
) -> Result<(), String> {
    let (_, home) = profile(&app, &provider, &account)?;
    let done = if provider == "claude" {
        let executable = discovery::find(Tool::Claude).map_err(text)?;
        let folder = match &only_in {
            Some(path) => {
                trusted_claude(&app, &db, &account, path)?;
                Some(PathBuf::from(path))
            }
            None => None,
        };
        claude::install(&executable, home.as_deref(), &id, folder.as_deref()).await
    } else {
        let executable = discovery::find(Tool::Codex).map_err(text)?;
        codex::install(&executable, home.as_deref(), &id).await
    };
    done.map_err(text)
}

/// Uninstall, or for Claude Code also turn off or on, one installed plugin.
#[tauri::command]
pub(crate) async fn plugin_action(
    app: AppHandle,
    provider: String,
    account: String,
    id: String,
    action: String,
) -> Result<(), String> {
    let (_, home) = profile(&app, &provider, &account)?;
    let done = if provider == "claude" {
        let executable = discovery::find(Tool::Claude).map_err(text)?;
        claude::plugin_action(&executable, home.as_deref(), &id, &action).await
    } else if action == "uninstall" {
        let executable = discovery::find(Tool::Codex).map_err(text)?;
        codex::uninstall(&executable, home.as_deref(), &id).await
    } else {
        return Err("Codex has no turn off for plugins. Uninstall it.".to_owned());
    };
    done.map_err(text)
}

#[tauri::command]
pub(crate) async fn claude_servers(
    app: AppHandle,
    db: State<'_, Db>,
    account: String,
    path: String,
) -> Result<Vec<Value>, String> {
    let (claude_code, home) = trusted_claude(&app, &db, &account, &path)?;
    claude::mcp_servers(&claude_code, home.as_deref(), Path::new(&path))
        .await
        .map_err(text)
}

/// What a provider loads in a folder the person trusts.
#[tauri::command]
pub(crate) async fn provider_setup(
    app: AppHandle,
    db: State<'_, Db>,
    provider: String,
    account: String,
    path: String,
) -> Result<Vec<Value>, String> {
    if db.lock()?.trust_level(&path).map_err(text)? == 0 {
        return Err("Trust this folder first.".to_owned());
    }
    let (_, home) = profile(&app, &provider, &account)?;
    let folder = Path::new(&path);
    if provider == "claude" {
        let executable = discovery::find(Tool::Claude).map_err(text)?;
        return claude::setup(&executable, home.as_deref(), folder)
            .await
            .map_err(text);
    }
    let executable = discovery::find(Tool::Codex).map_err(text)?;
    let mut items = codex::setup(&executable, folder, home.as_deref())
        .await
        .map_err(text)?;
    // Codex has no request that lists custom agents, so read where it looks for them.
    let user = home
        .or_else(|| std::env::var_os("USERPROFILE").map(|dir| PathBuf::from(dir).join(".codex")));
    for (from, dir) in [
        ("from this folder", Some(folder.join(".codex"))),
        ("yours", user),
    ] {
        let Some(Ok(entries)) = dir.map(|dir| std::fs::read_dir(dir.join("agents"))) else {
            continue;
        };
        for file in entries.flatten().map(|entry| entry.path()) {
            if file.extension().is_some_and(|kind| kind == "toml")
                && let Some(name) = file.file_stem().and_then(|name| name.to_str())
            {
                items.push(serde_json::json!({"group": "Agents", "name": name, "from": from}));
            }
        }
    }
    Ok(items)
}

#[tauri::command]
pub(crate) fn claude_server_sign_in(
    app: AppHandle,
    db: State<'_, Db>,
    account: String,
    path: String,
    name: String,
) -> Result<(), String> {
    let (claude_code, home) = trusted_claude(&app, &db, &account, &path)?;
    claude::mcp_login(&claude_code, home.as_deref(), Path::new(&path), &name).map_err(text)
}

#[tauri::command]
pub(crate) async fn claude_server_add(
    app: AppHandle,
    db: State<'_, Db>,
    account: String,
    path: String,
    name: String,
    url: String,
) -> Result<(), String> {
    let (claude_code, home) = trusted_claude(&app, &db, &account, &path)?;
    claude::mcp_add(&claude_code, home.as_deref(), Path::new(&path), &name, &url)
        .await
        .map_err(text)
}
