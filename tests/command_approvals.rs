use messy_bun::store::{NewRun, ProjectCommand, Store};

#[test]
fn a_denied_or_consumed_request_cannot_be_run() {
    let store = Store::open(std::path::Path::new(":memory:")).unwrap();
    let requested = store
        .request_command("project", "git.exe", "app-data")
        .unwrap();
    let id = requested["id"].as_str().unwrap();
    assert!(
        store
            .request_command("project", "other.exe", "elsewhere")
            .is_err()
    );
    assert!(store.finish_command(id, "completed", Some(0)).is_err());
    store.decide_command(id, false).unwrap();
    assert!(store.decide_command(id, true).is_err());
    assert_eq!(
        store.command_requests("project").unwrap()[0]["status"],
        "denied"
    );
    assert!(
        store
            .command_requests("different-project")
            .unwrap()
            .is_empty()
    );

    let requested = store
        .request_command("project", "git.exe", "app-data")
        .unwrap();
    let id = requested["id"].as_str().unwrap();
    assert_eq!(
        store.decide_command(id, true).unwrap(),
        ("git.exe".into(), "app-data".into())
    );
    assert!(store.decide_command(id, true).is_err());
    store.finish_command(id, "failed", Some(3)).unwrap();
    assert!(store.finish_command(id, "completed", Some(0)).is_err());
    let records = store.command_requests("project").unwrap();
    assert_eq!(records[0]["status"], "failed");
    assert_eq!(records[0]["exitCode"], 3);
}

#[test]
fn restart_expires_waiting_requests_and_never_replays_running_commands() {
    let folder =
        std::env::temp_dir().join(format!("messy-bun-command-audit-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("ledger.db");
    let store = Store::open(&path).unwrap();
    let denied = store
        .request_command("project", "git.exe", "app-data")
        .unwrap();
    store
        .decide_command(denied["id"].as_str().unwrap(), false)
        .unwrap();
    let active = store
        .request_command("project", "git.exe", "app-data")
        .unwrap();
    store
        .decide_command(active["id"].as_str().unwrap(), true)
        .unwrap();
    let pending = store
        .request_command("project", "git.exe", "app-data")
        .unwrap();
    drop(store);

    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.recover().unwrap(), 0);
    let records = reopened.command_requests("project").unwrap();
    assert_eq!(records[0]["status"], "expired");
    assert_eq!(records[1]["status"], "interrupted");
    assert_eq!(records[2]["status"], "denied");
    assert!(
        reopened
            .decide_command(pending["id"].as_str().unwrap(), true)
            .is_err()
    );
    assert!(
        reopened
            .decide_command(active["id"].as_str().unwrap(), true)
            .is_err()
    );
    drop(reopened);
    for file in ["ledger.db", "ledger.db-shm", "ledger.db-wal"] {
        let _ = std::fs::remove_file(folder.join(file));
    }
    let _ = std::fs::remove_dir(folder);
}

#[test]
fn project_approval_matches_exact_argv_and_cannot_outlive_the_run() {
    let store = Store::open(std::path::Path::new(":memory:")).unwrap();
    let project_path = std::env::temp_dir();
    let program_path = std::env::current_exe().unwrap();
    let project = project_path.to_str().unwrap();
    let program = program_path.to_str().unwrap();
    let run = NewRun {
        id: "run",
        chat: "chat",
        provider: "codex",
        account: "default",
        model: "",
        effort: "",
        project,
        prompt: "Run the tests",
        may_write: false,
    };
    store.begin(&run).unwrap();
    let args = ["test".to_owned(), "--locked".to_owned()];
    let command = ProjectCommand {
        run: run.id,
        project,
        program,
        cwd: project,
        argv: &args,
    };
    let requested = store.request_project_command(&command).unwrap();
    let id = requested["id"].as_str().unwrap();
    assert_eq!(requested["argv"], serde_json::json!(["test", "--locked"]));
    let changed_args = ["test".to_owned()];
    let changed = ProjectCommand {
        argv: &changed_args,
        ..command
    };
    assert!(store.decide_project_command(id, &changed, true).is_err());
    assert!(store.decide_command(id, true).is_err());
    store.decide_project_command(id, &command, true).unwrap();
    assert!(store.decide_project_command(id, &command, true).is_err());
    store.finish_command(id, "completed", Some(0)).unwrap();
    let later = store.request_project_command(&command).unwrap();
    store.finish(run.id, "cancelled", "", "", "").unwrap();
    let later_id = later["id"].as_str().unwrap();
    assert!(
        store
            .decide_project_command(later_id, &command, true)
            .is_err()
    );
    assert_eq!(
        store.command_requests(project).unwrap()[0]["status"],
        "expired"
    );
}
