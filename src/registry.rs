//! Search of the public MCP registry (registry.modelcontextprotocol.io) for servers that run
//! on the web. Anyone can publish there, so the app says so before it adds one.
use std::io;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::{Value, json};

use crate::codex::short;
use crate::process::{Spec, run_text};

const ADDRESS: &str = "https://registry.modelcontextprotocol.io/v0/servers";

/// Web servers that match the words, as `{name, title, about, url}`. At most 20.
pub async fn search(words: &str) -> io::Result<Vec<Value>> {
    let words: String = words.chars().filter(|c| !c.is_control()).take(80).collect();
    let system = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::other("Could not find the Windows system folder."))?;
    let spec = Spec::new(system.join("System32/curl.exe"), std::env::temp_dir()).args([
        "--silent",
        "--max-time",
        "20",
        "--get",
        "--data-urlencode",
        &format!("search={}", words.trim()),
        "--data-urlencode",
        "limit=40",
        "--data-urlencode",
        "version=latest",
        ADDRESS,
    ]);
    let reply = run_text(&spec, "MCP registry search", Duration::from_secs(25)).await?;
    let listing: Value = serde_json::from_str(&reply)
        .map_err(|_| io::Error::other("The MCP registry did not answer."))?;
    Ok(results(&listing))
}

pub fn results(listing: &Value) -> Vec<Value> {
    let mut seen = std::collections::HashSet::new();
    listing["servers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let server = &entry["server"];
            let name = server["name"].as_str()?;
            let url = server["remotes"]
                .as_array()?
                .iter()
                .find(|remote| remote["type"] == "streamable-http")?["url"]
                .as_str()?;
            // A address with a placeholder needs values the person has not given.
            if !url.starts_with("https://") || url.contains('{') || !seen.insert(name) {
                return None;
            }
            let title = server["title"]
                .as_str()
                .filter(|t| !t.is_empty())
                .unwrap_or(name);
            Some(json!({
                "name": name,
                "title": short(title, 40),
                "about": short(server["description"].as_str().unwrap_or_default(), 60),
                "url": url,
            }))
        })
        .take(20)
        .collect()
}

/// A short server name that both providers accept, from the registry name.
pub fn local_name(registry_name: &str) -> String {
    let last = registry_name.rsplit('/').next().unwrap_or(registry_name);
    let plain: String = last
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .take(40)
        .collect();
    plain.trim_matches('-').to_owned()
}
