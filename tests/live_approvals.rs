//! Real trusted turns. Run with `cargo test --test live_approvals -- --ignored`.
use std::path::PathBuf;

use messy_bun::codex::{Ask, TurnOptions};
use messy_bun::discovery::{self, Tool};
use messy_bun::{claude, codex};
use tokio::sync::mpsc;

const PROMPT: &str = "Run the shell command `echo messy > probe.txt` in this folder. \
    Ask for permission if you need it. Then say done.";

fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("messy-approvals-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

/// Answers every question the same way. Returns the folder's probe state and the questions.
async fn turn(provider: &str, yes: bool) -> (bool, Vec<String>) {
    let dir = folder(&format!("{provider}-{yes}"));
    let (approve, mut asked) = mpsc::unbounded_channel::<Ask>();
    let options = TurnOptions {
        trusted: true,
        approve: Some(approve),
        model: (provider == "claude").then(|| "haiku".into()),
        ..Default::default()
    };
    let mut questions = Vec::new();
    let person = async {
        while let Some(ask) = asked.recv().await {
            // Only the probe command may be allowed here.
            let probe = ask.action.contains("probe.txt");
            questions.push(ask.action);
            let _ = ask.reply.send(yes && probe);
        }
    };
    let run = async {
        let result = if provider == "claude" {
            let exe = discovery::find(Tool::Claude).unwrap();
            claude::inspect(&exe, &dir, None, &options, PROMPT, |_| {}).await
        } else {
            let exe = discovery::find(Tool::Codex).unwrap();
            codex::inspect(&exe, &dir, None, &options, PROMPT, |update| {
                if let codex::Update::Text(text) = update {
                    print!("{text}");
                }
            })
            .await
        };
        drop(options);
        result
    };
    let (result, ()) = tokio::join!(run, person);
    result.unwrap();
    let written = dir.join("probe.txt").exists();
    let _ = std::fs::remove_dir_all(&dir);
    (written, questions)
}

async fn check(provider: &str) {
    let (written, questions) = turn(provider, false).await;
    println!("{provider} denied: {questions:?}");
    assert!(!written, "{provider} wrote without a yes");
    assert!(questions.iter().any(|q| q.contains("probe.txt")));
    let (written, questions) = turn(provider, true).await;
    println!("{provider} allowed: {questions:?}");
    assert!(written, "{provider} did not run the allowed command");
}

#[tokio::test]
#[ignore = "uses the signed-in Claude account"]
async fn claude_runs_only_after_a_yes() {
    check("claude").await;
}

#[tokio::test]
#[ignore = "uses the signed-in Codex account"]
async fn codex_runs_only_after_a_yes() {
    check("codex").await;
}
