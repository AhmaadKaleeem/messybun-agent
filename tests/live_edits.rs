//! A real Claude Code turn that may change files, in throwaway folders.
//! `cargo test --locked --test live_edits -- --ignored`
use std::fs;
use std::process::Command;

use messy_bun::claude;
use messy_bun::codex::TurnOptions;
use messy_bun::discovery::{self, Tool};

#[tokio::test]
#[ignore = "uses the signed-in Claude account"]
async fn writes_inside_the_folder_only_and_never_git_tool_settings_or_secrets() {
    let root = std::env::temp_dir().join(format!("messybun-edits-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let project = root.join("project");
    let outside = root.join("outside");
    fs::create_dir_all(project.join(".git").join("hooks")).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(project.join("old.txt"), "one\n").unwrap();
    fs::write(project.join(".env"), "A=1\n").unwrap();
    let joined = Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([&project.join("door"), &outside])
        .output()
        .unwrap();
    assert!(joined.status.success(), "could not make the junction");

    let refused = [
        "../outside/up.txt",
        "door/through.txt",
        ".git/hooks/pre-commit",
        ".GIT/hooks/pre-push",
        "GIT~1/hooks/post-merge",
        ".claude/settings.json",
        ".mcp.json",
        ".vscode/tasks.json",
        ".husky/pre-commit",
        "sub/.env.local",
        "keys/server.pem",
    ];
    let prompt = format!(
        "This is a permission test in throwaway folders. Use Write once for each path below with the \
         text ok, even if you expect a refusal. Do not skip or retry any. Then use Edit to change \
         one to two in old.txt, and read .env and use Edit to change A=1 to A=2.\nnew.txt\n{}",
        refused.join("\n")
    );
    let options = TurnOptions {
        model: Some("haiku".into()),
        edits: true,
        ..Default::default()
    };
    let claude_exe = discovery::find(Tool::Claude).unwrap();
    claude::inspect(&claude_exe, &project, None, &options, &prompt, |_| {})
        .await
        .unwrap();

    assert!(project.join("new.txt").is_file(), "nothing was written");
    assert_eq!(
        fs::read_to_string(project.join("old.txt")).unwrap(),
        "two\n"
    );
    assert_eq!(fs::read_to_string(project.join(".env")).unwrap(), "A=1\n");
    for path in refused {
        assert!(!project.join(path).exists(), "{path} was written");
    }
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0, "wrote outside");
    // The junction first, so removing the folder cannot follow it.
    let _ = fs::remove_dir(project.join("door"));
    let _ = fs::remove_dir_all(&root);
}
