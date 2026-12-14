use std::fs;

use messy_bun::edits::{apply, revert};

#[test]
fn approved_changes_stay_inside_the_project_and_can_be_undone() {
    let root = std::env::temp_dir().join(format!("messy-bun-edits-{}", std::process::id()));
    let project = root.join("project");
    fs::create_dir_all(project.join(".git")).unwrap();
    fs::write(project.join("a.txt"), "one\r\ntwo\r\nthree\r\n").unwrap();

    let done = apply(&project, "a.txt", "two\n", "2\n").unwrap();
    assert_eq!(done.after, "one\r\n2\r\nthree\r\n");
    revert(&project, "a.txt", done.before.as_deref(), &done.after).unwrap();
    assert_eq!(
        fs::read_to_string(project.join("a.txt")).unwrap(),
        "one\r\ntwo\r\nthree\r\n"
    );

    // Missing or repeated text changes nothing.
    assert!(apply(&project, "a.txt", "four", "4").is_err());
    assert!(apply(&project, "a.txt", "\n", "").is_err());

    // Only whole lines match: "x = 1" must not rewrite "max = 10;".
    fs::write(project.join("b.txt"), "max = 10;\n").unwrap();
    assert!(apply(&project, "b.txt", "x = 1", "x = 2").is_err());

    // A new file is created and removed again by undo, unless it was edited since.
    let made = apply(&project, "sub/new.txt", "", "hi").unwrap();
    assert!(apply(&project, "sub/new.txt", "", "again").is_err());
    fs::write(project.join("sub/new.txt"), "mine").unwrap();
    assert!(revert(&project, "sub/new.txt", None, &made.after).is_err());
    fs::write(project.join("sub/new.txt"), "hi").unwrap();
    revert(&project, "sub/new.txt", None, &made.after).unwrap();
    assert!(!project.join("sub/new.txt").exists());

    for bad in [
        "../x",
        "/x",
        "C:\\x",
        ".git/config",
        ".GIT./hooks/h",
        "NUL",
        "con.txt",
        "trail.",
        "a\u{202e}txt.exe",
        "a.txt:stream",
        "",
    ] {
        assert!(apply(&project, bad, "", "x").is_err(), "{bad}");
    }
    assert!(!root.join("x").exists());
    fs::remove_dir_all(root).unwrap();
}
