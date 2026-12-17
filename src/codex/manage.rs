//! Plugins, connectors, servers and compaction of Codex, through its own App Server.
use super::*;

/// Codex skips a folder's `.codex` until the folder and each hook are trusted.
/// The person trusted the folder here, so say that for this run only. Their
/// `config.toml` is not written.
pub(super) async fn folder_config(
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
