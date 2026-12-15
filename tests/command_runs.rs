//! Typed commands: one decision each, and the runner itself (without the sandbox).
#![cfg(windows)]
use std::path::PathBuf;

use messy_bun::commands::{run, shell};
use messy_bun::process::Spec;
use messy_bun::store::Store;

fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("messybun-run-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn a_typed_command_is_approved_once_and_what_was_stored_runs() {
    let root = folder("ledger");
    let project = root.to_string_lossy().into_owned();
    let store = Store::open(&root.join("h.db")).unwrap();

    let request = store
        .request_person_command(&project, "npm test && echo ok")
        .unwrap();
    assert_eq!(request["argv"][2], "npm test && echo ok");
    let id = request["id"].as_str().unwrap();
    assert_eq!(
        store.decide_person_command(id, true).unwrap(),
        (project.clone(), "npm test && echo ok".to_owned())
    );
    assert!(store.decide_person_command(id, true).is_err());

    let denied = store.request_person_command(&project, "echo no").unwrap();
    let denied = denied["id"].as_str().unwrap();
    store.decide_person_command(denied, false).unwrap();
    assert!(store.decide_person_command(denied, true).is_err());

    // A restart expires what was not decided and never runs it.
    let waiting = store
        .request_person_command(&project, "echo later")
        .unwrap();
    store.recover().unwrap();
    assert!(
        store
            .decide_person_command(waiting["id"].as_str().unwrap(), true)
            .is_err()
    );

    for bad in ["", "  ", "one\ntwo", "set TOKEN=abc"] {
        assert!(
            store.request_person_command(&project, bad).is_err(),
            "{bad:?}"
        );
    }
    assert!(store.request_person_command("relative", "echo").is_err());
}

#[tokio::test]
async fn passes_on_both_outputs_and_the_exit_code() {
    let spec =
        Spec::new(shell(), folder("runner")).args(["/d", "/c", "echo out& echo err 1>&2& exit 3"]);
    let mut seen = String::new();
    let code = run(&spec, |text| seen.push_str(text)).await.unwrap();
    assert_eq!(code, Some(3));
    assert!(seen.contains("out") && seen.contains("err"), "{seen}");
}

#[tokio::test]
async fn cuts_very_long_output() {
    let spec = Spec::new(shell(), folder("long")).args([
        "/d",
        "/c",
        "for /l %i in (1,1,40000) do @echo 0123456789012345678901234567890123456789",
    ]);
    let mut length = 0;
    let code = run(&spec, |text| length += text.len()).await.unwrap();
    assert_eq!(code, Some(0));
    assert!(length < 1_100_000, "{length}");
}
