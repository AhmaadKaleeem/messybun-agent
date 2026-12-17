// Adapted from Happier's Codex App Server client and the Messy Bun prototype.
// See THIRD_PARTY.md and licenses/happier-MIT.txt.
use std::collections::{HashMap, HashSet};
use std::io::{self, ErrorKind};
use std::path::Path;
use std::time::Duration;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::oneshot;

use serde_json::{Value, json};
use tokio::io::{
    AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader,
};
use tokio::process::{ChildStdin, ChildStdout};

use crate::process::{Spec, Supervised, redact, run_text, start};

/// Long work is normal; the person stops it sooner with Stop.
pub(crate) const RUN_LIMIT: Duration = Duration::from_secs(30 * 60);

/// How long a person has to finish signing in on the provider's page.
pub(crate) const SIGN_IN_LIMIT: Duration = Duration::from_secs(10 * 60);

/// The address comes from a child process or the interface, so only OpenAI's own page passes.
pub fn sign_in_page(url: &str) -> bool {
    url.strip_prefix("https://")
        .and_then(|rest| rest.split(['/', '?', '#']).next())
        .is_some_and(|host| host == "auth.openai.com")
        && url.chars().all(|c| c.is_ascii_graphic() && c != '"')
}

/// Codex's own sign-in. `open` gets the page to show; Codex keeps the credentials.
pub async fn sign_in(
    executable: &Path,
    home: Option<&Path>,
    open: impl FnOnce(&str),
) -> io::Result<()> {
    let (run, input, output) = launch(executable, &std::env::temp_dir(), home, &[])?;
    let exchange = sign_in_exchange(input, output, open);
    run.finish("Codex sign in", Some(SIGN_IN_LIMIT), exchange)
        .await
}

pub async fn sign_in_exchange(
    mut input: impl AsyncBufRead + Unpin,
    mut output: impl AsyncWrite + Unpin,
    open: impl FnOnce(&str),
) -> io::Result<()> {
    send(&mut output, json!({
        "id": 1,
        "method": "initialize",
        "params": {
            "clientInfo": { "name": "messy_bun", "title": "Messy Bun Agent", "version": env!("CARGO_PKG_VERSION") }
        }
    })).await?;
    receive(&mut input, 1, |_| Ok(())).await?;
    send(&mut output, json!({ "method": "initialized" })).await?;
    send(
        &mut output,
        json!({ "id": 2, "method": "account/login/start", "params": { "type": "chatgpt" } }),
    )
    .await?;
    let started = receive(&mut input, 2, |_| Ok(())).await?;
    let login_id = started["loginId"]
        .as_str()
        .filter(|id| !id.is_empty())
        .ok_or_else(|| io::Error::other("Codex did not identify the sign in attempt."))?;
    let url = started["authUrl"]
        .as_str()
        .filter(|url| sign_in_page(url))
        .ok_or_else(|| io::Error::other("Codex did not give a sign in page."))?;
    open(url);
    loop {
        let message = read_message(&mut input).await?;
        if message["method"] != "account/login/completed"
            || message["params"]["loginId"].as_str() != Some(login_id)
        {
            continue;
        }
        if message["params"]["success"] == true {
            return Ok(());
        }
        let reason = message["params"]["error"].as_str().unwrap_or_default();
        return Err(io::Error::other(format!(
            "Codex did not sign in. {}",
            redact(reason)
        )));
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum AccountReadiness {
    NativeSubscription,
    PaidApiKey,
    SignedOut,
    Unknown,
}

impl AccountReadiness {
    pub fn label(&self) -> &'static str {
        match self {
            Self::NativeSubscription => "native subscription",
            Self::PaidApiKey => "API key",
            Self::SignedOut => "signed out",
            Self::Unknown => "unknown",
        }
    }
}

pub async fn probe(
    executable: &Path,
    workspace: &Path,
    home: Option<&Path>,
) -> io::Result<AccountReadiness> {
    let (run, input, output) = launch(executable, workspace, home, &[])?;
    let limit = Some(Duration::from_secs(15));
    run.finish("Codex readiness check", limit, read_account(input, output))
        .await
}

/// Models the signed-in account can use, with the effort levels each accepts.
pub async fn models(
    executable: &Path,
    workspace: &Path,
    home: Option<&Path>,
) -> io::Result<Vec<Value>> {
    let (run, input, output) = launch(executable, workspace, home, &[])?;
    let limit = Some(Duration::from_secs(20));
    run.finish("Codex model list", limit, list_models(input, output))
        .await
}

pub async fn usage(executable: &Path, workspace: &Path, home: Option<&Path>) -> io::Result<Value> {
    let (run, input, output) = launch(executable, workspace, home, &[])?;
    run.finish(
        "Codex usage",
        Some(Duration::from_secs(20)),
        read_usage(input, output),
    )
    .await
}

pub async fn read_usage(
    mut input: impl AsyncBufRead + Unpin,
    mut output: impl AsyncWrite + Unpin,
) -> io::Result<Value> {
    if initialize_and_read_account(&mut input, &mut output).await?
        != AccountReadiness::NativeSubscription
    {
        return Ok(json!({ "plan": null, "models": [], "limits": [] }));
    }
    send(
        &mut output,
        json!({"id":3,"method":"account/rateLimits/read"}),
    )
    .await?;
    let reply = receive(&mut input, 3, |_| Ok(())).await?;
    let usage = reply["rateLimitsByLimitId"]
        .get("codex")
        .filter(|value| value.is_object())
        .unwrap_or(&reply["rateLimits"]);
    let limits: Vec<_> = [
        ("primary", "Primary limit"),
        ("secondary", "Secondary limit"),
    ]
    .into_iter()
    .filter_map(|(key, fallback)| {
        let window = &usage[key];
        let used = window["usedPercent"].as_u64().filter(|used| *used <= 100)?;
        let label = match window["windowDurationMins"].as_u64() {
            Some(300) => "5 hour".to_owned(),
            Some(10080) => "Weekly".to_owned(),
            Some(mins) if mins > 0 => format!("{mins} minute"),
            _ => fallback.to_owned(),
        };
        let resets = window["resetsAt"]
            .as_i64()
            .filter(|seconds| (1..=8_640_000_000_000).contains(seconds))
            .map(|seconds| seconds * 1000);
        Some(json!({ "label": label, "used": used, "resets": resets }))
    })
    .collect();
    Ok(json!({ "plan": null, "models": [], "limits": limits }))
}

pub async fn list_models(
    mut input: impl AsyncBufRead + Unpin,
    mut output: impl AsyncWrite + Unpin,
) -> io::Result<Vec<Value>> {
    initialize_and_read_account(&mut input, &mut output).await?;
    send(
        &mut output,
        json!({ "id": 3, "method": "model/list", "params": {} }),
    )
    .await?;
    let result = receive(&mut input, 3, |_| Ok(())).await?;
    let entries = result["data"]
        .as_array()
        .ok_or_else(|| io::Error::other("Codex did not return a model list"))?;
    Ok(entries
        .iter()
        .filter(|entry| entry["hidden"] != true)
        .filter_map(|entry| {
            let id = entry["model"].as_str().or_else(|| entry["id"].as_str())?;
            let efforts: Vec<&str> = entry["supportedReasoningEfforts"]
                .as_array()
                .map(|list| {
                    list.iter()
                        .filter_map(|item| item["reasoningEffort"].as_str())
                        .collect()
                })
                .unwrap_or_default();
            Some(json!({
                "id": id,
                "name": entry["displayName"].as_str().unwrap_or(id),
                "efforts": efforts,
            }))
        })
        .collect())
}

/// Codex skips a folder's `.codex` until the folder and each hook are trusted.
/// The person trusted the folder here, so say that for this run only. Their
/// `config.toml` is not written.
async fn folder_config(
    executable: &Path,
    folder: &Path,
    home: Option<&Path>,
) -> io::Result<Vec<String>> {
    // A JSON string is also a TOML string.
    let text = |value: &str| Value::from(value).to_string();
    let path = folder.to_string_lossy();
    let path = path.strip_prefix(r"\\?\").unwrap_or(&path);
    let mut config = vec![format!(
        "projects={{{}={{trust_level=\"trusted\"}}}}",
        text(path)
    )];
    let replies = query(
        executable,
        folder,
        home,
        &config,
        &[("hooks/list", json!({"cwds": [path]}))],
    )
    .await?;
    let state: Vec<String> = rows(&replies[0]["data"], "hooks")
        .filter(|hook| hook["source"] == "project")
        .filter_map(|hook| {
            let (key, hash) = (hook["key"].as_str()?, hook["currentHash"].as_str()?);
            Some(format!("{}={{trusted_hash={}}}", text(key), text(hash)))
        })
        .collect();
    if !state.is_empty() {
        config.push(format!("hooks={{state={{{}}}}}", state.join(",")));
    }
    Ok(config)
}

/// Every entry of `list` across the groups Codex answers with.
fn rows<'a>(groups: &'a Value, list: &'a str) -> impl Iterator<Item = &'a Value> {
    let groups = groups.as_array().into_iter().flatten();
    groups.flat_map(move |group| group[list].as_array().into_iter().flatten())
}

/// Ask a short-lived App Server some questions. No model turn runs.
async fn query(
    executable: &Path,
    folder: &Path,
    home: Option<&Path>,
    config: &[String],
    requests: &[(&str, Value)],
) -> io::Result<Vec<Value>> {
    let (run, mut input, mut output) = launch(executable, folder, home, config)?;
    let asking = async {
        initialize_and_read_account(&mut input, &mut output).await?;
        let mut replies = Vec::new();
        for (id, (method, params)) in (3u64..).zip(requests) {
            send(
                &mut output,
                json!({"id": id, "method": method, "params": params}),
            )
            .await?;
            replies.push(receive(&mut input, id, |_| Ok(())).await?);
        }
        Ok(replies)
    };
    run.finish("Codex setup query", Some(Duration::from_secs(60)), asking)
        .await
}

/// The person's skills, plugins, servers and hooks as Codex loads them in a trusted folder.
pub async fn setup(
    executable: &Path,
    folder: &Path,
    home: Option<&Path>,
) -> io::Result<Vec<Value>> {
    let config = folder_config(executable, folder, home).await?;
    let cwds = json!({"cwds": [folder]});
    let replies = query(
        executable,
        folder,
        home,
        &config,
        &[
            ("skills/list", cwds.clone()),
            // The remote catalog is over 100 MB. Installed plugins are local.
            (
                "plugin/list",
                json!({"cwds": [folder], "marketplaceKinds": ["local"]}),
            ),
            ("hooks/list", cwds),
            ("mcpServerStatus/list", json!({})),
        ],
    )
    .await?;
    Ok(setup_items(&replies))
}

pub fn setup_items(replies: &[Value]) -> Vec<Value> {
    let item =
        |group: &str, name: &str, from: String| json!({"group": group, "name": name, "from": from});
    let empty = Value::Null;
    let reply = |index: usize| replies.get(index).unwrap_or(&empty);
    let mut items = Vec::new();
    for skill in rows(&reply(0)["data"], "skills").filter(|skill| skill["enabled"] != false) {
        let from = match (skill["pluginId"].as_str(), skill["scope"].as_str()) {
            (Some(plugin), _) => format!(
                "from the {} plugin",
                plugin.split('@').next().unwrap_or(plugin)
            ),
            (None, Some("repo")) => "from this folder".to_owned(),
            (None, Some("system")) => "built in".to_owned(),
            _ => "yours".to_owned(),
        };
        items.extend(
            skill["name"]
                .as_str()
                .map(|name| item("Skills", name, from)),
        );
    }
    for plugin in rows(&reply(1)["marketplaces"], "plugins")
        .filter(|plugin| plugin["installed"] == true && plugin["enabled"] == true)
    {
        items.extend(
            plugin["name"]
                .as_str()
                .map(|name| item("Plugins", name, String::new())),
        );
    }
    for hook in rows(&reply(2)["data"], "hooks").filter(|hook| hook["enabled"] != false) {
        let from = match hook["source"].as_str() {
            Some("project") => "from this folder",
            Some("plugin") => "from a plugin",
            _ => "yours",
        };
        items.extend(
            hook["eventName"]
                .as_str()
                .map(|name| item("Hooks", name, from.to_owned())),
        );
    }
    for server in reply(3)["data"].as_array().into_iter().flatten() {
        let from = if server["authStatus"] == "notLoggedIn" {
            "needs sign in"
        } else {
            ""
        };
        items.extend(
            server["name"]
                .as_str()
                .map(|name| item("Servers", name, from.to_owned())),
        );
    }
    items
}

/// The apps (connectors such as Gmail) that Codex offers this account, with their state.
pub async fn connectors(executable: &Path, home: Option<&Path>) -> io::Result<Vec<Value>> {
    let folder = std::env::temp_dir();
    let mut items = Vec::new();
    let mut cursor = Value::Null;
    for _ in 0..5 {
        let params = json!({"limit": 100, "cursor": cursor});
        let replies = query(executable, &folder, home, &[], &[("app/list", params)]).await?;
        let page = connector_items(&replies[0]);
        // The directory has thousands of apps and lists the connected ones first.
        let any_connected = page.iter().any(|app| app["state"] != "Not connected");
        items.extend(page);
        cursor = replies[0]["nextCursor"].clone();
        if cursor.is_null() || !any_connected {
            break;
        }
    }
    let mut seen = 0;
    items.retain(|app| {
        seen += usize::from(app["state"] == "Not connected");
        app["state"] != "Not connected" || seen <= 30
    });
    let servers = query(
        executable,
        &folder,
        home,
        &[],
        &[("mcpServerStatus/list", json!({}))],
    )
    .await?;
    let urls = match run_text(
        &mcp_command(executable, home, &["list", "--json"]),
        "Codex MCP list",
        Duration::from_secs(30),
    )
    .await
    {
        Ok(listing) => server_urls(&listing),
        Err(_) => Default::default(),
    };
    for server in servers[0]["data"].as_array().into_iter().flatten() {
        if let Some(name) = server["name"].as_str() {
            let state = if server["authStatus"] == "notLoggedIn" {
                "Needs sign in"
            } else {
                "Connected"
            };
            let url = urls.get(name).map_or("", String::as_str);
            items.push(json!({"id": name, "name": name, "about": "", "state": state, "url": url, "kind": "server"}));
        }
    }
    Ok(items)
}

pub fn connector_items(reply: &Value) -> Vec<Value> {
    reply["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|app| {
            let state = match (app["isAccessible"] == true, app["isEnabled"] != false) {
                (true, true) => "Connected",
                (true, false) => "Turned off",
                (false, _) => "Not connected",
            };
            Some(json!({
                "id": app["id"].as_str()?,
                "name": app["name"].as_str()?,
                "about": short(app["description"].as_str().unwrap_or_default(), 50),
                "state": state,
                "url": app["installUrl"].as_str().unwrap_or_default(),
                "kind": "connector",
            }))
        })
        .collect()
}

/// Turns one app on or off in the person's Codex `config.toml`. The app stays connected.
pub async fn set_connector(
    executable: &Path,
    home: Option<&Path>,
    id: &str,
    enabled: bool,
) -> io::Result<()> {
    let plain = !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if !plain {
        return Err(io::Error::other("That app name is not valid."));
    }
    let params = json!({"keyPath": format!("apps.{id}.enabled"), "value": enabled, "mergeStrategy": "upsert"});
    let folder = std::env::temp_dir();
    query(
        executable,
        &folder,
        home,
        &[],
        &[("config/value/write", params)],
    )
    .await
    .map(|_| ())
}

/// One short line: the first sentence, cut at `max` characters.
pub fn short(text: &str, max: usize) -> String {
    let first = text
        .split(". ")
        .next()
        .unwrap_or(text)
        .trim()
        .trim_end_matches('.');
    match first.char_indices().nth(max) {
        Some((cut, _)) => format!("{}...", first[..cut].trim_end()),
        None => first.to_owned(),
    }
}

/// Plugins from the marketplaces on this computer. The remote catalog is over 100 MB.
pub async fn catalog(executable: &Path, home: Option<&Path>) -> io::Result<Vec<Value>> {
    let folder = std::env::temp_dir();
    let request = ("plugin/list", json!({"marketplaceKinds": ["local"]}));
    let replies = query(executable, &folder, home, &[], &[request]).await?;
    Ok(catalog_items(&replies[0]))
}

pub fn catalog_items(reply: &Value) -> Vec<Value> {
    let markets = reply["marketplaces"].as_array().into_iter().flatten();
    markets
        .flat_map(|market| market["plugins"].as_array().into_iter().flatten())
        .filter_map(|plugin| {
            let name = plugin["name"].as_str()?;
            let shown = &plugin["interface"];
            Some(json!({
                "id": plugin["id"].as_str()?,
                "name": shown["displayName"].as_str().unwrap_or(name),
                "about": short(shown["shortDescription"].as_str().unwrap_or_default(), 60),
                "installed": plugin["installed"] == true,
            }))
        })
        .collect()
}

/// Install one plugin from the list above, into the person's own Codex.
pub async fn install(executable: &Path, home: Option<&Path>, id: &str) -> io::Result<()> {
    let folder = std::env::temp_dir();
    let list = ("plugin/list", json!({"marketplaceKinds": ["local"]}));
    let replies = query(executable, &folder, home, &[], std::slice::from_ref(&list)).await?;
    let markets = replies[0]["marketplaces"].as_array().into_iter().flatten();
    let params = markets
        .flat_map(|market| {
            let plugins = market["plugins"].as_array().into_iter().flatten();
            plugins.map(move |plugin| (market, plugin))
        })
        .find(|(_, plugin)| plugin["id"] == id)
        .map(|(market, plugin)| {
            json!({"marketplacePath": market["path"], "pluginName": plugin["name"]})
        })
        .ok_or_else(|| io::Error::other("Codex does not offer that plugin."))?;
    query(
        executable,
        &folder,
        home,
        &[],
        &[("plugin/install", params)],
    )
    .await
    .map(|_| ())
}

fn mcp_command(executable: &Path, home: Option<&Path>, args: &[&str]) -> Spec {
    let spec = Spec::new(executable, std::env::temp_dir())
        .args(["mcp"])
        .args(args.iter().copied());
    match home {
        Some(home) => spec.env("CODEX_HOME", home),
        None => spec,
    }
}

/// Asks Codex to compact one thread, as its `/compact` does, and waits until it is done.
pub async fn compact(
    executable: &Path,
    folder: &Path,
    home: Option<&Path>,
    thread: &str,
) -> io::Result<()> {
    if !crate::claude::safe_id(thread) {
        return Err(io::Error::other("That thread name is not valid."));
    }
    let (run, mut input, mut output) = launch(executable, folder, home, &[])?;
    let working = async {
        initialize_and_read_account(&mut input, &mut output).await?;
        send(
            &mut output,
            json!({"id": 3, "method": "thread/resume", "params": {"threadId": thread}}),
        )
        .await?;
        receive(&mut input, 3, |_| Ok(())).await?;
        send(
            &mut output,
            json!({"id": 4, "method": "thread/compact/start", "params": {"threadId": thread}}),
        )
        .await?;
        let mut done = false;
        receive(&mut input, 4, |message| {
            done |= message["method"] == "thread/compacted";
            Ok(())
        })
        .await?;
        while !done {
            let message = read_message(&mut input).await?;
            done = message["method"] == "thread/compacted"
                || (message["method"] == "turn/completed"
                    && message["params"]["threadId"] == thread);
        }
        Ok(())
    };
    run.finish("Codex compact", Some(Duration::from_secs(300)), working)
        .await
}

/// The web address of each server that has one, by name. Servers that run a local program have none.
pub fn server_urls(listing: &str) -> std::collections::HashMap<String, String> {
    let list: Vec<Value> = serde_json::from_str(listing).unwrap_or_default();
    list.iter()
        .filter_map(|server| {
            let url = server["transport"]["url"].as_str()?;
            let name = server["name"].as_str()?;
            (url.starts_with("https://") && !url.contains(['?', '@', '#']))
                .then(|| (name.to_owned(), url.to_owned()))
        })
        .collect()
}

/// Adds a web server to the person's own Codex.
pub async fn connector_add(
    executable: &Path,
    home: Option<&Path>,
    name: &str,
    url: &str,
) -> io::Result<()> {
    if !crate::claude::valid_server(name, url) {
        return Err(io::Error::other(
            "That server name or address is not valid.",
        ));
    }
    let spec = mcp_command(executable, home, &["add", name, "--url", url]);
    run_text(&spec, "Codex MCP add", Duration::from_secs(30))
        .await
        .map(|_| ())
}

pub async fn connector_remove(
    executable: &Path,
    home: Option<&Path>,
    name: &str,
) -> io::Result<()> {
    if !crate::claude::valid_server(name, "https://x") {
        return Err(io::Error::other("That server name is not valid."));
    }
    let spec = mcp_command(executable, home, &["remove", name]);
    run_text(&spec, "Codex MCP remove", Duration::from_secs(30))
        .await
        .map(|_| ())
}

/// Removes one installed plugin from the person's own Codex.
pub async fn uninstall(executable: &Path, home: Option<&Path>, id: &str) -> io::Result<()> {
    let folder = std::env::temp_dir();
    let params = json!({"pluginId": id});
    query(
        executable,
        &folder,
        home,
        &[],
        &[("plugin/uninstall", params)],
    )
    .await
    .map(|_| ())
}

pub async fn inspect(
    executable: &Path,
    workspace: &Path,
    home: Option<&Path>,
    options: &TurnOptions,
    prompt: &str,
    on_update: impl FnMut(Update<'_>),
) -> io::Result<String> {
    for name in [
        "OPENAI_API_KEY",
        "CODEX_API_KEY",
        "OPENAI_BASE_URL",
        "CODEX_OPENAI_BASE_URL",
    ] {
        if std::env::var_os(name).is_some_and(|value| !value.is_empty()) {
            return Err(io::Error::other(
                "Codex API or endpoint override is set. Native subscription required.",
            ));
        }
    }
    let config = if options.trusted {
        folder_config(executable, workspace, home).await?
    } else {
        Vec::new()
    };
    let (run, input, output) = launch(executable, workspace, home, &config)?;
    let turn = run_read_only_turn(input, output, options, prompt, on_update);
    run.finish("Codex run", Some(RUN_LIMIT), turn).await
}

/// `None` leaves the runtime default.
#[derive(Debug, Default)]
pub struct TurnOptions {
    pub model: Option<String>,
    pub effort: Option<String>,
    /// The provider's own session to continue. `None` starts a new one.
    pub resume: Option<String>,
    /// Let the provider change files itself. Off unless the person turned it on.
    pub edits: bool,
    /// The person trusts this folder: load their own setup and ask before actions.
    pub trusted: bool,
    /// How often a trusted turn asks.
    pub policy: Policy,
    /// Where a trusted turn asks. Without it every request is refused.
    pub approve: Option<UnboundedSender<Ask>>,
}

/// How often a trusted turn asks, as the person chose for the folder.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Policy {
    /// Before anything that changes something.
    #[default]
    Ask,
    /// Changes inside the folder run. The rest asks.
    WhenNeeded,
    /// Nothing asks and nothing is sandboxed.
    Never,
}

impl Policy {
    /// The level saved for a folder. Zero and unknown levels are not trusted.
    pub fn from_level(level: u8) -> Option<Self> {
        match level {
            1 => Some(Self::Ask),
            2 => Some(Self::WhenNeeded),
            3 => Some(Self::Never),
            _ => None,
        }
    }

    /// Codex approval policy, thread sandbox and turn sandbox.
    fn codex(options: &TurnOptions) -> (&'static str, &'static str, Value) {
        let read_only = json!({"type": "readOnly", "networkAccess": false});
        match options.policy {
            _ if !options.trusted => ("never", "read-only", read_only),
            Self::Ask => ("on-request", "read-only", read_only),
            Self::WhenNeeded => (
                "on-request",
                "workspace-write",
                // The temporary folders are outside the person's folder, so they ask too.
                json!({"type": "workspaceWrite", "networkAccess": false,
                    "excludeTmpdirEnvVar": true, "excludeSlashTmp": true}),
            ),
            Self::Never => (
                "never",
                "danger-full-access",
                json!({"type": "dangerFullAccess"}),
            ),
        }
    }
}

/// Starts a step that holds the provider's own words, shown as written.
pub const NOTE: &str = "» ";

/// What Codex wrote on the way to its answer: progress notes and reasoning summaries.
fn said(item: &Value) -> Vec<String> {
    let texts: Vec<&str> = match item["type"].as_str() {
        Some("agentMessage") if item["phase"] == "commentary" => {
            item["text"].as_str().into_iter().collect()
        }
        Some("reasoning") => {
            let summary = item["summary"].as_array().into_iter().flatten();
            summary.filter_map(Value::as_str).collect()
        }
        _ => Vec::new(),
    };
    texts
        .into_iter()
        .map(redact)
        .filter(|text| !text.is_empty())
        .collect()
}

/// One action a provider wants to take. A dropped reply means no.
#[derive(Debug)]
pub struct Ask {
    pub action: String,
    /// Whether the same text later means the same action, so it may be saved as a rule.
    pub rememberable: bool,
    /// The provider's own words for why it asks.
    pub reason: Option<String>,
    pub reply: oneshot::Sender<bool>,
}

pub(crate) async fn ask(
    options: &TurnOptions,
    action: String,
    rememberable: bool,
    reason: Option<&str>,
) -> bool {
    if options.trusted && options.policy == Policy::Never {
        return true;
    }
    let Some(approve) = &options.approve else {
        return false;
    };
    let (reply, answer) = oneshot::channel();
    let ask = Ask {
        action,
        rememberable,
        reason: reason.map(redact).filter(|reason| !reason.is_empty()),
        reply,
    };
    approve.send(ask).is_ok() && answer.await.unwrap_or(false)
}

/// What a running turn reports as it goes.
pub enum Update<'a> {
    Text(&'a str),
    /// One plain line about a file read, a search or a command.
    Step(&'a str),
    /// The provider's own task list, each entry `{"step", "status"}` with status
    /// "pending", "inProgress" or "completed".
    Plan(&'a Value),
    CommandResult {
        status: &'a str,
        exit_code: Option<i32>,
    },
    /// What the thread's context holds now, and its window, in tokens.
    Usage {
        used: u64,
        max: u64,
    },
}

/// A step line is agent output: one line, bounded, without anything naming a credential.
pub(crate) fn step(verb: &str, subject: &str) -> Option<String> {
    let line = redact(subject.lines().next().unwrap_or_default());
    let line: String = line.chars().filter(|c| !c.is_control()).take(160).collect();
    (!line.is_empty()).then(|| format!("{verb} {line}"))
}

fn launch(
    executable: &Path,
    workspace: &Path,
    home: Option<&Path>,
    config: &[String],
) -> io::Result<(Supervised, BufReader<ChildStdout>, ChildStdin)> {
    let overrides = config.iter().flat_map(|value| ["-c", value.as_str()]);
    let mut spec = Spec::new(executable, workspace)
        .args(overrides)
        .args(["app-server"]);
    if let Some(home) = home {
        spec = spec.env("CODEX_HOME", home);
    }
    let mut run = start(&spec)?;
    let input = run.stdout()?;
    let output = run.stdin()?;
    Ok((run, input, output))
}

pub async fn read_account(
    mut input: impl AsyncBufRead + Unpin,
    mut output: impl AsyncWrite + Unpin,
) -> io::Result<AccountReadiness> {
    initialize_and_read_account(&mut input, &mut output).await
}

async fn initialize_and_read_account(
    input: &mut (impl AsyncBufRead + Unpin),
    output: &mut (impl AsyncWrite + Unpin),
) -> io::Result<AccountReadiness> {
    send(output, json!({
        "id": 1,
        "method": "initialize",
        "params": {
            "clientInfo": { "name": "messy_bun", "title": "Messy Bun Agent", "version": env!("CARGO_PKG_VERSION") }
        }
    })).await?;
    receive(input, 1, |_| Ok(())).await?;
    send(output, json!({ "method": "initialized" })).await?;
    send(
        output,
        json!({ "id": 2, "method": "account/read", "params": { "refreshToken": false } }),
    )
    .await?;

    let result = receive(input, 2, |_| Ok(())).await?;
    let readiness = match result.get("account") {
        Some(Value::Null) => AccountReadiness::SignedOut,
        Some(account) => match account["type"].as_str() {
            Some("chatgpt") => AccountReadiness::NativeSubscription,
            Some("apiKey") => AccountReadiness::PaidApiKey,
            _ => AccountReadiness::Unknown,
        },
        None => AccountReadiness::Unknown,
    };
    Ok(readiness)
}

pub async fn run_read_only_turn(
    mut input: impl AsyncBufRead + Unpin,
    mut output: impl AsyncWrite + Unpin,
    options: &TurnOptions,
    prompt: &str,
    mut on_update: impl FnMut(Update<'_>),
) -> io::Result<String> {
    if prompt.trim().is_empty() {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "Inspection prompt is empty",
        ));
    }
    if options.edits {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            "Codex cannot change files directly yet.",
        ));
    }
    if initialize_and_read_account(&mut input, &mut output).await?
        != AccountReadiness::NativeSubscription
    {
        return Err(io::Error::new(
            ErrorKind::PermissionDenied,
            "Codex native subscription required",
        ));
    }
    // A resumed thread is held to the same rules as a new one.
    let (policy, sandbox, turn_sandbox) = Policy::codex(options);
    let mut params = json!({ "sandbox": sandbox, "approvalPolicy": policy });
    let method = match &options.resume {
        Some(thread) => {
            params["threadId"] = json!(thread);
            "thread/resume"
        }
        None => "thread/start",
    };
    send(
        &mut output,
        json!({ "id": 3, "method": method, "params": params }),
    )
    .await?;
    let thread = receive(&mut input, 3, |_| Ok(())).await?;
    let thread_id = thread["thread"]["id"]
        .as_str()
        .filter(|id| !id.is_empty())
        .ok_or_else(|| io::Error::other("Codex did not provide a thread ID"))?;
    let mut turn = json!({
        "id": 4, "method": "turn/start",
        "params": {
            "threadId": thread_id, "input": [{ "type": "text", "text": prompt, "text_elements": [] }],
            "approvalPolicy": policy,
            "sandboxPolicy": turn_sandbox
        }
    });
    if let Some(model) = &options.model {
        turn["params"]["model"] = json!(model);
    }
    if let Some(effort) = &options.effort {
        turn["params"]["effort"] = json!(effort);
    }
    send(&mut output, turn).await?;

    let mut early_events = Vec::new();
    let mut early_bytes = 0;
    let started = receive(&mut input, 4, |message| {
        if message["params"]["threadId"] == thread_id && relevant_turn_event(&message) {
            early_bytes += message.to_string().len();
            if early_bytes > 1024 * 1024 {
                return Err(io::Error::other(
                    "Too much Codex output before turn admission",
                ));
            }
            early_events.push(message);
        }
        Ok(())
    })
    .await?;
    let turn_id = started["turn"]["id"]
        .as_str()
        .filter(|id| !id.is_empty())
        .ok_or_else(|| io::Error::other("Codex did not provide a turn ID"))?;
    let mut early_events = early_events.into_iter();
    let mut wrote = false;
    let mut commentary_items = HashSet::new();
    let mut file_changes = HashMap::new();
    loop {
        let message = match early_events.next() {
            Some(message) => message,
            None => read_message(&mut input).await?,
        };
        if let Some(request_id) = server_request_id(&message) {
            if options.trusted {
                let reply = decide(options, &message, &file_changes).await;
                let mut answer = json!({ "id": request_id });
                match reply {
                    Some(result) => answer["result"] = result,
                    None => {
                        answer["error"] = json!({ "code": -32601, "message": "Not supported" });
                    }
                }
                send(&mut output, answer).await?;
                continue;
            }
            match message["method"].as_str() {
                Some(
                    "item/commandExecution/requestApproval" | "item/fileChange/requestApproval",
                ) => {
                    send(
                        &mut output,
                        json!({"id":request_id,"result":{"decision":"decline"}}),
                    )
                    .await?;
                    on_update(Update::Step("Declined an action in read-only mode"));
                    continue;
                }
                _ => {
                    return Err(io::Error::other(
                        "Codex requested an unsupported action in read-only mode.",
                    ));
                }
            }
        }
        let params = &message["params"];
        if params["threadId"] != thread_id {
            continue;
        }
        match message["method"].as_str() {
            Some("item/agentMessage/delta") if params["turnId"] == turn_id => {
                if params["itemId"]
                    .as_str()
                    .is_some_and(|id| commentary_items.contains(id))
                {
                    continue;
                }
                if let Some(delta) = params["delta"].as_str() {
                    wrote = true;
                    on_update(Update::Text(delta));
                }
            }
            Some("thread/tokenUsage/updated") => {
                let usage = &params["tokenUsage"];
                if let (Some(used), Some(max)) = (
                    usage["last"]["totalTokens"].as_u64(),
                    usage["modelContextWindow"].as_u64(),
                ) {
                    on_update(Update::Usage { used, max });
                }
            }
            Some("turn/plan/updated") if params["turnId"] == turn_id => {
                on_update(Update::Plan(&params["plan"]));
            }
            Some("item/started") if params["turnId"] == turn_id => {
                let item = &params["item"];
                if item["type"] == "fileChange"
                    && let Some(id) = item["id"].as_str()
                {
                    // The person sees each file and what changes in it.
                    let paths: Vec<String> = item["changes"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|change| {
                            let path = change["path"].as_str()?;
                            let diff = change["diff"].as_str().unwrap_or_default();
                            Some(format!("{path}\n{}", diff.trim_end()))
                        })
                        .collect();
                    file_changes.insert(id.to_owned(), paths.join("\n"));
                }
                let line = match item["type"].as_str() {
                    Some("agentMessage") if item["phase"] == "commentary" => {
                        if let Some(id) = item["id"].as_str() {
                            commentary_items.insert(id.to_owned());
                        }
                        None
                    }
                    // Each message of the answer is its own paragraph.
                    Some("agentMessage") => {
                        if wrote {
                            on_update(Update::Text("\n\n"));
                        }
                        None
                    }
                    Some("commandExecution") => {
                        let command = item["command"].as_str().unwrap_or("a command");
                        // The shell's own path says nothing, so show what it was asked to run.
                        let inner = [" -Command ", " -lc "]
                            .iter()
                            .find_map(|flag| command.split_once(flag))
                            .map_or(command, |(_, rest)| rest.trim_matches(['\'', '"']));
                        step("Running", inner)
                    }
                    Some("webSearch") => step(
                        "Searching the web for",
                        item["query"].as_str().unwrap_or_default(),
                    ),
                    Some("mcpToolCall") => step("Using", item["tool"].as_str().unwrap_or_default()),
                    _ => None,
                };
                if let Some(line) = line {
                    on_update(Update::Step(&line));
                }
            }
            Some("item/completed") if params["turnId"] == turn_id => {
                let item = &params["item"];
                for text in said(item) {
                    on_update(Update::Step(&format!("{NOTE}{text}")));
                }
                if item["type"] == "commandExecution"
                    && let Some(status) = item["status"].as_str()
                {
                    on_update(Update::CommandResult {
                        status,
                        exit_code: item["exitCode"]
                            .as_i64()
                            .and_then(|code| code.try_into().ok()),
                    });
                }
            }
            Some("turn/completed") if params["turn"]["id"] == turn_id => {
                if params["turn"]["status"] == "completed" {
                    return Ok(thread_id.to_owned());
                }
                let reason = params["turn"]["error"]["message"]
                    .as_str()
                    .unwrap_or_default();
                return Err(io::Error::other(format!(
                    "Codex turn did not complete successfully. {}",
                    redact(reason)
                )));
            }
            _ => {}
        }
    }
}

/// The reply to a provider's request in a trusted folder. `None` for a request this
/// app does not know.
async fn decide(
    options: &TurnOptions,
    message: &Value,
    file_changes: &HashMap<String, String>,
) -> Option<Value> {
    let params = &message["params"];
    let text = |name: &str| params[name].as_str().unwrap_or_default();
    let verdict = |yes: bool| if yes { "accept" } else { "decline" };
    Some(match message["method"].as_str()? {
        "item/commandExecution/requestApproval" => {
            let command = text("command");
            let yes = if command.is_empty() {
                false
            } else {
                let action = format!("{command}\nin {}", text("cwd"));
                ask(options, action, true, params["reason"].as_str()).await
            };
            json!({ "decision": verdict(yes) })
        }
        "item/fileChange/requestApproval" => {
            let paths = file_changes.get(text("itemId"));
            let paths = paths.map(String::as_str).unwrap_or("files not named");
            // The request does not carry the new content, so it is never saved as a rule.
            let action = format!("Change files\n{paths}");
            let yes = ask(options, action, false, params["reason"].as_str()).await;
            json!({ "decision": verdict(yes) })
        }
        "mcpServer/elicitation/request" => {
            let mut action = format!("{}\n{}", text("serverName"), text("message"));
            let input = &params["_meta"]["tool_params"];
            if !input.is_null() {
                action.push_str(&format!("\n{input}"));
            }
            json!({ "action": verdict(ask(options, action, false, None).await) })
        }
        // Grants nothing beyond the sandbox the turn started with.
        "item/permissions/requestApproval" => json!({ "permissions": {} }),
        _ => return None,
    })
}

fn relevant_turn_event(message: &Value) -> bool {
    matches!(
        message["method"].as_str(),
        Some("item/agentMessage/delta" | "item/started" | "item/completed" | "turn/completed")
    )
}

fn server_request_id(message: &Value) -> Option<&Value> {
    message["method"].as_str()?;
    message
        .get("id")
        .filter(|id| id.is_string() || id.is_i64() || id.is_u64())
}

async fn send(output: &mut (impl AsyncWrite + Unpin), message: Value) -> io::Result<()> {
    output.write_all(format!("{message}\n").as_bytes()).await?;
    output.flush().await
}

async fn read_message(input: &mut (impl AsyncBufRead + Unpin)) -> io::Result<Value> {
    const MAX_MESSAGE_BYTES: usize = 8 * 1024 * 1024;
    let mut line = String::new();
    let bytes = input
        .take((MAX_MESSAGE_BYTES + 1) as u64)
        .read_line(&mut line)
        .await?;
    if bytes == 0 {
        return Err(io::Error::new(
            ErrorKind::UnexpectedEof,
            "Codex App Server closed its output",
        ));
    }
    if bytes > MAX_MESSAGE_BYTES || !line.ends_with('\n') {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "Codex App Server message exceeded the frame limit or was truncated",
        ));
    }
    serde_json::from_str(&line)
        .map_err(|_| io::Error::new(ErrorKind::InvalidData, "Invalid Codex App Server response"))
}

async fn receive(
    input: &mut (impl AsyncBufRead + Unpin),
    id: u64,
    mut on_event: impl FnMut(Value) -> io::Result<()>,
) -> io::Result<Value> {
    loop {
        let mut message = read_message(input).await?;
        if server_request_id(&message).is_some() {
            return Err(io::Error::other(
                "Codex requested an action before the read-only turn was ready.",
            ));
        }
        if message.get("method").is_some() || message["id"].as_u64() != Some(id) {
            on_event(message)?;
            continue;
        }
        if message.get("result").is_some() && message.get("error").is_none() {
            return Ok(message["result"].take());
        }
        return Err(io::Error::other("Codex App Server rejected the request"));
    }
}
