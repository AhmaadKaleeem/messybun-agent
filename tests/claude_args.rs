use messy_bun::checkpoints::UNSAVED_SECRETS;
use messy_bun::claude::turn_args;

fn after<'a>(args: &'a [String], flag: &str) -> &'a str {
    let at = args.iter().position(|arg| arg == flag).expect(flag);
    &args[at + 1]
}

#[test]
fn a_turn_can_only_change_files_when_asked_and_never_run_programs() {
    let read = turn_args(false);
    assert_eq!(after(&read, "--tools"), "Read,Glob,Grep");
    assert_eq!(after(&read, "--permission-mode"), "dontAsk");

    let edit = turn_args(true);
    assert_eq!(after(&edit, "--tools"), "Read,Glob,Grep,Edit,Write");
    assert_eq!(after(&edit, "--permission-mode"), "acceptEdits");
    let denied = after(&edit, "--disallowedTools");
    for name in UNSAVED_SECRETS {
        assert!(denied.contains(&format!("Edit(**/{name})")), "{name}");
    }
    for args in [&read, &edit] {
        assert!(args.iter().any(|arg| arg == "--restricted"));
        assert!(args.iter().any(|arg| arg == "--strict-mcp-config"));
    }
}
