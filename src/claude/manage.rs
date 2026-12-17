//! Plugins, connectors, servers and the context of Claude Code, through its own commands.
use super::*;

/// The MCP servers Claude Code knows for a folder, with the state it reports for each.
/// It starts approved servers to check them, so ask only for a trusted folder.
pub async fn mcp_servers(
    executable: &Path,
    home: Option<&Path>,
    folder: &Path,
) -> io::Result<Vec<Value>> {
    let spec = spec(executable, home, folder).args(["mcp", "list"]);
    let mut run = start(&spec)?;
    drop(run.stdin()?);
    let mut output = run.stdout()?.take(256 * 1024);
    let mut reply = Vec::new();
    run.finish(
        "Claude MCP check",
        Some(Duration::from_secs(90)),
        output.read_to_end(&mut reply),
    )
    .await?;
    Ok(mcp_states(&String::from_utf8_lossy(&reply)))
}

/// The claude.ai connectors (Gmail, Drive and others) that this account has, with their state.
/// Servers that the person added themselves come with them, marked as servers.
pub async fn connectors(executable: &Path, home: Option<&Path>) -> io::Result<Vec<Value>> {
    let listed = mcp_servers(executable, home, &std::env::temp_dir()).await?;
    let mut items = connector_items(&listed);
    crate::directory::add_popular(&mut items);
    Ok(items)
}

pub fn connector_items(listed: &[Value]) -> Vec<Value> {
    listed
        .iter()
        .filter_map(|server| {
            let full = server["name"].as_str()?;
            let state = match server["state"].as_str()? {
                "Connected" => "Connected",
                "Needs authentication" => "Needs sign in",
                _ => "Not working",
            };
            Some(match full.strip_prefix("claude.ai ") {
                Some(name) => json!({"id": name, "name": name, "about": "", "state": state, "url": "", "kind": "connector"}),
                None => json!({"id": full, "name": full, "about": "", "state": state, "url": server["url"], "kind": "server"}),
            })
        })
        .collect()
}

/// How full the context of one native session is, as Claude Code counts it. No model turn
/// runs. It loads the folder's setup, so ask only for a trusted folder.
pub async fn context_usage(
    executable: &Path,
    home: Option<&Path>,
    folder: &Path,
    session: &str,
) -> io::Result<Value> {
    if !safe_id(session) {
        return Err(io::Error::other("That session name is not valid."));
    }
    let start_spec = spec(executable, home, folder).args([
        "-p",
        "--resume",
        session,
        "--input-format",
        "stream-json",
        "--output-format",
        "stream-json",
        "--verbose",
    ]);
    let start_spec = with_autocompact(start_spec);
    let mut run = start(&start_spec)?;
    let mut input = run.stdin()?;
    let mut lines = run.stdout()?.take(8 * 1024 * 1024).lines();
    let reply = run
        .finish(
            "Claude context query",
            Some(Duration::from_secs(60)),
            async {
                let request = json!({"type":"control_request","request_id":"context",
                "request":{"subtype":"get_context_usage"}});
                input.write_all(format!("{request}\n").as_bytes()).await?;
                while let Some(line) = lines.next_line().await? {
                    let Ok(mut message) = serde_json::from_str::<Value>(&line) else {
                        continue;
                    };
                    if message["type"] == "control_response" {
                        drop(input);
                        return Ok(message["response"]["response"].take());
                    }
                }
                Err(io::Error::other("Claude Code did not report its context"))
            },
        )
        .await?;
    Ok(context_summary(&reply))
}

pub fn context_summary(reply: &Value) -> Value {
    let categories: Vec<Value> = reply["categories"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["isDeferred"] != true && c["tokens"].as_u64().unwrap_or(0) > 0)
        .map(|c| json!({"name": c["name"], "tokens": c["tokens"], "kind": c["kind"]}))
        .collect();
    // Largest first, so the list shows what uses the most. Free space and the buffer go last.
    let mut categories = categories;
    categories.sort_by_key(|c| {
        let last = matches!(c["kind"].as_str(), Some("free" | "buffer"));
        (last, std::cmp::Reverse(c["tokens"].as_u64().unwrap_or(0)))
    });
    json!({"used": reply["totalTokens"], "max": reply["maxTokens"],
        "percent": reply["percentage"], "categories": categories})
}

pub fn safe_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 80 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// Asks Claude Code to compact one native session, as `/compact` does in its own terminal.
/// It summarizes older messages, so it uses the account's tokens once.
pub async fn compact(
    executable: &Path,
    home: Option<&Path>,
    folder: &Path,
    session: &str,
) -> io::Result<()> {
    if !safe_id(session) {
        return Err(io::Error::other("That session name is not valid."));
    }
    let spec = spec(executable, home, folder).args([
        "-p",
        "--resume",
        session,
        "--output-format",
        "json",
        "/compact",
    ]);
    let said = run_text(&spec, "Claude compact", Duration::from_secs(300)).await?;
    let result: Value = serde_json::from_str(said.trim()).unwrap_or_default();
    if result["is_error"] == true {
        return Err(io::Error::other(
            result["result"]
                .as_str()
                .unwrap_or("Claude Code could not compact."),
        ));
    }
    Ok(())
}

/// The skills, commands, agents, plugins and hooks Claude Code loads in a folder. No model
/// turn runs. It loads the folder's setup, so ask only for a trusted folder.
pub async fn setup(
    executable: &Path,
    home: Option<&Path>,
    folder: &Path,
) -> io::Result<Vec<Value>> {
    let start_spec = spec(executable, home, folder).args([
        "-p",
        "--input-format",
        "stream-json",
        "--output-format",
        "stream-json",
        "--verbose",
    ]);
    let mut run = start(&start_spec)?;
    let mut input = run.stdin()?;
    let mut lines = run.stdout()?.take(8 * 1024 * 1024).lines();
    let loaded = run
        .finish("Claude setup query", Some(Duration::from_secs(60)), async {
            let request = json!({"type":"control_request","request_id":"setup",
                "request":{"subtype":"initialize"}});
            input.write_all(format!("{request}\n").as_bytes()).await?;
            while let Some(line) = lines.next_line().await? {
                let Ok(mut message) = serde_json::from_str::<Value>(&line) else {
                    continue;
                };
                if message["type"] == "control_response" {
                    drop(input);
                    return Ok(message["response"]["response"].take());
                }
            }
            Err(io::Error::other("Claude Code did not report its setup"))
        })
        .await?;

    let list = spec(executable, home, folder).args(["plugin", "list", "--json"]);
    let mut run = start(&list)?;
    drop(run.stdin()?);
    let mut output = run.stdout()?.take(1024 * 1024);
    let mut reply = Vec::new();
    run.finish(
        "Claude plugin list",
        Some(Duration::from_secs(30)),
        output.read_to_end(&mut reply),
    )
    .await?;
    let plugins = serde_json::from_slice(&reply).unwrap_or_default();

    let user = home.map(Path::to_path_buf).or_else(|| {
        std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(|profile| Path::new(&profile).join(".claude"))
    });
    let settings: Vec<(&str, Value)> = [
        ("yours", user.map(|dir| dir.join("settings.json"))),
        (
            "from this folder",
            Some(folder.join(".claude/settings.json")),
        ),
        (
            "from this folder",
            Some(folder.join(".claude/settings.local.json")),
        ),
    ]
    .into_iter()
    .filter_map(|(from, path)| {
        let text = std::fs::read(path?).ok()?;
        Some((from, serde_json::from_slice(&text).ok()?))
    })
    .collect();
    Ok(setup_items(&loaded, &plugins, &settings))
}

pub fn setup_items(loaded: &Value, plugins: &Value, settings: &[(&str, Value)]) -> Vec<Value> {
    let item =
        |group: &str, name: &str, from: String| json!({"group": group, "name": name, "from": from});
    let mut items = Vec::new();
    for (key, group) in [("commands", "Skills and commands"), ("agents", "Agents")] {
        for entry in loaded[key].as_array().into_iter().flatten() {
            let Some(name) = entry["name"].as_str() else {
                continue;
            };
            let from = name
                .split_once(':')
                .map(|(plugin, _)| format!("from the {plugin} plugin"));
            items.push(item(group, name, from.unwrap_or_default()));
        }
    }
    for plugin in plugins.as_array().into_iter().flatten() {
        if plugin["enabled"] != true && plugin["projectEnabled"] != true {
            continue;
        }
        if let Some(id) = plugin["id"].as_str() {
            let (name, market) = id.split_once('@').unwrap_or((id, ""));
            items.push(item("Plugins", name, market.to_owned()));
        }
    }
    for (from, file) in settings {
        for event in file["hooks"].as_object().into_iter().flatten() {
            items.push(item("Hooks", event.0, (*from).to_owned()));
        }
    }
    items
}

/// Plugins from the marketplaces Claude Code already has.
pub async fn catalog(executable: &Path, home: Option<&Path>) -> io::Result<Vec<Value>> {
    let folder = std::env::temp_dir();
    let spec = spec(executable, home, &folder).args(["plugin", "list", "--available", "--json"]);
    let mut run = start(&spec)?;
    drop(run.stdin()?);
    let mut output = run.stdout()?.take(32 * 1024 * 1024);
    let mut reply = Vec::new();
    run.finish(
        "Claude plugin catalog",
        Some(Duration::from_secs(90)),
        output.read_to_end(&mut reply),
    )
    .await?;
    let listing = serde_json::from_slice(&reply)
        .map_err(|_| io::Error::new(ErrorKind::InvalidData, "Invalid Claude plugin list"))?;
    let mut items = catalog_items(&listing);
    // What each installed plugin adds to every session. The provider works it out.
    let mut costs = tokio::task::JoinSet::new();
    for (index, item) in items.iter().enumerate() {
        if item["installed"] == true
            && let Some(name) = item["id"].as_str().filter(|id| valid_plugin(id))
        {
            let (executable, home, name) = (
                executable.to_owned(),
                home.map(Path::to_path_buf),
                name.to_owned(),
            );
            costs.spawn(async move {
                (
                    index,
                    plugin_cost(&executable, home.as_deref(), &name).await,
                )
            });
        }
    }
    while let Some(Ok((index, cost))) = costs.join_next().await {
        if let Some(tokens) = cost {
            items[index]["tokens"] = json!(tokens);
        }
    }
    Ok(items)
}

/// The tokens a plugin adds to every session, as `claude plugin details` projects them.
async fn plugin_cost(executable: &Path, home: Option<&Path>, id: &str) -> Option<u64> {
    let spec = spec(executable, home, &std::env::temp_dir()).args(["plugin", "details", id]);
    let reply = run_text(&spec, "Claude plugin cost", Duration::from_secs(20))
        .await
        .ok()?;
    always_on_tokens(&reply)
}

pub fn always_on_tokens(details: &str) -> Option<u64> {
    let line = details
        .lines()
        .find_map(|line| line.trim().strip_prefix("Always-on:"))?;
    let number: String = line
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit() || *c == ',' || *c == '.' || *c == 'k')
        .filter(|c| *c != ',')
        .collect();
    match number.strip_suffix('k') {
        Some(thousands) => thousands.parse::<f64>().ok().map(|n| (n * 1000.0) as u64),
        None => number.parse().ok(),
    }
}

/// Installed first, then the most installed.
pub fn catalog_items(listing: &Value) -> Vec<Value> {
    let entries = |key: &str| listing[key].as_array().into_iter().flatten();
    let mut items: Vec<Value> = entries("installed")
        .filter_map(|plugin| {
            let id = plugin["id"].as_str()?;
            let name = id.split('@').next().unwrap_or(id);
            Some(
                json!({"id": id, "name": name, "about": "", "installed": true,
                "enabled": plugin["enabled"] != false, "scope": plugin["scope"]}),
            )
        })
        .collect();
    let mut available: Vec<&Value> = entries("available").collect();
    available.sort_by_key(|plugin| std::cmp::Reverse(plugin["installCount"].as_u64()));
    items.extend(available.into_iter().filter_map(|plugin| {
        let about = short(plugin["description"].as_str().unwrap_or_default(), 60);
        Some(
            json!({"id": plugin["pluginId"].as_str()?, "name": plugin["name"].as_str()?,
            "about": about, "installed": false}),
        )
    }));
    items
}

pub fn valid_plugin(id: &str) -> bool {
    let part = |text: &str| {
        !text.is_empty()
            && !text.starts_with('-')
            && text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    };
    id.len() <= 160
        && id
            .split_once('@')
            .is_some_and(|(name, market)| part(name) && part(market))
}

/// Install one plugin into the person's own Claude Code, for every folder or for one folder.
pub async fn install(
    executable: &Path,
    home: Option<&Path>,
    id: &str,
    only_in: Option<&Path>,
) -> io::Result<()> {
    if !valid_plugin(id) {
        return Err(io::Error::other("That plugin name is not valid."));
    }
    let folder = only_in.map_or_else(std::env::temp_dir, Path::to_path_buf);
    let scope = if only_in.is_some() { "local" } else { "user" };
    let spec = spec(executable, home, &folder).args(["plugin", "install", "--scope", scope, id]);
    let said = run_text(&spec, "Claude plugin install", Duration::from_secs(180)).await?;
    // The list is the proof, whatever the install command printed. A folder install shows
    // only in that folder's own list.
    let lower = said.to_lowercase();
    let done = if only_in.is_some() {
        lower.contains("success") || lower.contains("installed")
    } else {
        catalog(executable, home)
            .await?
            .iter()
            .any(|item| item["id"] == id && item["installed"] == true)
    };
    if done {
        return Ok(());
    }
    let last = said.lines().rfind(|line| !line.trim().is_empty());
    Err(io::Error::other(format!(
        "Claude Code did not install it. {}",
        last.unwrap_or("Try claude plugin install in a terminal.")
    )))
}

/// Adds a web server to the person's own Claude Code, for every folder.
pub async fn connector_add(
    executable: &Path,
    home: Option<&Path>,
    name: &str,
    url: &str,
) -> io::Result<()> {
    if !valid_server(name, url) {
        return Err(io::Error::other(
            "That server name or address is not valid.",
        ));
    }
    let spec = spec(executable, home, &std::env::temp_dir()).args([
        "mcp",
        "add",
        "--scope",
        "user",
        "--transport",
        "http",
        name,
        url,
    ]);
    run_text(&spec, "Claude MCP add", Duration::from_secs(30))
        .await
        .map(|_| ())
}

/// Removes a server that the person added for every folder. Connectors from claude.ai are
/// removed on claude.ai.
pub async fn connector_remove(
    executable: &Path,
    home: Option<&Path>,
    name: &str,
) -> io::Result<()> {
    if !valid_server(name, "https://x") {
        return Err(io::Error::other("That server name is not valid."));
    }
    let spec = spec(executable, home, &std::env::temp_dir())
        .args(["mcp", "remove", "--scope", "user", name]);
    run_text(&spec, "Claude MCP remove", Duration::from_secs(30))
        .await
        .map(|_| ())
}

/// Removes, turns off or turns on one installed plugin. A turned off plugin adds nothing
/// to the context and keeps its settings.
pub async fn plugin_action(
    executable: &Path,
    home: Option<&Path>,
    id: &str,
    action: &str,
) -> io::Result<()> {
    if !valid_plugin(id) || !["uninstall", "disable", "enable"].contains(&action) {
        return Err(io::Error::other("That plugin action is not valid."));
    }
    let spec = spec(executable, home, &std::env::temp_dir()).args(["plugin", action, id]);
    let mut run = start(&spec)?;
    drop(run.stdin()?);
    let mut output = run.stdout()?.take(64 * 1024);
    let mut reply = Vec::new();
    run.finish(
        "Claude plugin change",
        Some(Duration::from_secs(60)),
        output.read_to_end(&mut reply),
    )
    .await?;
    let said = String::from_utf8_lossy(&reply).to_lowercase();
    if said.contains("error") || said.contains("not found") || said.contains("fail") {
        return Err(io::Error::other(
            String::from_utf8_lossy(&reply).trim().to_owned(),
        ));
    }
    Ok(())
}

/// Sign in to one server. Claude Code asks for a real terminal here, so it gets its own window.
pub fn mcp_login(
    executable: &Path,
    home: Option<&Path>,
    folder: &Path,
    name: &str,
) -> io::Result<()> {
    if name.is_empty() || name.starts_with('-') || name.chars().any(char::is_control) {
        return Err(io::Error::other("That server name is not valid."));
    }
    let spec = spec(executable, home, folder);
    let mut command = std::process::Command::new(&spec.program);
    command
        .args(["mcp", "login", name])
        .current_dir(&spec.cwd)
        .envs(spec.env.iter().map(|(name, value)| (name, value)));
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0000_0010); // CREATE_NEW_CONSOLE
    command.spawn().map(|_| ())
}

/// Sign in to one claude.ai connector of this account, in its own window.
pub fn connector_login(
    executable: &Path,
    home: Option<&Path>,
    id: &str,
    server: bool,
) -> io::Result<()> {
    let name = if server {
        id.to_owned()
    } else {
        format!("claude.ai {id}")
    };
    mcp_login(executable, home, &std::env::temp_dir(), &name)
}

/// Add a web server for this folder only. Programs that run on this computer are
/// added in Claude Code, not from here.
pub async fn mcp_add(
    executable: &Path,
    home: Option<&Path>,
    folder: &Path,
    name: &str,
    url: &str,
) -> io::Result<()> {
    if !valid_server(name, url) {
        return Err(io::Error::other(
            "Use a short name with letters, digits or dashes, and an https address.",
        ));
    }
    let spec =
        spec(executable, home, folder).args(["mcp", "add", "--transport", "http", name, url]);
    let mut run = start(&spec)?;
    drop(run.stdin()?);
    let mut output = run.stdout()?.take(64 * 1024);
    let mut reply = Vec::new();
    run.finish(
        "Claude MCP add",
        Some(Duration::from_secs(30)),
        output.read_to_end(&mut reply),
    )
    .await
    .map(|_| ())
}

pub fn valid_server(name: &str, url: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        && url.len() <= 2048
        && url
            .strip_prefix("https://")
            .is_some_and(|rest| !rest.is_empty())
        && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// Reads `name: target - state` lines. The target can hold keys, so it is dropped.
pub fn mcp_states(listing: &str) -> Vec<Value> {
    listing
        .lines()
        .filter_map(|line| {
            let (server, state) = line.rsplit_once(" - ")?;
            let (name, target) = server.split_once(": ")?;
            let state = state.trim_start_matches(|c: char| !c.is_ascii_alphabetic());
            // A failure carries the server's whole reply after a dash. The state is enough.
            let state = state.split(" \u{2014} ").next().unwrap_or(state);
            // Only a plain address is kept. One with a key in it could leak or fail when copied.
            let url = target
                .split_whitespace()
                .find(|word| word.starts_with("https://") && !word.contains(['?', '@', '#']));
            Some(json!({"name": name.trim(), "state": state.trim(), "url": url.unwrap_or("")}))
        })
        .collect()
}
