use std::path::PathBuf;

use messy_bun::store::{ExecutionEvidence, NewRun, Rules, Store};
use serde_json::{Value, json};

fn database(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("messy-bun-{name}-{}.db", std::process::id()));
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
    path
}

fn run<'a>(id: &'a str, chat: &'a str, may_write: bool) -> NewRun<'a> {
    NewRun {
        id,
        chat,
        provider: "claude",
        account: "default",
        model: "",
        effort: "",
        project: "C:\\work",
        prompt: "question",
        may_write,
    }
}

fn status<'a>(tasks: &'a [Value], id: &str) -> &'a Value {
    &tasks.iter().find(|task| task["id"] == id).unwrap()["status"]
}

/// The store is dropped without finishing its runs, which is what a crash leaves behind.
#[test]
fn a_cut_off_run_survives_restart_and_is_marked_not_resent() {
    let path = database("crash");
    {
        let store = Store::open(&path).unwrap();
        store.begin(&run("read", "a", false)).unwrap();
        store.begin(&run("write", "b", true)).unwrap();
        store.begin(&run("done", "c", true)).unwrap();
        store.output("read", "half an answer").unwrap();
        store
            .finish("done", "completed", "answer", "s1", "")
            .unwrap();
    }
    let store = Store::open(&path).unwrap();
    assert_eq!(store.recover().unwrap(), 2);
    let tasks = store.tasks().unwrap();
    assert_eq!(status(&tasks, "read"), "interrupted");
    assert_eq!(status(&tasks, "write"), "uncertain");
    assert_eq!(status(&tasks, "done"), "completed");
    assert_eq!(tasks[2]["output"], "half an answer");
    assert_eq!(store.recover().unwrap(), 0);
}

#[test]
fn a_reused_id_and_a_follow_up_into_another_folder_are_refused() {
    let store = Store::open(&database("guard")).unwrap();
    store.begin(&run("one", "a", false)).unwrap();
    assert!(store.begin(&run("one", "a", false)).is_err());
    let mut elsewhere = run("two", "a", false);
    elsewhere.project = "C:\\other";
    assert!(store.begin(&elsewhere).is_err());
    elsewhere.chat = "b";
    store.begin(&elsewhere).unwrap();
}

#[test]
fn old_chats_are_imported_once_and_decisions_and_deletion_are_kept() {
    let path = database("import");
    let old = [
        json!({"id": "new", "chat": "old", "provider": "codex", "account": "default", "project": "p",
            "prompt": "second", "status": "running", "started": 2}),
        json!({"id": "old", "provider": "codex", "account": "default", "project": "p",
            "prompt": "first", "status": "completed", "output": "hi", "steps": ["Reading notes.txt"], "decisions": {"0": {"kept": false}}}),
        json!({"id": "bad", "status": "nonsense"}),
    ];
    let mut store = Store::open(&path).unwrap();
    store.import(&old).unwrap();
    store.decide("new", &json!({"1": {"kept": false}})).unwrap();
    store.import(&old).unwrap();
    drop(store);
    let mut store = Store::open(&path).unwrap();
    let tasks = store.tasks().unwrap();
    assert_eq!(tasks.len(), 2);
    assert_eq!(store.projects().unwrap().len(), 1);
    assert_eq!(tasks[0]["id"], "new");
    assert_eq!(tasks[0]["status"], "interrupted");
    assert_eq!(tasks[0]["decisions"]["1"]["kept"], false);
    assert_eq!(tasks[1]["chat"], "old");
    assert_eq!(tasks[1]["steps"], json!(["Reading notes.txt"]));
    assert_eq!(tasks[1]["decisions"]["0"]["kept"], false);
    store.delete_chat("old").unwrap();
    store.import(&old).unwrap();
    assert!(store.tasks().unwrap().is_empty());
}

#[test]
fn projects_and_their_instructions_survive_restart() {
    let path = database("projects");
    let store = Store::open(&path).unwrap();
    store.set_instructions("C:\\a", "  Use tabs.  ").unwrap();
    store.open_project("C:\\b").unwrap();
    store.open_project("C:\\a").unwrap();
    assert!(
        store
            .set_instructions("C:\\a", &"x".repeat(17 * 1024))
            .is_err()
    );
    drop(store);
    let store = Store::open(&path).unwrap();
    let projects = store.projects().unwrap();
    assert_eq!(projects.len(), 2);
    assert_eq!(projects[0]["path"], "C:\\a");
    assert_eq!(store.instructions("C:\\a").unwrap(), "Use tabs.");
    assert_eq!(store.instructions("C:\\unknown").unwrap(), "");
}

#[test]
fn deleting_a_folder_removes_its_saved_data_only_and_not_while_a_chat_works() {
    let store = Store::open(&database("delete-folder")).unwrap();
    store.set_instructions("C:\\a", "Use tabs.").unwrap();
    store.open_project("C:\\b").unwrap();
    for (id, chat, project) in [("1", "c1", "C:\\a"), ("2", "c2", "C:\\b")] {
        store
            .begin(&NewRun {
                id,
                chat,
                provider: "claude",
                account: "default",
                model: "",
                effort: "",
                project,
                prompt: "hi",
                may_write: false,
            })
            .unwrap();
    }
    assert!(store.delete_project_data("C:\\a").is_err());
    store.finish("1", "completed", "", "", "").unwrap();
    store.delete_project_data("C:\\a").unwrap();
    store.delete_project_data("C:\\never").unwrap();
    let paths: Vec<_> = store
        .projects()
        .unwrap()
        .iter()
        .map(|p| p["path"].clone())
        .collect();
    assert_eq!(paths, ["C:\\b"]);
    assert_eq!(store.instructions("C:\\a").unwrap(), "");
    let chats: Vec<_> = store
        .tasks()
        .unwrap()
        .iter()
        .map(|t| t["project"].clone())
        .collect();
    assert_eq!(chats, ["C:\\b"]);
}

#[test]
fn a_follow_up_resumes_only_the_last_finished_turn_of_the_same_account() {
    let store = Store::open(&database("resume")).unwrap();
    let resumable =
        |provider: &str, account: &str| store.resumable("a", provider, account).unwrap();
    assert_eq!(resumable("claude", "default"), None);
    store.begin(&run("one", "a", false)).unwrap();
    assert_eq!(resumable("claude", "default"), None);
    store
        .finish("one", "completed", "answer", "sess-1", "")
        .unwrap();
    assert_eq!(resumable("claude", "default").as_deref(), Some("sess-1"));
    assert_eq!(resumable("claude", "work"), None);
    assert_eq!(resumable("codex", "default"), None);
    store.begin(&run("two", "a", false)).unwrap();
    store.finish("two", "failed", "", "", "boom").unwrap();
    assert_eq!(resumable("claude", "default"), None);
    store.begin(&run("three", "a", false)).unwrap();
    store
        .finish("three", "completed", "answer", "--help", "")
        .unwrap();
    assert_eq!(resumable("claude", "default"), None);
    store.steps("three", &["Reading a.js".to_owned()]).unwrap();
    assert_eq!(store.tasks().unwrap()[0]["steps"][0], "Reading a.js");
}

#[test]
fn removing_an_account_waits_for_its_run_and_drops_its_sessions() {
    let store = Store::open(&database("forget")).unwrap();
    store.begin(&run("one", "a", false)).unwrap();
    assert!(store.forget_account("claude", "default").is_err());
    store
        .finish("one", "completed", "answer", "sess-1", "")
        .unwrap();
    store.forget_account("claude", "default").unwrap();
    assert_eq!(store.resumable("a", "claude", "default").unwrap(), None);
}

#[test]
fn provider_switches_share_a_chat_and_resume_only_with_intervening_evidence() {
    let path = database("handoff");
    let store = Store::open(&path).unwrap();
    let mut claude = run("first", "shared", false);
    claude.prompt = "Fix the invoice totals";
    store.begin(&claude).unwrap();
    store
        .finish("first", "completed", "Initial diagnosis", "claude-abc", "")
        .unwrap();

    let mut codex = run("second", "shared", false);
    codex.provider = "codex";
    codex.prompt = "Implement the fix";
    let next = store.continuation(&codex).unwrap();
    assert_eq!(next.session, None);
    assert!(next.context.contains("Initial diagnosis"));
    store.begin(&codex).unwrap();
    store
        .record_evidence(
            "second",
            "C:\\work",
            ExecutionEvidence::NativeCommand {
                status: "completed",
                exit_code: Some(0),
            },
        )
        .unwrap();
    store
        .steps("second", &["Tests: 12 passed".to_owned()])
        .unwrap();
    store
        .finish(
            "second",
            "completed",
            "Updated invoice.rs\nOPENAI_API_KEY=private",
            "codex-xyz",
            "",
        )
        .unwrap();
    store
        .decide(
            "first",
            &json!({"0":{"kept":true,"after":"private saved file contents"}}),
        )
        .unwrap();
    assert!(
        store
            .record_evidence(
                "second",
                "wrong folder",
                ExecutionEvidence::FileKept("invoice.rs")
            )
            .is_err()
    );
    store
        .record_evidence(
            "second",
            "C:\\work",
            ExecutionEvidence::FileKept("invoice.rs"),
        )
        .unwrap();
    drop(store);

    let store = Store::open(&path).unwrap();
    let follow_up = run("third", "shared", false);
    let next = store.continuation(&follow_up).unwrap();
    assert_eq!(next.session.as_deref(), Some("claude-abc"));
    assert!(next.context.contains("Updated invoice.rs"));
    assert!(next.context.contains("Tests: 12 passed"));
    assert!(next.context.contains("1 kept, 0 skipped"));
    assert!(
        next.context
            .contains("Provider command: completed (exit 0)")
    );
    assert!(next.context.contains("file invoice.rs: kept"));
    assert!(!next.context.contains("Initial diagnosis"));
    assert!(!next.context.contains("private"));
    assert!(
        store
            .continuation(&NewRun {
                account: "work",
                ..follow_up
            })
            .unwrap()
            .session
            .is_none()
    );
    assert!(
        store
            .continuation(&NewRun {
                may_write: true,
                ..follow_up
            })
            .unwrap()
            .session
            .is_none()
    );
    assert!(
        store
            .continuation(&NewRun {
                project: "another folder",
                ..follow_up
            })
            .is_err()
    );
    store.begin(&follow_up).unwrap();
    assert!(store.begin(&run("fourth", "shared", false)).is_err());
    store
        .finish("third", "completed", "", "claude-abc", "")
        .unwrap();
    let after_ack = store.continuation(&run("fourth", "shared", false)).unwrap();
    assert!(!after_ack.context.contains("Provider command:"));
    assert!(!after_ack.context.contains("file invoice.rs:"));
}

#[test]
fn only_explicit_project_notes_become_confirmed_or_unresolved_context() {
    let store = Store::open(&database("project-context")).unwrap();
    store.open_project("project").unwrap();
    store.set_instructions("project", "Use tabs.\nDecision: Keep offline mode.\nOpen requirement: Review CSV export.\nDecision: PASSWORD=private").unwrap();
    let context = store.project_context("project").unwrap();
    assert!(context.contains("Instructions for this project:\nUse tabs."));
    assert!(context.contains("Confirmed project decisions:\nKeep offline mode."));
    assert!(context.contains("Unresolved project requirements:\nReview CSV export."));
    assert!(!context.contains("private"));
    assert!(store.project_context("other").unwrap().is_empty());
}

#[test]
fn a_summary_stands_for_older_turns_in_a_handoff_and_the_history_stays_whole() {
    let store = Store::open(&database("summary")).unwrap();
    let mut first = run("one", "chat", false);
    first.prompt = "Fix the invoice totals";
    store.begin(&first).unwrap();
    store
        .finish(
            "one",
            "completed",
            "The rounding is wrong in totals.rs",
            "claude-1",
            "",
        )
        .unwrap();
    let (recorded, handoff) = store.chat_size("chat").unwrap();
    assert!(recorded > 0 && handoff > 0);

    store
        .set_summary("chat", "Task: fix totals. Found: rounding in totals.rs.")
        .unwrap();
    let mut codex = run("two", "chat", false);
    codex.provider = "codex";
    let next = store.continuation(&codex).unwrap();
    assert!(next.context.contains("Found: rounding in totals.rs."));
    assert!(
        !next
            .context
            .contains("The rounding is wrong in totals.rs\n"),
        "{}",
        next.context
    );
    // The original turn is still recorded.
    assert_eq!(store.chat_size("chat").unwrap().0, recorded);
    store
        .set_usage("chat", "codex", "default", 40_000, 200_000)
        .unwrap();
    assert_eq!(
        store.usage("chat", "codex", "default").unwrap(),
        Some((40_000, 200_000))
    );
    store.delete_chat("chat").unwrap();
    assert_eq!(store.usage("chat", "codex", "default").unwrap(), None);
    assert_eq!(store.summary("chat").unwrap(), None);
}

fn rules(priority: i64, group: &str, projects: &[&str], models: &[&str]) -> Rules {
    Rules {
        priority,
        group: group.to_owned(),
        projects: projects.iter().map(|text| (*text).to_owned()).collect(),
        models: models.iter().map(|text| (*text).to_owned()).collect(),
    }
}

#[test]
fn account_rules_survive_a_restart() {
    let path = database("rules-restart");
    {
        let store = Store::open(&path).unwrap();
        store
            .set_account_rules(
                "codex",
                "work",
                &rules(5, "team", &["C:\\work"], &["gpt-6"]),
            )
            .unwrap();
    }
    let store = Store::open(&path).unwrap();
    let saved = store.account_rules("codex", "work").unwrap();
    assert_eq!(saved, rules(5, "team", &["C:\\work"], &["gpt-6"]));
    // An account with no saved rules has the open default.
    assert_eq!(
        store.account_rules("codex", "other").unwrap(),
        rules(0, "", &[], &[])
    );
}

#[test]
fn a_limited_account_refuses_other_projects_and_models() {
    let store = Store::open(&database("rules-limits")).unwrap();
    store
        .set_account_rules("claude", "work", &rules(0, "", &["C:\\work"], &["sonnet"]))
        .unwrap();
    store
        .check_allowed("claude", "work", "C:\\work", "sonnet")
        .unwrap();
    // No model chosen means the provider's own default, so the model limit does not apply.
    store
        .check_allowed("claude", "work", "C:\\work", "")
        .unwrap();
    let project = store
        .check_allowed("claude", "work", "C:\\home", "sonnet")
        .unwrap_err();
    assert!(
        project.to_string().contains("not allowed in this folder"),
        "{project}"
    );
    let model = store
        .check_allowed("claude", "work", "C:\\work", "opus")
        .unwrap_err();
    assert!(
        model.to_string().contains("not allowed to use opus"),
        "{model}"
    );
    // Other accounts keep working.
    store
        .check_allowed("claude", "default", "C:\\home", "opus")
        .unwrap();
}

#[test]
fn removing_an_account_drops_its_rules() {
    let store = Store::open(&database("rules-remove")).unwrap();
    store
        .set_account_rules("codex", "work", &rules(3, "g", &[], &[]))
        .unwrap();
    store.forget_account("codex", "work").unwrap();
    assert_eq!(
        store.account_rules("codex", "work").unwrap(),
        rules(0, "", &[], &[])
    );
}
#[test]
fn an_account_can_be_turned_off_for_one_folder_and_on_again() {
    let path = database("account-off");
    {
        let store = Store::open(&path).unwrap();
        store
            .set_account_off("claude", "work", "C:\\work", true)
            .unwrap();
        let refused = store
            .check_allowed("claude", "work", "C:\\work", "")
            .unwrap_err();
        assert!(
            refused.to_string().contains("turned off in this folder"),
            "{refused}"
        );
        // Other folders and other accounts are not touched.
        store
            .check_allowed("claude", "work", "C:\\home", "")
            .unwrap();
        store
            .check_allowed("claude", "default", "C:\\work", "")
            .unwrap();
    }
    // The switch survives a restart.
    let store = Store::open(&path).unwrap();
    assert_eq!(
        store.accounts_off("C:\\work").unwrap(),
        vec![json!({"provider": "claude", "account": "work"})]
    );
    assert!(store.accounts_off("C:\\home").unwrap().is_empty());
    store
        .set_account_off("claude", "work", "C:\\work", false)
        .unwrap();
    store
        .check_allowed("claude", "work", "C:\\work", "")
        .unwrap();
    assert!(store.accounts_off("C:\\work").unwrap().is_empty());
}

#[test]
fn removing_an_account_also_turns_it_on_again_in_every_folder() {
    let store = Store::open(&database("account-off-remove")).unwrap();
    store
        .set_account_off("codex", "work", "C:\\work", true)
        .unwrap();
    store.forget_account("codex", "work").unwrap();
    store
        .check_allowed("codex", "work", "C:\\work", "")
        .unwrap();
}


#[test]
fn the_restore_point_of_a_run_survives_a_restart() {
    let path = database("restore-point");
    let store = Store::open(&path).unwrap();
    store.begin(&run("one", "a", true)).unwrap();
    store.begin(&run("two", "b", false)).unwrap();
    store.set_restore("one", "0001-abcd").unwrap();
    store.set_restore_end("one", "0002-beef").unwrap();
    drop(store);

    let tasks = Store::open(&path).unwrap().tasks().unwrap();
    let task = |id: &str| tasks.iter().find(|task| task["id"] == id).unwrap();
    assert_eq!(task("one")["restore"], "0001-abcd");
    assert_eq!(task("one")["restoreEnd"], "0002-beef");
    // A run that never saved a restore point has none to show.
    assert!(task("two").get("restore").is_none());
}
