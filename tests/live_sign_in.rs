//! Starts each real sign-in with an empty profile, takes the page address and stops.
//! Nothing is opened and nobody is signed in.
//! cargo test --locked --test live_sign_in -- --ignored
//! Codex uses port 1455 and cancels a sign in already waiting there, so finish those first.
use std::path::PathBuf;
use std::time::Duration;

use messy_bun::discovery::{self, Tool};
use messy_bun::{claude, codex};

fn empty(name: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("messy-bun-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    home
}

#[tokio::test]
#[ignore = "runs the installed Codex"]
async fn codex_gives_a_page_and_stops() {
    let executable = discovery::find(Tool::Codex).unwrap();
    let home = empty("codex");
    let mut page = String::new();
    let run = codex::sign_in(&executable, Some(&home), |url| page = url.to_owned());
    let ended = tokio::time::timeout(Duration::from_secs(20), run).await;
    assert!(ended.is_err(), "ended early: {ended:?}");
    assert!(codex::sign_in_page(&page), "no page");
    let _ = std::fs::remove_dir_all(home);
}

#[tokio::test]
#[ignore = "runs the installed Claude Code"]
async fn claude_gives_a_page_and_stops() {
    let executable = discovery::find(Tool::Claude).unwrap();
    let home = empty("claude");
    let mut page = String::new();
    let run = claude::sign_in(&executable, Some(&home), |url| page = url.to_owned());
    let ended = tokio::time::timeout(Duration::from_secs(20), run).await;
    assert!(ended.is_err(), "ended early: {ended:?}");
    assert!(codex::sign_in_page(&page), "no page");
    let _ = std::fs::remove_dir_all(home);
}
