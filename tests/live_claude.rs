//! Live qualification against the signed-in Claude Code default account. It uses the
//! account's quota, so it only runs on request:
//! `cargo test --test live_claude -- --ignored --nocapture`
use std::cell::Cell;
use std::fs;
use std::process::Command;
use std::time::Duration;

use messy_bun::claude;
use messy_bun::codex::{TurnOptions, Update};
use messy_bun::discovery::{self, Tool};
use messy_bun::store::{NewRun, Store};

/// Provider processes started by this app's adapter that are still alive.
fn left_running() -> usize {
    let script = "(Get-CimInstance Win32_Process | Where-Object { $_.Name -eq 'claude.exe' \
        -and $_.CommandLine -like '*--restricted*--strict-mcp-config*' } | Measure-Object).Count";
    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", script])
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .unwrap()
}

#[tokio::test]
#[ignore = "needs a signed-in account and uses quota"]
async fn a_question_its_steps_a_follow_up_after_restart_and_stop() {
    let root = std::env::temp_dir().join(format!("messybun-live-{}", std::process::id()));
    let folder = root.join("project");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("menu.txt"), "The soup of the day is leek.\n").unwrap();
    let claude_exe = discovery::find(Tool::Claude).unwrap();
    let state = claude::sign_in_state(&claude_exe, None).await.unwrap();
    assert_eq!(state, "signed in");
    let database = root.join("live.db");
    let run = |id: &'static str| NewRun {
        id,
        chat: "live",
        provider: "claude",
        account: "default",
        model: "haiku",
        effort: "",
        project: folder.to_str().unwrap(),
        prompt: "question",
        may_write: false,
    };
    let mut options = TurnOptions {
        model: Some("haiku".into()),
        effort: None,
        resume: None,
        edits: false,
        ..Default::default()
    };

    let mut answer = String::new();
    let mut steps = Vec::new();
    let session = claude::inspect(
        &claude_exe,
        &folder,
        None,
        &options,
        "Read menu.txt and tell me the soup of the day in one short sentence.",
        |update| match update {
            Update::Text(text) => answer.push_str(text),
            Update::Step(line) => steps.push(line.to_owned()),
            Update::CommandResult { .. } => panic!("restricted Claude emitted a command result"),
            Update::Plan(_) | Update::Usage { .. } => {}
        },
    )
    .await
    .unwrap();
    println!("answer {answer:?}\nsteps {steps:?}");
    assert!(answer.to_lowercase().contains("leek"));
    assert!(steps.iter().any(|line| line == "Reading menu.txt"));
    {
        let store = Store::open(&database).unwrap();
        store.begin(&run("one")).unwrap();
        store
            .finish("one", "completed", &answer, &session, "")
            .unwrap();
    }

    // A reopened database stands in for a restarted app. The file is gone, so only the
    // provider's own session can know the answer.
    fs::remove_file(folder.join("menu.txt")).unwrap();
    let store = Store::open(&database).unwrap();
    options.resume = store.resumable("live", "claude", "default").unwrap();
    assert!(options.resume.is_some());
    let mut again = String::new();
    claude::inspect(
        &claude_exe,
        &folder,
        None,
        &options,
        "Without reading any file, which soup was it?",
        |update| {
            if let Update::Text(text) = update {
                again.push_str(text);
            }
        },
    )
    .await
    .unwrap();
    println!("follow up {again:?}");
    assert!(again.to_lowercase().contains("leek"));

    options.resume = None;
    let started = Cell::new(false);
    let long = claude::inspect(
        &claude_exe,
        &folder,
        None,
        &options,
        "Count from 1 to 500, one number per line.",
        |_| started.set(true),
    );
    let stop = async {
        while !started.get() {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        // Without this the check below could pass with nothing ever started.
        assert!(
            left_running() > 0,
            "no provider process found while the run was going"
        );
    };
    tokio::select! {
        result = long => panic!("finished before it could be stopped: {result:?}"),
        () = stop => {}
    }
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(left_running(), 0);
    println!("stopped, nothing left running");
    let _ = fs::remove_dir_all(root);
}

#[tokio::test]
#[ignore = "asks the installed CLI about the signed-in account; no model turn"]
async fn the_account_overview_reports_plan_models_and_limits() {
    let claude_exe = discovery::find(Tool::Claude).unwrap();
    let seen = claude::overview(&claude_exe, None).await.unwrap();
    println!("{seen:#}");
    assert!(!seen["models"].as_array().unwrap().is_empty());
    assert!(!seen["limits"].as_array().unwrap().is_empty());
}

#[tokio::test]
#[ignore = "needs a signed-in account and uses quota"]
async fn every_effort_the_account_offers_is_accepted_and_answered() {
    let claude_exe = discovery::find(Tool::Claude).unwrap();
    let seen = claude::overview(&claude_exe, None).await.unwrap();
    let models = seen["models"].as_array().unwrap();
    let model = models
        .iter()
        .find(|model| !model["efforts"].as_array().unwrap().is_empty())
        .expect("the account reports no model with effort levels");
    let id = model["id"].as_str().unwrap();
    let folder = std::env::temp_dir().join(format!("messybun-effort-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    for effort in model["efforts"].as_array().unwrap() {
        let effort = effort.as_str().unwrap();
        let options = TurnOptions {
            model: Some(id.into()),
            effort: Some(effort.into()),
            resume: None,
            edits: false,
            ..Default::default()
        };
        let mut answer = String::new();
        claude::inspect(
            &claude_exe,
            &folder,
            None,
            &options,
            "Reply with the single word pong.",
            |update| {
                if let Update::Text(text) = update {
                    answer.push_str(text);
                }
            },
        )
        .await
        .unwrap_or_else(|error| panic!("{id} at {effort}: {error}"));
        println!("{id} {effort}: {answer:?}");
        assert!(answer.to_lowercase().contains("pong"), "{id} at {effort}");
    }
    let _ = fs::remove_dir_all(folder);
}
