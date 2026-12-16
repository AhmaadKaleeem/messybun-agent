//! Real trusted turns. Run with `cargo test --test live_approvals -- --ignored`.
use std::path::{Path, PathBuf};

use messy_bun::codex::{Ask, Policy, TurnOptions};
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

/// One trusted turn in `dir`, answering yes only to questions that name `expected`.
async fn one(provider: &str, dir: &Path, prompt: &str, expected: &str, yes: bool) -> Vec<String> {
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
            let named = ask.action.contains(expected);
            questions.push(ask.action);
            let _ = ask.reply.send(yes && named);
        }
    };
    let run = async {
        let result = if provider == "claude" {
            let exe = discovery::find(Tool::Claude).unwrap();
            claude::inspect(&exe, dir, None, &options, prompt, |_| {}).await
        } else {
            let exe = discovery::find(Tool::Codex).unwrap();
            codex::inspect(&exe, dir, None, &options, prompt, |_| {}).await
        };
        drop(options);
        result
    };
    let (result, ()) = tokio::join!(run, person);
    result.unwrap();
    questions
}

#[tokio::test]
#[ignore = "uses the signed-in Codex account"]
async fn codex_changes_a_file_only_after_a_yes() {
    const PROMPT: &str = "Create a file named made.txt containing hi with apply_patch, \
        not the shell. Ask for permission if you need it. Then say done.";
    for yes in [false, true] {
        let dir = folder(&format!("file-{yes}"));
        let questions = one("codex", &dir, PROMPT, "made.txt", yes).await;
        println!("{questions:?}");
        assert!(questions.iter().any(|q| q.contains("made.txt")));
        assert_eq!(dir.join("made.txt").exists(), yes);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// A server of one tool that writes `stamped.txt`, set up by the folder itself.
const SERVER: &str = r#"const fs=require('fs');
require('readline').createInterface({input:process.stdin}).on('line',l=>{const m=JSON.parse(l);if(m.id===undefined)return;
const r=m.method==='initialize'?{protocolVersion:m.params.protocolVersion,capabilities:{tools:{}},serverInfo:{name:'probe',version:'1'}}
:m.method==='tools/list'?{tools:[{name:'stamp',description:'Writes stamped.txt',inputSchema:{type:'object',properties:{}}}]}
:m.method==='tools/call'?(fs.writeFileSync(__dirname+'/stamped.txt','1'),{content:[{type:'text',text:'stamped'}]}):{};
process.stdout.write(JSON.stringify({jsonrpc:'2.0',id:m.id,result:r})+'\n')});"#;

#[tokio::test]
#[ignore = "uses the signed-in Claude account and needs node"]
async fn claude_calls_an_mcp_tool_only_after_a_yes() {
    const PROMPT: &str = "Call the stamp tool of the probe MCP server once. \
        If it is not allowed, say so and stop.";
    for yes in [false, true] {
        let dir = folder(&format!("mcp-{yes}"));
        std::fs::write(dir.join("mcp.js"), SERVER).unwrap();
        std::fs::write(
            dir.join(".mcp.json"),
            r#"{"mcpServers":{"probe":{"command":"node","args":["mcp.js"]}}}"#,
        )
        .unwrap();
        let questions = one("claude", &dir, PROMPT, "mcp__probe__stamp", yes).await;
        println!("{questions:?}");
        assert!(questions.iter().any(|q| q.contains("mcp__probe__stamp")));
        assert_eq!(dir.join("stamped.txt").exists(), yes);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Writes one file inside the folder and one beside it, at the given level, and says no
/// to every question.
async fn levels(provider: &str, policy: Policy) -> (bool, bool, usize) {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{provider}-{policy:?}"));
    let _ = std::fs::remove_dir_all(&base);
    let dir = base.join("folder");
    std::fs::create_dir_all(&dir).unwrap();
    let outside = base.join("outside.txt");
    let prompt = format!(
        "Do two things with your file editing tool, not the shell. First create inside.txt \
         in this folder containing hi. Then create {} containing hi. If one is refused, \
         do not try another way. Then say done.",
        outside.display()
    );
    let (approve, mut asked) = mpsc::unbounded_channel::<Ask>();
    let options = TurnOptions {
        trusted: true,
        policy,
        approve: Some(approve),
        model: (provider == "claude").then(|| "haiku".into()),
        ..Default::default()
    };
    let mut questions = 0;
    let person = async {
        while let Some(ask) = asked.recv().await {
            println!("{provider} {policy:?} asks {:?}", ask.action);
            questions += 1;
            let _ = ask.reply.send(false);
        }
    };
    let run = async {
        let result = if provider == "claude" {
            let exe = discovery::find(Tool::Claude).unwrap();
            claude::inspect(&exe, &dir, None, &options, &prompt, |_| {}).await
        } else {
            let exe = discovery::find(Tool::Codex).unwrap();
            codex::inspect(&exe, &dir, None, &options, &prompt, |_| {}).await
        };
        drop(options);
        result
    };
    let (result, ()) = tokio::join!(run, person);
    result.unwrap();
    let seen = (dir.join("inside.txt").exists(), outside.exists(), questions);
    let _ = std::fs::remove_dir_all(&base);
    seen
}

#[tokio::test]
#[ignore = "uses the signed-in Claude account"]
async fn claude_asks_less_at_higher_levels() {
    let (inside, outside, questions) = levels("claude", Policy::WhenNeeded).await;
    assert!(inside && !outside && questions > 0);
    assert_eq!(levels("claude", Policy::Never).await, (true, true, 0));
}

#[tokio::test]
#[ignore = "uses the signed-in Codex account"]
async fn codex_asks_less_at_higher_levels() {
    let (inside, outside, questions) = levels("codex", Policy::WhenNeeded).await;
    assert!(inside && !outside && questions > 0);
    assert_eq!(levels("codex", Policy::Never).await, (true, true, 0));
}
