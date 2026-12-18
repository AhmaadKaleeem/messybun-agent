use std::path::PathBuf;

use messy_bun::store::{NewRun, Store};
use serde_json::json;

fn database(name: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("messy-bun-git-runs-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    folder.join("history.db")
}

fn run<'a>(id: &'a str, chat: &'a str, project: &'a str, may_write: bool) -> NewRun<'a> {
    NewRun {
        id,
        chat,
        provider: "codex",
        account: "default",
        model: "",
        effort: "",
        project,
        prompt: "work",
        may_write,
    }
}

#[test]
fn a_writing_run_blocks_git_actions_in_its_project() {
    let path = database("block");
    let store = Store::open(&path).unwrap();
    assert!(!store.writing_run("C:/work").unwrap());

    store.begin(&run("read", "a", "C:/work", false)).unwrap();
    assert!(!store.writing_run("C:/work").unwrap());

    store.begin(&run("write", "b", "C:/work", true)).unwrap();
    assert!(store.writing_run("C:/work").unwrap());
    assert!(!store.writing_run("C:/other").unwrap());

    store.finish("write", "completed", "", "", "").unwrap();
    assert!(!store.writing_run("C:/work").unwrap());
    drop(store);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn keeps_the_last_hundred_git_actions_for_each_project() {
    let path = database("actions");
    let store = Store::open(&path).unwrap();
    let mut first = 0;
    for n in 0..102 {
        let id = store
            .add_git_action("C:/work", &json!({ "label": format!("Action {n}") }))
            .unwrap();
        if n == 0 {
            first = id;
        }
    }
    let other = store
        .add_git_action("C:/other", &json!({ "label": "Elsewhere" }))
        .unwrap();
    let listed = store.git_actions("C:/work").unwrap();
    assert_eq!(listed.len(), 100);
    assert_eq!(listed[0]["label"], "Action 101");
    assert_eq!(listed[99]["label"], "Action 2");
    assert!(store.git_action("C:/work", first).unwrap().is_none());
    assert!(store.git_action("C:/work", other).unwrap().is_none());
    let newest = listed[0]["id"].as_i64().unwrap();
    assert_eq!(
        store.git_action("C:/work", newest).unwrap().unwrap()["label"],
        "Action 101"
    );
    assert!(store.remove_git_action("C:/work", newest).unwrap());
    assert!(store.git_action("C:/work", newest).unwrap().is_none());
    drop(store);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}
