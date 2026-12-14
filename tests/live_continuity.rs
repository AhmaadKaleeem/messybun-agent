use std::path::Path;

use messy_bun::codex::{TurnOptions, Update};
use messy_bun::discovery::{self, Tool};
use messy_bun::store::{NewRun, Store};
use messy_bun::{claude, codex};

#[tokio::test]
#[ignore = "uses signed-in Claude Code and Codex accounts and model quota"]
async fn a_shared_chat_switches_to_codex_and_resumes_claude_with_only_new_work() {
    let folder = std::env::temp_dir().canonicalize().unwrap();
    let project = folder.to_str().unwrap();
    let database = folder.join(format!(
        "messy-bun-live-continuity-{}.db",
        std::process::id()
    ));
    let claude_exe = discovery::find(Tool::Claude).unwrap();
    let codex_exe = discovery::find(Tool::Codex).unwrap();
    let store = Store::open(&database).unwrap();
    let first = request(
        "one",
        "claude",
        project,
        "Investigate the sample checkout issue.",
    );
    let first_reply = "The sample issue is in the checkout fixture.";
    let mut answer = String::new();
    store.begin(&first).unwrap();
    let claude_handle = claude::inspect(
        &claude_exe, &folder, None, &small(None),
        "Remember the synthetic marker PEAR-173 in this native session. Reply exactly: The sample issue is in the checkout fixture. Do not include the marker in your reply or use tools.",
        collect(&mut answer),
    ).await.unwrap();
    assert_eq!(answer.trim(), first_reply);
    store
        .finish(first.id, "completed", &answer, &claude_handle, "")
        .unwrap();

    let second = request(
        "two",
        "codex",
        project,
        "Propose a correction to the fixture.",
    );
    let next = store.continuation(&second).unwrap();
    assert!(next.session.is_none());
    assert!(next.context.contains(first_reply));
    assert!(!next.context.contains("PEAR-173"));
    store.begin(&second).unwrap();
    let mut answer = String::new();
    let prompt = format!(
        "{}\nReply exactly with 'Checkout result LIME-424' if the earlier reply identified the checkout fixture. Otherwise reply 'No context'. Do not use tools.",
        next.context
    );
    let codex_handle = codex::inspect(
        &codex_exe,
        &folder,
        None,
        &TurnOptions::default(),
        &prompt,
        collect(&mut answer),
    )
    .await
    .unwrap();
    assert_eq!(answer.trim(), "Checkout result LIME-424");
    store
        .finish(second.id, "completed", &answer, &codex_handle, "")
        .unwrap();
    drop(store);

    let store = Store::open(&database).unwrap();
    let third = request(
        "three",
        "claude",
        project,
        "Review the checkout correction.",
    );
    let next = store.continuation(&third).unwrap();
    assert_eq!(next.session.as_deref(), Some(claude_handle.as_str()));
    assert!(next.context.contains("LIME-424"));
    assert!(!next.context.contains(first_reply));
    assert!(!next.context.contains("PEAR-173"));
    let other = NewRun {
        account: "unrelated-profile",
        ..third
    };
    assert!(store.continuation(&other).unwrap().session.is_none());
    store.begin(&third).unwrap();
    let mut answer = String::new();
    let prompt = format!(
        "{}\nReturn your original remembered marker, a slash, then the marker from the checkout result. No spaces or tools.",
        next.context
    );
    let returned = claude::inspect(
        &claude_exe,
        &folder,
        None,
        &small(next.session),
        &prompt,
        collect(&mut answer),
    )
    .await
    .unwrap();
    assert_eq!(answer.trim(), "PEAR-173/LIME-424");
    assert_eq!(returned, claude_handle);
    store
        .finish(third.id, "completed", &answer, &returned, "")
        .unwrap();
    drop(store);
    remove_database(&database);
}

/// The smallest Claude model, so the check costs as little as it can.
fn small(resume: Option<String>) -> TurnOptions {
    TurnOptions {
        model: Some("haiku".into()),
        resume,
        ..Default::default()
    }
}

fn request<'a>(id: &'a str, provider: &'a str, project: &'a str, prompt: &'a str) -> NewRun<'a> {
    NewRun {
        id,
        chat: "live-continuity",
        provider,
        project,
        prompt,
        account: "default",
        model: "",
        effort: "",
        may_write: false,
    }
}

fn collect(answer: &mut String) -> impl FnMut(Update<'_>) + '_ {
    |update| {
        if let Update::Text(text) = update {
            answer.push_str(text);
        }
    }
}

fn remove_database(path: &Path) {
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
}
