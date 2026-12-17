use std::fs;

use messy_bun::edits::{apply, remove, rename, restore, revert, unrename};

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

#[test]
fn a_delete_keeps_the_text_so_undo_brings_the_file_back() {
    let root = std::env::temp_dir().join(format!("messy-bun-delete-{}", std::process::id()));
    let project = root.join("project");
    fs::create_dir_all(project.join(".git")).unwrap();
    fs::write(project.join("gone.txt"), "bye\r\n").unwrap();

    let done = remove(&project, "gone.txt").unwrap();
    assert_eq!(done.before.as_deref(), Some("bye\r\n"));
    assert!(!project.join("gone.txt").exists());
    restore(&project, "gone.txt", "bye\r\n").unwrap();
    assert_eq!(
        fs::read_to_string(project.join("gone.txt")).unwrap(),
        "bye\r\n"
    );

    // A file that is not there, a folder and a protected path are refused.
    fs::create_dir_all(project.join("sub")).unwrap();
    assert!(remove(&project, "missing.txt").is_err());
    assert!(remove(&project, "sub").is_err());
    fs::write(project.join(".git").join("config"), "x").unwrap();
    assert!(remove(&project, ".git/config").is_err());
    assert!(remove(&project, "../outside.txt").is_err());

    // Undo does not overwrite a file that appeared in the meantime.
    remove(&project, "gone.txt").unwrap();
    fs::write(project.join("gone.txt"), "mine").unwrap();
    assert!(restore(&project, "gone.txt", "bye\r\n").is_err());
    assert_eq!(
        fs::read_to_string(project.join("gone.txt")).unwrap(),
        "mine"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_rename_moves_the_file_and_undo_moves_it_back() {
    let root = std::env::temp_dir().join(format!("messy-bun-rename-{}", std::process::id()));
    let project = root.join("project");
    fs::create_dir_all(project.join(".git")).unwrap();
    fs::write(project.join("old.txt"), "same\n").unwrap();
    fs::write(project.join("taken.txt"), "other\n").unwrap();

    rename(&project, "old.txt", "deep/new.txt").unwrap();
    assert!(!project.join("old.txt").exists());
    assert_eq!(
        fs::read_to_string(project.join("deep/new.txt")).unwrap(),
        "same\n"
    );
    unrename(&project, "old.txt", "deep/new.txt").unwrap();
    assert_eq!(
        fs::read_to_string(project.join("old.txt")).unwrap(),
        "same\n"
    );

    // It never replaces a file, and never leaves the folder or enters .git.
    assert!(rename(&project, "old.txt", "taken.txt").is_err());
    assert!(rename(&project, "old.txt", "../out.txt").is_err());
    assert!(rename(&project, "old.txt", ".git/hooks/pre-commit").is_err());
    assert!(rename(&project, "missing.txt", "x.txt").is_err());
    assert_eq!(
        fs::read_to_string(project.join("taken.txt")).unwrap(),
        "other\n"
    );
    let _ = fs::remove_dir_all(&root);
}
