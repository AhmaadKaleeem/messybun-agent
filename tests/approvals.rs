//! A trusted turn acts only on a yes, and a saved rule matches the exact action only.
use std::path::Path;

use messy_bun::claude;
use messy_bun::codex::{Ask, TurnOptions};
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
    store.set_trusted("a", true).unwrap();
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
    store.set_trusted("a", false).unwrap();
    assert!(!store.trusted("a").unwrap());
    assert!(!store.allowed("a", "codex", "cargo test").unwrap());
}

#[test]
fn a_server_list_keeps_names_and_states_and_drops_targets() {
    let seen = claude::mcp_states(
        "Checking MCP server health\u{2026}\n\n\
         plugin:a:b: https://x.test/mcp?key=SECRET (HTTP) - \u{2714} Connected\n\
         tool: npx -y tool --flag - ! Needs authentication\n",
    );
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0]["name"], "plugin:a:b");
    assert_eq!(seen[0]["state"], "Connected");
    assert_eq!(seen[1]["state"], "Needs authentication");
    assert!(!format!("{seen:?}").contains("SECRET"));
}
