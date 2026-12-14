//! Real Git, real folders.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use messy_bun::checkpoints::Checkpoints;
use messy_bun::discovery::{self, Tool};

/// An empty project folder and an empty app data folder.
fn places(name: &str) -> (PathBuf, PathBuf) {
    let root = std::env::temp_dir().join(format!("messybun-cp-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let folder = root.join("project");
    fs::create_dir_all(folder.join("src")).unwrap();
    (folder, root.join("data"))
}

fn git() -> PathBuf {
    discovery::find(Tool::Git).unwrap()
}

async fn open(folder: &Path, data: &Path) -> Checkpoints {
    Checkpoints::open(&git(), data, folder).await.unwrap()
}

fn read(folder: &Path, file: &str) -> Option<Vec<u8>> {
    fs::read(folder.join(file)).ok()
}

/// Runs the person's own Git in their project.
fn own_git(folder: &Path, args: &[&str]) -> String {
    let output = Command::new(git())
        .args(["-c", "user.name=t", "-c", "user.email=t@localhost"])
        .args(["-c", "core.autocrlf=false"])
        .args(args)
        .current_dir(folder)
        .output()
        .unwrap();
    assert!(output.status.success(), "{args:?}");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[tokio::test]
async fn restores_a_folder_without_git_byte_for_byte_and_can_undo_the_restore() {
    let (folder, data) = places("plain");
    fs::write(folder.join("src/a.txt"), "one\r\ntwo\n").unwrap();
    fs::write(folder.join("keep me.txt"), [0u8, 159, 146, 150]).unwrap();
    fs::write(folder.join(".gitattributes"), "* text eol=lf\n").unwrap();
    let history = open(&folder, &data).await;
    let saved = history.save("First").await.unwrap();

    fs::write(folder.join("src/a.txt"), "changed").unwrap();
    fs::remove_file(folder.join("keep me.txt")).unwrap();
    fs::write(folder.join("new.txt"), "new").unwrap();
    let changes = history.compare(&saved.id).await.unwrap();
    let mut changes: Vec<String> = changes
        .iter()
        .map(|c| {
            format!(
                "{} {}",
                c["change"].as_str().unwrap(),
                c["path"].as_str().unwrap()
            )
        })
        .collect();
    changes.sort();
    assert_eq!(
        changes,
        ["added new.txt", "changed src/a.txt", "removed keep me.txt"]
    );

    let restored = history.restore(&saved.id, None).await.unwrap();
    assert_eq!(restored.skipped, []);
    assert_eq!(restored.files.len(), 3);
    assert_eq!(read(&folder, "src/a.txt").unwrap(), b"one\r\ntwo\n");
    assert_eq!(read(&folder, "keep me.txt").unwrap(), [0u8, 159, 146, 150]);
    assert_eq!(read(&folder, "new.txt"), None);
    assert!(!folder.join(".git").exists());

    history.restore(&restored.safety, None).await.unwrap();
    assert_eq!(read(&folder, "src/a.txt").unwrap(), b"changed");
    assert_eq!(read(&folder, "new.txt").unwrap(), b"new");
    let labels: Vec<_> = history.list().await.unwrap();
    assert_eq!(labels.len(), 3);
    assert_eq!(labels[2]["label"], "First");
}

#[tokio::test]
async fn leaves_the_persons_repository_and_staging_area_untouched() {
    let (folder, data) = places("repo");
    own_git(&folder, &["init", "--quiet"]);
    fs::write(folder.join("committed.txt"), "v1\n").unwrap();
    own_git(&folder, &["add", "-A"]);
    own_git(&folder, &["commit", "--quiet", "-m", "first"]);
    fs::write(folder.join("staged.txt"), "staged\n").unwrap();
    own_git(&folder, &["add", "staged.txt"]);
    fs::write(
        folder.join("staged.txt"),
        "working copy differs from index\n",
    )
    .unwrap();
    fs::write(folder.join("committed.txt"), "unstaged\n").unwrap();
    fs::write(folder.join("untracked.txt"), "untracked\n").unwrap();
    let status = own_git(&folder, &["status", "--porcelain"]);
    let index = fs::read(folder.join(".git/index")).unwrap();
    let head = own_git(&folder, &["rev-parse", "HEAD"]);

    let history = open(&folder, &data).await;
    let saved = history.save("Before").await.unwrap();
    for file in ["committed.txt", "staged.txt", "untracked.txt"] {
        fs::write(folder.join(file), "broken").unwrap();
    }
    history.restore(&saved.id, None).await.unwrap();

    assert_eq!(fs::read(folder.join(".git/index")).unwrap(), index);
    assert_eq!(own_git(&folder, &["rev-parse", "HEAD"]), head);
    assert_eq!(own_git(&folder, &["status", "--porcelain"]), status);
    assert_eq!(own_git(&folder, &["for-each-ref", "refs/checkpoints"]), "");
    assert_eq!(read(&folder, "committed.txt").unwrap(), b"unstaged\n");
    assert_eq!(
        read(&folder, "staged.txt").unwrap(),
        b"working copy differs from index\n"
    );
    assert_eq!(own_git(&folder, &["show", ":staged.txt"]), "staged\n");
    assert_eq!(read(&folder, "untracked.txt").unwrap(), b"untracked\n");
}

#[tokio::test]
async fn leaves_out_secrets_large_and_ignored_files_and_never_deletes_them() {
    let (folder, data) = places("skip");
    fs::write(folder.join(".gitignore"), "build/\n").unwrap();
    fs::create_dir_all(folder.join("build")).unwrap();
    fs::write(folder.join("build/out.bin"), "out").unwrap();
    fs::write(folder.join(".env"), "TOKEN=1").unwrap();
    fs::write(folder.join(".env.example"), "TOKEN=").unwrap();
    fs::write(folder.join("big.dat"), vec![1u8; 11 * 1024 * 1024]).unwrap();
    fs::write(folder.join("a.txt"), "a").unwrap();
    let history = open(&folder, &data).await;
    let saved = history.save("One").await.unwrap();
    let mut skipped: Vec<&str> = saved.skipped.iter().map(|s| s.path.as_str()).collect();
    skipped.sort();
    assert_eq!(skipped, [".env", "big.dat"]);

    fs::write(folder.join(".env"), "TOKEN=2").unwrap();
    fs::write(folder.join("a.txt"), "b").unwrap();
    let restored = history.restore(&saved.id, None).await.unwrap();
    assert_eq!(restored.files, ["a.txt"]);
    assert_eq!(read(&folder, ".env").unwrap(), b"TOKEN=2");
    assert_eq!(read(&folder, "build/out.bin").unwrap(), b"out");
    assert!(read(&folder, "big.dat").is_some());
}

#[tokio::test]
async fn restores_only_the_chosen_files_and_keeps_a_file_history_never_saved() {
    let (folder, data) = places("some");
    fs::write(folder.join("a.txt"), "a1").unwrap();
    fs::write(folder.join("b.txt"), "b1").unwrap();
    let history = open(&folder, &data).await;
    let saved = history.save("").await.unwrap();
    fs::write(folder.join("a.txt"), "a2").unwrap();
    fs::write(folder.join("b.txt"), "b2").unwrap();
    let restored = history
        .restore(&saved.id, Some(&["b.txt".to_owned()]))
        .await
        .unwrap();
    assert_eq!(restored.files, ["b.txt"]);
    assert_eq!(read(&folder, "a.txt").unwrap(), b"a2");
    assert_eq!(read(&folder, "b.txt").unwrap(), b"b1");

    // Now ignored, so the current snapshot does not hold it.
    fs::write(folder.join(".gitignore"), "a.txt\n").unwrap();
    let restored = history.restore(&saved.id, None).await.unwrap();
    assert_eq!(read(&folder, "a.txt").unwrap(), b"a2");
    assert_eq!(restored.skipped[0].path, "a.txt");
    assert!(history.restore("--all", None).await.is_err());
    assert!(history.restore("000", None).await.is_err());
}

#[cfg(windows)]
#[tokio::test]
async fn does_not_follow_a_junction_out_of_the_folder() {
    let (folder, data) = places("junction");
    let outside = folder.parent().unwrap().join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("o.txt"), "mine").unwrap();
    let made = Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(folder.join("link"))
        .arg(&outside)
        .output()
        .unwrap();
    assert!(made.status.success());
    let history = open(&folder, &data).await;
    let saved = history.save("One").await.unwrap();
    assert!(saved.skipped.iter().all(|s| s.path.starts_with("link")));
    fs::write(outside.join("o.txt"), "newer").unwrap();
    let restored = history.restore(&saved.id, None).await.unwrap();
    assert_eq!(restored.files, Vec::<String>::new());
    assert_eq!(fs::read(outside.join("o.txt")).unwrap(), b"newer");
}
