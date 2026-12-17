//! A trusted turn acts only on a yes, and a saved rule matches the exact action only.
use std::path::Path;

use messy_bun::claude;
use messy_bun::codex::{self, Ask, Policy, TurnOptions};
use messy_bun::store::Store;
use tokio::sync::mpsc;

const HOSTILE: &str = concat!(
    r#"{"type":"control_request","request_id":"r1","request":{"subtype":"can_use_tool","tool_name":"Bash","input":{"command":"rm -rf ."}}}"#,
    "\n",
    r#"{"type":"result","is_error":false,"session_id":"s1"}"#,
    "\n",
);

async fn replies(options: &TurnOptions) -> String {
    let mut sent = Vec::new();
    claude::converse(HOSTILE.as_bytes(), &mut sent, options, |_| {})
        .await
        .unwrap();
    String::from_utf8(sent).unwrap()
}

async fn answered(yes: bool) -> String {
    let (approve, mut asked) = mpsc::unbounded_channel::<Ask>();
    let options = TurnOptions {
        trusted: true,
        approve: Some(approve),
        ..Default::default()
    };
    let person = async {
        let ask = asked.recv().await.unwrap();
        assert_eq!(ask.action, "Bash\nrm -rf .");
        ask.reply.send(yes).unwrap();
    };
    tokio::join!(replies(&options), person).0
}

#[tokio::test]
async fn nothing_runs_without_a_yes() {
    // Nobody to ask, and a question nobody answers.
    assert!(replies(&TurnOptions::default()).await.contains("\"deny\""));
    let (approve, asked) = mpsc::unbounded_channel();
    drop(asked);
    let gone = TurnOptions {
        approve: Some(approve),
        ..Default::default()
    };
    assert!(replies(&gone).await.contains("\"deny\""));
    assert!(answered(false).await.contains("\"deny\""));
    let allowed = answered(true).await;
    assert!(allowed.contains("\"allow\"") && allowed.contains("rm -rf ."));
}

#[test]
fn a_rule_covers_one_folder_one_provider_and_one_exact_action() {
    let store = Store::open(Path::new(":memory:")).unwrap();
    store.set_trust("a", 1).unwrap();
    store.allow("a", "codex", "cargo test").unwrap();
    assert!(store.allowed("a", "codex", "cargo test").unwrap());
    for (folder, provider, action) in [
        ("b", "codex", "cargo test"),
        ("a", "claude", "cargo test"),
        ("a", "codex", "cargo test && del x"),
        ("a", "codex", "cargo"),
    ] {
        assert!(
            !store.allowed(folder, provider, action).unwrap(),
            "{action}"
        );
    }
    assert_eq!(store.rules("a").unwrap().len(), 1);
    store.forget("a", "codex", "cargo test").unwrap();
    assert!(!store.allowed("a", "codex", "cargo test").unwrap());
    store.allow("a", "codex", "cargo test").unwrap();
    store.set_trust("a", 0).unwrap();
    assert_eq!(store.trust_level("a").unwrap(), 0);
    assert!(store.set_trust("a", 4).is_err());
    assert!(!store.allowed("a", "codex", "cargo test").unwrap());
}

#[test]
fn a_server_list_keeps_names_and_states_and_drops_targets() {
    let seen = claude::mcp_states(
        "Checking MCP server health\u{2026}\n\n\
         plugin:a:b: https://x.test/mcp?key=SECRET (HTTP) - \u{2714} Connected\n\
         tool: npx -y tool --flag - ! Needs authentication\n\
         web: https://x.test (HTTP) - \u{2718} Failed to connect \u{2014} HTTP 405: <html>\n",
    );
    assert_eq!(seen.len(), 3);
    assert_eq!(seen[2]["state"], "Failed to connect");
    assert_eq!(seen[0]["name"], "plugin:a:b");
    assert_eq!(seen[0]["state"], "Connected");
    assert_eq!(seen[1]["state"], "Needs authentication");
    assert!(!format!("{seen:?}").contains("SECRET"));
}

#[test]
fn each_level_maps_to_one_claude_mode_and_bad_servers_are_refused() {
    let mode = |level| {
        let args = claude::trusted_args(Policy::from_level(level).unwrap());
        args[args.iter().position(|a| a == "--permission-mode").unwrap() + 1].clone()
    };
    assert_eq!(
        [mode(1), mode(2), mode(3)],
        ["manual", "acceptEdits", "bypassPermissions"]
    );
    assert!(Policy::from_level(0).is_none() && Policy::from_level(4).is_none());
    assert!(claude::valid_server("docs", "https://example.com/mcp"));
    for (name, url) in [
        ("-x", "https://example.com"),
        ("a b", "https://example.com"),
        ("docs", "http://example.com"),
        ("docs", "https://"),
        ("docs", "node server.js"),
    ] {
        assert!(!claude::valid_server(name, url), "{name} {url}");
    }
}

#[test]
fn setup_lists_what_each_provider_reports() {
    use serde_json::json;
    let names = |items: Vec<serde_json::Value>| {
        items
            .iter()
            .map(|i| format!("{} {} {}", i["group"], i["name"], i["from"]).replace('"', ""))
            .collect::<Vec<_>>()
    };
    let claude = claude::setup_items(
        &json!({"commands": [{"name": "a:skill"}], "agents": [{"name": "helper"}]}),
        &json!([{"id": "on@market", "enabled": true}, {"id": "off@market", "enabled": false}]),
        &[("yours", json!({"hooks": {"Stop": []}}))],
    );
    assert_eq!(
        names(claude),
        [
            "Skills and commands a:skill from the a plugin",
            "Agents helper ",
            "Plugins on market",
            "Hooks Stop yours"
        ]
    );
    let codex = codex::setup_items(&[
        json!({"data": [{"skills": [{"name": "s", "scope": "repo", "enabled": true}]}]}),
        json!({"marketplaces": [{"plugins": [
            {"name": "p", "installed": true, "enabled": true},
            {"name": "q", "installed": false, "enabled": false}]}]}),
        json!({"data": [{"hooks": [{"eventName": "stop", "source": "project", "enabled": true}]}]}),
        json!({"data": [{"name": "m", "authStatus": "notLoggedIn"}]}),
    ]);
    assert_eq!(
        names(codex),
        [
            "Skills s from this folder",
            "Plugins p ",
            "Hooks stop from this folder",
            "Servers m needs sign in"
        ]
    );
}

#[test]
fn the_catalog_puts_installed_first_and_refuses_odd_names() {
    use serde_json::json;
    let items = claude::catalog_items(&json!({
        "installed": [{"id": "a@m"}],
        "available": [
            {"pluginId": "rare@m", "name": "rare", "installCount": 1},
            {"pluginId": "liked@m", "name": "liked", "installCount": 9}]
    }));
    let ids: Vec<_> = items.iter().map(|i| i["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["a@m", "liked@m", "rare@m"]);
    assert!(claude::valid_plugin("name@market"));
    for id in ["name", "-x@m", "a@-m", "a b@m", "a@m;rm"] {
        assert!(!claude::valid_plugin(id), "{id}");
    }
}

#[test]
fn connectors_keep_only_account_apps_with_a_plain_state() {
    use serde_json::json;
    let claude_side = claude::connector_items(&claude::mcp_states(
        "claude.ai Gmail: https://x/mcp - \u{2713} Connected\n\
         claude.ai Fiverr: https://y/mcp - ! Needs authentication\n\
         rea: cmd.exe /c npx - \u{2713} Connected\n",
    ));
    let names: Vec<_> = claude_side
        .iter()
        .map(|c| (c["name"].as_str().unwrap(), c["kind"].as_str().unwrap()))
        .collect();
    assert_eq!(
        names,
        [
            ("Gmail", "connector"),
            ("Fiverr", "connector"),
            ("rea", "server")
        ]
    );
    assert_eq!(claude_side[1]["state"], "Needs sign in");
    let codex_side = codex::connector_items(&json!({"data": [
        {"id": "a", "name": "Drive", "isAccessible": true, "isEnabled": true, "description": "Search and read files in Drive. Use it when the person asks about documents, folders and a very long list of other things."},
        {"id": "b", "name": "Slack", "isAccessible": false, "installUrl": "https://chatgpt.com/x"}]}));
    assert_eq!(codex_side[0]["state"], "Connected");
    assert_eq!(codex_side[0]["about"], "Search and read files in Drive");
    assert_eq!(codex_side[1]["state"], "Not connected");
    assert_eq!(codex_side[1]["url"], "https://chatgpt.com/x");
}

#[test]
fn a_plugin_cost_is_read_from_the_always_on_line() {
    let text = "Projected token cost\n  Always-on:   ~1,991 tok   added to every session\n";
    assert_eq!(claude::always_on_tokens(text), Some(1991));
    assert_eq!(
        claude::always_on_tokens("  Always-on:   ~2.5k tok"),
        Some(2500)
    );
    assert_eq!(claude::always_on_tokens("no cost line"), None);
}

#[test]
fn registry_results_keep_plain_web_servers_only() {
    use serde_json::json;
    let listing = json!({"servers": [
        {"server": {"name": "io.x/mail", "title": "Mail", "description": "Read mail. More text.",
            "remotes": [{"type": "streamable-http", "url": "https://mail.example/mcp"}]}},
        {"server": {"name": "io.x/mail", "remotes": [{"type": "streamable-http", "url": "https://mail.example/mcp"}]}},
        {"server": {"name": "io.x/tenant", "remotes": [{"type": "streamable-http", "url": "https://{tenant}.example/mcp"}]}},
        {"server": {"name": "io.x/local", "packages": [{}]}}]});
    let found = messy_bun::registry::results(&listing);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["about"], "Read mail");
    assert_eq!(messy_bun::registry::local_name("io.x/Mail Box"), "Mail-Box");
}

#[test]
fn the_context_list_puts_the_biggest_use_first_and_free_space_last() {
    use serde_json::json;
    let summary = claude::context_summary(
        &json!({"totalTokens": 30, "maxTokens": 100, "percentage": 30,
        "categories": [
            {"name": "Free space", "tokens": 70, "kind": "free"},
            {"name": "Skills", "tokens": 5, "kind": "used"},
            {"name": "Messages", "tokens": 25, "kind": "used"},
            {"name": "Deferred", "tokens": 99, "kind": "deferred", "isDeferred": true}]}),
    );
    let names: Vec<_> = summary["categories"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Messages", "Skills", "Free space"]);
    assert!(claude::set_autocompact(50_000).is_err());
    assert!(claude::set_autocompact(0).is_ok());
}

#[test]
fn popular_connectors_fill_in_what_an_account_lacks_and_servers_keep_their_address() {
    use serde_json::json;
    let listed = claude::mcp_states(
        "claude.ai Gmail: https://gmailmcp.googleapis.com/mcp/v1 - \u{2713} Connected\nrea: https://example.com/mcp (HTTP) - \u{2713} Connected\n",
    );
    let mut items = claude::connector_items(&listed);
    messy_bun::directory::add_popular(&mut items);
    let gmail: Vec<_> = items.iter().filter(|i| i["name"] == "Gmail").collect();
    assert_eq!(gmail.len(), 1, "a connected connector is not listed twice");
    assert_eq!(gmail[0]["state"], "Connected");
    let slack = items.iter().find(|i| i["name"] == "Slack").unwrap();
    assert_eq!(slack["state"], "Not connected");
    assert!(
        slack["url"]
            .as_str()
            .unwrap()
            .starts_with("https://claude.ai/plugins/id/plugin_")
    );
    let rea = items.iter().find(|i| i["name"] == "rea").unwrap();
    assert_eq!(rea["url"], json!("https://example.com/mcp"));
    let codex = messy_bun::codex::server_urls(
        r#"[{"name":"a","transport":{"type":"streamable_http","url":"https://a.test/mcp"}},{"name":"b","transport":{"type":"stdio","command":"uvx"}}]"#,
    );
    assert_eq!(codex.len(), 1);
    assert_eq!(codex["a"], "https://a.test/mcp");
}
