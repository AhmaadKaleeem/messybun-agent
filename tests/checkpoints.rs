//! Real Git, real folders.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use messy_bun::checkpoints::{Checkpoints, UNSAVED_SECRETS};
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

#[tokio::test]
async fn restores_a_file_that_became_a_folder_and_a_folder_that_became_a_file() {
    let (folder, data) = places("swap");
    fs::write(folder.join("thing"), "file").unwrap();
    fs::create_dir_all(folder.join("other")).unwrap();
    fs::write(folder.join("other/inner.txt"), "inner").unwrap();
    let history = open(&folder, &data).await;
    let saved = history.save("One").await.unwrap();

    fs::remove_file(folder.join("thing")).unwrap();
    fs::create_dir_all(folder.join("thing/deep")).unwrap();
    fs::write(folder.join("thing/deep/a.txt"), "a").unwrap();
    fs::remove_dir_all(folder.join("other")).unwrap();
    fs::write(folder.join("other"), "now a file").unwrap();

    let restored = history.restore(&saved.id, None).await.unwrap();
    assert_eq!(restored.skipped, []);
    assert_eq!(read(&folder, "thing").unwrap(), b"file");
    assert_eq!(read(&folder, "other/inner.txt").unwrap(), b"inner");
}

#[tokio::test]
async fn restores_a_file_renamed_only_by_letter_case() {
    let (folder, data) = places("case");
    fs::write(folder.join("Name.txt"), "one").unwrap();
    let history = open(&folder, &data).await;
    let saved = history.save("One").await.unwrap();
    fs::remove_file(folder.join("Name.txt")).unwrap();
    fs::write(folder.join("name.txt"), "two").unwrap();

    let restored = history.restore(&saved.id, None).await.unwrap();
    assert_eq!(restored.skipped, []);
    assert_eq!(read(&folder, "Name.txt").unwrap(), b"one");
    assert!(history.compare(&saved.id).await.unwrap().is_empty());
}

#[tokio::test]
async fn saves_taken_at_the_same_time_are_each_complete() {
    let (folder, data) = places("together");
    for n in 0..200 {
        fs::write(folder.join(format!("src/{n}.txt")), n.to_string()).unwrap();
    }
    let first = open(&folder, &data).await;
    let second = open(&folder, &data).await;
    let (a, b, c) = tokio::join!(first.save("A"), second.save("B"), first.save("C"));
    for saved in [a, b, c] {
        let saved = saved.unwrap();
        assert!(first.compare(&saved.id).await.unwrap().is_empty());
    }
}

#[tokio::test]
async fn covers_a_tracked_file_that_an_ignore_rule_also_matches() {
    let (folder, data) = places("tracked");
    own_git(&folder, &["init", "--quiet"]);
    fs::write(folder.join("local.cfg"), "v1").unwrap();
    own_git(&folder, &["add", "local.cfg"]);
    fs::write(folder.join(".gitignore"), "local.cfg\n").unwrap();
    let index = fs::read(folder.join(".git/index")).unwrap();
    let history = open(&folder, &data).await;
    let saved = history.save("One").await.unwrap();
    fs::write(folder.join("local.cfg"), "v2").unwrap();

    let restored = history.restore(&saved.id, None).await.unwrap();
    assert_eq!(restored.files, ["local.cfg"]);
    assert_eq!(read(&folder, "local.cfg").unwrap(), b"v1");
    assert_eq!(fs::read(folder.join(".git/index")).unwrap(), index);
}

/// A save that cannot read a file must fail, so nothing that needs it goes ahead.
#[cfg(windows)]
#[tokio::test]
async fn fails_the_save_when_a_file_is_locked_and_reports_it_on_restore() {
    use std::os::windows::fs::OpenOptionsExt;
    let (folder, data) = places("locked");
    fs::write(folder.join("a.txt"), "one").unwrap();
    fs::write(folder.join("b.txt"), "one").unwrap();
    let history = open(&folder, &data).await;
    let saved = history.save("One").await.unwrap();
    fs::write(folder.join("b.txt"), "two").unwrap();

    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(folder.join("a.txt"))
        .unwrap();
    assert!(history.save("Two").await.is_err());
    assert!(history.restore(&saved.id, None).await.is_err());
    drop(lock);
    assert_eq!(read(&folder, "b.txt").unwrap(), b"two");

    let mut read_only = fs::metadata(folder.join("b.txt")).unwrap().permissions();
    read_only.set_readonly(true);
    fs::set_permissions(folder.join("b.txt"), read_only).unwrap();
    let restored = history.restore(&saved.id, None).await.unwrap();
    assert_eq!(restored.skipped.len(), 1);
    assert_eq!(read(&folder, "b.txt").unwrap(), b"two");
    let left = fs::read_dir(&folder)
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".tmp")
        })
        .count();
    assert_eq!(left, 0);
}

#[tokio::test]
async fn still_saves_after_a_run_that_died_left_its_lock() {
    let (folder, data) = places("lock");
    fs::write(folder.join("a.txt"), "a").unwrap();
    let history = open(&folder, &data).await;
    let store = fs::read_dir(data.join("checkpoints"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    fs::write(store.join("git/index.lock"), "").unwrap();
    fs::write(
        store.join(format!("git/index-{}.lock", std::process::id())),
        "",
    )
    .unwrap();
    history.save("One").await.unwrap();
}

/// What a direct edit is refused is exactly what a checkpoint would not keep.
#[tokio::test]
async fn every_refused_secret_name_is_one_that_is_not_saved() {
    let (folder, data) = places("secret-names");
    let names: Vec<String> = UNSAVED_SECRETS
        .iter()
        .map(|pattern| pattern.replace('*', "x"))
        .collect();
    for name in &names {
        fs::write(folder.join(name), "secret").unwrap();
    }
    let saved = open(&folder, &data).await.save("secrets").await.unwrap();
    let skipped: Vec<&str> = saved.skipped.iter().map(|s| s.path.as_str()).collect();
    for name in &names {
        assert!(skipped.contains(&name.as_str()), "{name} was saved");
    }
}

#[tokio::test]
async fn forgetting_a_folder_deletes_its_history_and_leaves_the_folder_alone() {
    let (folder, data) = places("forget");
    fs::write(folder.join("src/a.txt"), "one").unwrap();
    let history = open(&folder, &data).await;
    history.save("First").await.unwrap();
    let store = data.join("checkpoints");
    assert_eq!(fs::read_dir(&store).unwrap().count(), 1);
    messy_bun::checkpoints::forget(&data, &folder).unwrap();
    assert_eq!(fs::read_dir(&store).unwrap().count(), 0);
    assert_eq!(read(&folder, "src/a.txt").unwrap(), b"one");
    messy_bun::checkpoints::forget(&data, &folder).unwrap();
}

/// The entry for one path in a review.
fn entry<'a>(review: &'a serde_json::Value, path: &str) -> &'a serde_json::Value {
    review["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|file| file["path"] == path)
        .unwrap_or_else(|| panic!("{path} is not in the review"))
}

#[tokio::test]
async fn a_review_shows_what_changed_with_the_text_on_both_sides() {
    let (folder, data) = places("review");
    fs::write(folder.join("a.txt"), "one\ntwo\n").unwrap();
    fs::write(folder.join("gone.txt"), "bye\n").unwrap();
    fs::write(folder.join("old.txt"), "same words\n").unwrap();
    fs::write(folder.join("quiet.txt"), "untouched\n").unwrap();
    let history = open(&folder, &data).await;
    let before = history.save("Before").await.unwrap();

    // What an agent does on its own.
    fs::write(folder.join("a.txt"), "one\nthree\n").unwrap();
    fs::remove_file(folder.join("gone.txt")).unwrap();
    fs::write(folder.join("new.txt"), "fresh\n").unwrap();
    fs::rename(folder.join("old.txt"), folder.join("moved.txt")).unwrap();

    let review = history.review(&before.id, None).await.unwrap();
    assert_eq!(review["files"].as_array().unwrap().len(), 4);
    assert_eq!(review["more"], 0);

    let changed = entry(&review, "a.txt");
    assert_eq!(changed["change"], "changed");
    assert_eq!(changed["before"], "one\ntwo\n");
    assert_eq!(changed["after"], "one\nthree\n");

    let removed = entry(&review, "gone.txt");
    assert_eq!(removed["change"], "removed");
    assert_eq!(removed["before"], "bye\n");
    assert!(removed["after"].is_null());

    let added = entry(&review, "new.txt");
    assert_eq!(added["change"], "added");
    assert!(added["before"].is_null());
    assert_eq!(added["after"], "fresh\n");

    let moved = entry(&review, "moved.txt");
    assert_eq!(moved["change"], "renamed");
    assert_eq!(moved["from"], "old.txt");
    assert_eq!(moved["after"], "same words\n");
}

#[tokio::test]
async fn a_review_up_to_a_later_checkpoint_leaves_out_what_came_after() {
    let (folder, data) = places("review-until");
    fs::write(folder.join("a.txt"), "one\n").unwrap();
    let history = open(&folder, &data).await;
    let before = history.save("Before").await.unwrap();
    fs::write(folder.join("a.txt"), "two\n").unwrap();
    let ended = history.save("After the first run").await.unwrap();
    // A later run changes the same file again and adds another.
    fs::write(folder.join("a.txt"), "three\n").unwrap();
    fs::write(folder.join("b.txt"), "later\n").unwrap();

    let review = history.review(&before.id, Some(&ended.id)).await.unwrap();
    assert_eq!(review["files"].as_array().unwrap().len(), 1);
    assert_eq!(entry(&review, "a.txt")["after"], "two\n");
    let now = history.review(&before.id, None).await.unwrap();
    assert_eq!(now["files"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn a_review_of_an_untouched_folder_is_empty() {
    let (folder, data) = places("review-empty");
    fs::write(folder.join("a.txt"), "one\n").unwrap();
    let history = open(&folder, &data).await;
    let before = history.save("Before").await.unwrap();
    let review = history.review(&before.id, None).await.unwrap();
    assert!(review["files"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn a_review_leaves_out_the_text_of_binary_and_large_files() {
    let (folder, data) = places("review-binary");
    fs::write(folder.join("image.bin"), [0u8, 159, 146, 150]).unwrap();
    let history = open(&folder, &data).await;
    let before = history.save("Before").await.unwrap();
    fs::write(folder.join("image.bin"), [1u8, 159, 146, 150]).unwrap();
    fs::write(folder.join("big.txt"), "x".repeat(300 * 1024)).unwrap();

    let review = history.review(&before.id, None).await.unwrap();
    for name in ["image.bin", "big.txt"] {
        let file = entry(&review, name);
        assert_eq!(file["text"], false, "{name}");
        assert!(
            file["before"].is_null() && file["after"].is_null(),
            "{name}"
        );
    }
    assert_eq!(entry(&review, "image.bin")["change"], "changed");
    assert_eq!(entry(&review, "big.txt")["change"], "added");
}

#[tokio::test]
async fn undoing_a_delete_and_a_rename_puts_the_files_back() {
    let (folder, data) = places("review-undo");
    fs::write(folder.join("gone.txt"), "bye\n").unwrap();
    fs::write(folder.join("old.txt"), "same words\n").unwrap();
    let history = open(&folder, &data).await;
    let before = history.save("Before").await.unwrap();
    fs::remove_file(folder.join("gone.txt")).unwrap();
    fs::rename(folder.join("old.txt"), folder.join("moved.txt")).unwrap();

    // The review names both sides of a rename, and a person undoes them together.
    let review = history.review(&before.id, None).await.unwrap();
    let moved = entry(&review, "moved.txt");
    let only = vec![
        "gone.txt".to_owned(),
        "moved.txt".to_owned(),
        moved["from"].as_str().unwrap().to_owned(),
    ];
    history.restore(&before.id, Some(&only)).await.unwrap();

    assert_eq!(read(&folder, "gone.txt").unwrap(), b"bye\n");
    assert_eq!(read(&folder, "old.txt").unwrap(), b"same words\n");
    assert!(read(&folder, "moved.txt").is_none());
    let after = history.review(&before.id, None).await.unwrap();
    assert!(after["files"].as_array().unwrap().is_empty());
}
