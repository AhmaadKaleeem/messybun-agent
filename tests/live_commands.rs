//! Needs Codex with its protected Windows sandbox already set up on this computer.
//! cargo test --locked --test live_commands -- --ignored
#![cfg(windows)]
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use messy_bun::commands::{run, sandboxed, set_up};
use messy_bun::discovery::{self, Tool};
use messy_bun::process::start;
use tokio::io::AsyncReadExt;

/// A project folder and a neighbour that is neither in it nor in a temporary folder.
fn places() -> (PathBuf, PathBuf) {
    let root =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("cmd-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("project")).unwrap();
    fs::create_dir_all(root.join("outside")).unwrap();
    (root.join("project"), root.join("outside"))
}

async fn outcome(line: &str) -> (i32, String) {
    let codex = discovery::find(Tool::Codex).unwrap();
    let (project, _) = places();
    let mut run = start(&sandboxed(&codex, &project, line)).unwrap();
    drop(run.stdin().unwrap());
    let mut out = run.stdout().unwrap();
    let mut err = run.stderr().unwrap();
    let (mut text, mut errors) = (String::new(), String::new());
    let (a, b) = tokio::join!(
        out.read_to_string(&mut text),
        err.read_to_string(&mut errors)
    );
    a.unwrap();
    b.unwrap();
    let code = run.wait().await.unwrap().code().unwrap_or(-1);
    (code, text + &errors)
}

#[tokio::test]
#[ignore]
async fn holds_the_boundary_and_passes_the_result_through() {
    let (code, output) = outcome("echo x> in.txt && echo inside && exit 7").await;
    assert_eq!(code, 7, "{output}");
    assert!(output.contains("inside"), "{output}");
    let (_, output) = outcome("echo x> ..\\outside\\out.txt").await;
    assert!(output.contains("denied"), "{output}");
    let (_, output) = outcome(
        "set HTTP_PROXY=& set HTTPS_PROXY=& set ALL_PROXY=& curl -s -m 8 --noproxy * -o NUL -w net%{http_code} http://1.1.1.1",
    )
    .await;
    assert!(output.contains("net000"), "{output}");
}

#[tokio::test]
#[ignore]
async fn a_typed_line_keeps_its_quotes_and_spaces() {
    let (code, output) = outcome(r#"echo "a b" c^&d && dir /b "." && echo (done)"#).await;
    assert_eq!(code, 0, "{output}");
    assert!(output.contains(r#""a b" c&d"#), "{output}");
    assert!(output.contains("(done)"), "{output}");
}

/// ping and waitfor fail at once inside the sandbox, so PowerShell does the waiting.
/// The command starts a second program that would write child.txt, then would write late.txt.
const SLOW: &str = "echo begun& start /b powershell -NoProfile -Command \"Start-Sleep 9; Set-Content child.txt x\" & powershell -NoProfile -Command Start-Sleep 15 & echo x> late.txt";

/// Without this the stop tests would pass even if nothing was ever going to be written.
#[tokio::test]
#[ignore]
async fn the_slow_command_writes_both_files_when_left_alone() {
    let codex = discovery::find(Tool::Codex).unwrap();
    let (project, _) = places();
    let code = run(&sandboxed(&codex, &project, SLOW), |_| {})
        .await
        .unwrap();
    assert_eq!(code, Some(0));
    assert!(project.join("late.txt").exists());
    assert!(project.join("child.txt").exists());
}

#[tokio::test]
#[ignore]
async fn stop_ends_the_command_and_what_it_started() {
    assert!(set_up());
    let codex = discovery::find(Tool::Codex).unwrap();
    let (project, _) = places();
    let spec = sandboxed(&codex, &project, SLOW);
    let mut seen = String::new();
    // Stopping is dropping the run, as the app does.
    let ended = tokio::time::timeout(
        Duration::from_secs(6),
        run(&spec, |text| seen.push_str(text)),
    )
    .await;
    assert!(ended.is_err(), "ended early {ended:?} {seen}");
    assert!(
        seen.contains("begun"),
        "output arrives while it is still running: {seen}"
    );
    tokio::time::sleep(Duration::from_secs(20)).await;
    assert!(!project.join("late.txt").exists());
    assert!(!project.join("child.txt").exists());
}
