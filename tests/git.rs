use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use messy_bun::discovery::{self, Tool};
use messy_bun::git::Repo;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("messy-bun-git-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn write(&self, file: &str, text: &str) {
        fs::write(self.0.join(file), text).unwrap();
    }
    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.0.join(file)).unwrap()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn git(folder: &Path, args: &[&str]) -> String {
    let done = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(args)
        .output()
        .unwrap();
    assert!(done.status.success(), "git {args:?}");
    String::from_utf8(done.stdout).unwrap()
}

async fn open(folder: &Folder) -> Repo {
    let exe = discovery::find(Tool::Git).unwrap();
    Repo::open(&exe, &folder.0).await.unwrap()
}

async fn started(folder: &Folder) -> Repo {
    let repo = open(folder).await;
    repo.init().await.unwrap();
    for setting in [
        ["user.name", "Test Person"],
        ["user.email", "test@example.test"],
        ["core.autocrlf", "false"],
    ] {
        git(&folder.0, &["config", setting[0], setting[1]]);
    }
    repo
}

fn files(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Runs Git where a refusal is expected. Returns whether it worked.
fn tried(folder: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(args)
        .output()
        .unwrap()
        .status
        .success()
}

fn head(folder: &Folder) -> String {
    git(&folder.0, &["rev-parse", "HEAD"]).trim().to_owned()
}

fn current(folder: &Folder) -> String {
    git(&folder.0, &["symbolic-ref", "--short", "HEAD"])
        .trim()
        .to_owned()
}

fn hidden(folder: &Folder) -> Vec<String> {
    git(
        &folder.0,
        &["for-each-ref", "--format=%(objectname)", "refs/messy-bun/"],
    )
    .lines()
    .map(str::to_owned)
    .collect()
}

/// A repository with one commit of `a.txt`.
async fn committed(folder: &Folder) -> Repo {
    let repo = started(folder).await;
    folder.write("a.txt", "one\n");
    repo.commit("First", &files(&["a.txt"])).await.unwrap();
    repo
}

/// Commits a file on the current branch with plain Git.
fn commit_file(folder: &Folder, file: &str, text: &str) -> String {
    folder.write(file, text);
    git(&folder.0, &["add", "--", file]);
    git(&folder.0, &["commit", "-q", "-m", file]);
    head(folder)
}

#[tokio::test]
async fn lists_branches_and_marks_the_current_one() {
    let folder = Folder::new("branches");
    let repo = started(&folder).await;
    let seen = repo.status().await.unwrap();
    assert_eq!(seen["state"], "empty");
    assert!(seen["head"].is_null());
    folder.write("a.txt", "one\n");
    repo.commit("First", &files(&["a.txt"])).await.unwrap();
    git(&folder.0, &["branch", "side"]);
    commit_file(&folder, "b.txt", "two\n");

    let seen = repo.status().await.unwrap();
    assert_eq!(seen["state"], "ready");
    assert_eq!(seen["head"], head(&folder).as_str());
    let listed = repo.branches().await.unwrap();
    assert_eq!(listed.len(), 2);
    let main = listed.iter().find(|b| b["current"] == true).unwrap();
    assert_eq!(main["name"], current(&folder).as_str());
    assert_eq!(main["commit"], head(&folder).as_str());
    assert_eq!(main["merged"], true);
    let side = listed.iter().find(|b| b["name"] == "side").unwrap();
    assert_eq!(side["current"], false);
    assert_eq!(side["merged"], true);
    assert!(side["time"].as_i64().unwrap() > 0);
}

#[tokio::test]
async fn creates_and_switches_to_a_branch() {
    let folder = Folder::new("switch");
    let repo = committed(&folder).await;
    let main = current(&folder);
    let first = head(&folder);
    let made = repo.create_branch("feature", None).await.unwrap();
    assert!(made.undo.is_some());
    let switched = repo.switch("feature").await.unwrap();
    assert_eq!(current(&folder), "feature");
    assert_eq!(switched.facts["carried"], false);
    commit_file(&folder, "b.txt", "two\n");

    // A change Git can carry comes along, and the note says so.
    folder.write("a.txt", "local\n");
    let back = repo.switch(&main).await.unwrap();
    assert_eq!(current(&folder), main);
    assert_eq!(back.facts["carried"], true);
    assert_eq!(folder.read("a.txt"), "local\n");
    assert!(!folder.0.join("b.txt").exists());
    repo.reverse(&back.undo.unwrap()).await.unwrap();
    assert_eq!(current(&folder), "feature");
    assert_eq!(folder.read("a.txt"), "local\n");

    let older = repo.create_branch("older", Some(&first)).await.unwrap();
    assert_eq!(git(&folder.0, &["rev-parse", "older"]).trim(), first);
    let gone = repo.reverse(&older.undo.unwrap()).await.unwrap();
    assert!(!tried(
        &folder.0,
        &["rev-parse", "--verify", "-q", "refs/heads/older"]
    ));
    repo.reverse(&gone.undo.unwrap()).await.unwrap();
    assert_eq!(git(&folder.0, &["rev-parse", "older"]).trim(), first);
}

#[tokio::test]
async fn refuses_a_switch_that_would_overwrite_local_work() {
    let folder = Folder::new("overwrite");
    let repo = committed(&folder).await;
    let main = current(&folder);
    git(&folder.0, &["switch", "-q", "-c", "feature"]);
    commit_file(&folder, "a.txt", "two\n");
    git(&folder.0, &["switch", "-q", &main]);
    folder.write("a.txt", "local\n");

    let error = repo.switch("feature").await.unwrap_err().to_string();
    assert!(error.contains("a.txt"), "{error}");
    assert_eq!(current(&folder), main);
    assert_eq!(folder.read("a.txt"), "local\n");
}

#[tokio::test]
async fn refuses_a_switch_over_an_untracked_file() {
    let folder = Folder::new("untracked");
    let repo = committed(&folder).await;
    let main = current(&folder);
    git(&folder.0, &["switch", "-q", "-c", "feature"]);
    commit_file(&folder, "b.txt", "tracked\n");
    git(&folder.0, &["switch", "-q", &main]);
    folder.write("b.txt", "mine\n");

    let error = repo.switch("feature").await.unwrap_err().to_string();
    assert!(error.contains("b.txt"), "{error}");
    assert_eq!(current(&folder), main);
    assert_eq!(folder.read("b.txt"), "mine\n");
}

#[tokio::test]
async fn refuses_branch_names_that_look_like_options_or_refs() {
    let folder = Folder::new("names");
    let repo = committed(&folder).await;
    let before = git(&folder.0, &["for-each-ref"]);
    let long = "a".repeat(201);
    for name in [
        "-bad",
        "--force",
        "refs/heads/x",
        "@",
        "@x",
        "HEAD",
        "a..b",
        "x.lock",
        "sp ace",
        "tab\tname",
        "",
        long.as_str(),
    ] {
        assert!(repo.create_branch(name, None).await.is_err(), "{name}");
        assert!(repo.switch(name).await.is_err(), "{name}");
        assert!(
            repo.create_tag(name, &head(&folder), None).await.is_err(),
            "{name}"
        );
    }
    assert!(
        repo.create_tag("refs/tags/v1", &head(&folder), None)
            .await
            .is_err()
    );
    assert!(repo.create_branch("ok", Some("HEAD~1")).await.is_err());
    assert_eq!(git(&folder.0, &["for-each-ref"]), before);
}

#[tokio::test]
async fn deletes_a_merged_branch_and_brings_it_back() {
    let folder = Folder::new("delete");
    let repo = committed(&folder).await;
    git(&folder.0, &["branch", "side"]);
    let commit = head(&folder);

    let deleted = repo.delete_branch("side").await.unwrap();
    assert!(!tried(
        &folder.0,
        &["rev-parse", "--verify", "-q", "refs/heads/side"]
    ));
    assert_eq!(hidden(&folder), vec![commit.clone()]);
    let record = deleted.undo.unwrap();
    let back = repo.reverse(&record).await.unwrap();
    assert_eq!(git(&folder.0, &["rev-parse", "side"]).trim(), commit);

    // Undo of the undo deletes it again.
    repo.reverse(&back.undo.unwrap()).await.unwrap();
    assert!(!tried(
        &folder.0,
        &["rev-parse", "--verify", "-q", "refs/heads/side"]
    ));
}

#[tokio::test]
async fn refuses_to_delete_an_unmerged_or_current_branch() {
    let folder = Folder::new("unmerged");
    let repo = committed(&folder).await;
    let main = current(&folder);
    git(&folder.0, &["switch", "-q", "-c", "side"]);
    let tip = commit_file(&folder, "b.txt", "two\n");
    git(&folder.0, &["switch", "-q", &main]);

    let error = repo.delete_branch("side").await.unwrap_err().to_string();
    assert!(error.contains("not fully merged"), "{error}");
    assert_eq!(git(&folder.0, &["rev-parse", "side"]).trim(), tip);
    assert!(repo.delete_branch(&main).await.is_err());
    assert!(tried(
        &folder.0,
        &["rev-parse", "--verify", "-q", &format!("refs/heads/{main}")]
    ));
    assert!(repo.delete_branch("missing").await.is_err());
    assert!(hidden(&folder).is_empty());
}

#[tokio::test]
async fn commits_only_the_ticked_files_and_leaves_other_work_as_it_was() {
    let folder = Folder::new("commit");
    assert_eq!(
        open(&folder).await.status().await.unwrap()["repository"],
        false
    );
    let repo = started(&folder).await;
    folder.write("a.txt", "one\n");
    folder.write("b.txt", "one\n");
    repo.commit("First", &files(&["a.txt", "b.txt"]))
        .await
        .unwrap();

    folder.write("a.txt", "two\n");
    folder.write("b.txt", "staged\n");
    git(&folder.0, &["add", "b.txt"]);
    folder.write("b.txt", "unstaged\n");
    folder.write("new file [1].txt", "hello\n");
    let seen = repo.status().await.unwrap();
    assert_eq!(seen["files"].as_array().unwrap().len(), 3);
    assert!(repo.diff(None, "a.txt").await.unwrap().contains("+two"));
    assert!(
        repo.diff(None, "new file [1].txt")
            .await
            .unwrap()
            .contains("+hello")
    );

    let id = repo
        .commit("Second", &files(&["a.txt", "new file [1].txt"]))
        .await
        .unwrap();
    assert_eq!(git(&folder.0, &["show", ":b.txt"]), "staged\n");
    assert_eq!(folder.read("b.txt"), "unstaged\n");
    let log = repo.log().await.unwrap();
    assert_eq!(log.len(), 2);
    assert_eq!(log[0]["message"], "Second");
    assert_eq!(log[0]["id"], id.as_str());
    let changed = repo.files(&id).await.unwrap();
    assert_eq!(changed.len(), 2);
    assert!(
        repo.diff(Some(&id), "a.txt")
            .await
            .unwrap()
            .contains("-one")
    );
}

#[tokio::test]
async fn a_refused_commit_says_why_and_leaves_the_staging_area_alone() {
    let folder = Folder::new("hook");
    let repo = started(&folder).await;
    folder.write("a.txt", "one\n");
    repo.commit("First", &files(&["a.txt"])).await.unwrap();
    assert_eq!(repo.status().await.unwrap()["hooks"], false);
    fs::write(
        folder.0.join(".git/hooks/pre-commit"),
        "#!/bin/sh\necho tests are failing\nexit 1\n",
    )
    .unwrap();
    assert_eq!(repo.status().await.unwrap()["hooks"], true);
    folder.write("a.txt", "two\n");
    folder.write("new.txt", "new\n");
    let before = git(&folder.0, &["status", "--porcelain"]);
    let error = repo
        .commit("Second", &files(&["a.txt", "new.txt"]))
        .await
        .unwrap_err()
        .to_string();
    assert!(error.contains("tests are failing"), "{error}");
    assert_eq!(git(&folder.0, &["status", "--porcelain"]), before);
    assert_eq!(repo.log().await.unwrap().len(), 1);
}

#[tokio::test]
async fn puts_one_file_back_without_touching_the_others_or_the_staging_area() {
    let folder = Folder::new("back");
    let repo = started(&folder).await;
    folder.write("a.txt", "one\n");
    let first = repo.commit("First", &files(&["a.txt"])).await.unwrap();
    folder.write("a.txt", "two\n");
    folder.write("b.txt", "keep\n");
    repo.commit("Second", &files(&["a.txt", "b.txt"]))
        .await
        .unwrap();
    folder.write("b.txt", "edited\n");
    let index = git(&folder.0, &["show", ":a.txt"]);
    repo.put_back(&first, "a.txt").await.unwrap();
    assert_eq!(folder.read("a.txt"), "one\n");
    assert_eq!(folder.read("b.txt"), "edited\n");
    assert_eq!(git(&folder.0, &["show", ":a.txt"]), index);
    assert!(repo.put_back("--help", "a.txt").await.is_err());
    assert!(repo.diff(Some("HEAD~1"), "a.txt").await.is_err());
}

#[tokio::test]
async fn a_folder_inside_a_larger_repository_is_refused() {
    let folder = Folder::new("inside");
    let repo = started(&folder).await;
    drop(repo);
    fs::create_dir(folder.0.join("part")).unwrap();
    let exe = discovery::find(Tool::Git).unwrap();
    let inner = Repo::open(&exe, &folder.0.join("part")).await.unwrap();
    let error = inner.status().await.unwrap_err().to_string();
    assert!(error.contains("larger Git project"), "{error}");
}

#[tokio::test]
async fn undoes_the_last_commit_and_keeps_the_work_then_redoes_it() {
    let folder = Folder::new("undo");
    let repo = committed(&folder).await;
    let first = head(&folder);
    assert!(repo.undo_commit().await.is_err());
    folder.write("a.txt", "two\n");
    folder.write("b.txt", "new\n");
    let second = repo
        .commit("Second", &files(&["a.txt", "b.txt"]))
        .await
        .unwrap();

    let undone = repo.undo_commit().await.unwrap();
    assert_eq!(head(&folder), first);
    assert_eq!(hidden(&folder), vec![second.clone()]);
    assert_eq!(git(&folder.0, &["show", ":a.txt"]), "two\n");
    assert_eq!(git(&folder.0, &["show", ":b.txt"]), "new\n");
    assert_eq!(folder.read("a.txt"), "two\n");

    let back = repo.reverse(&undone.undo.unwrap()).await.unwrap();
    assert_eq!(head(&folder), second);
    assert_eq!(git(&folder.0, &["status", "--porcelain"]), "");
    repo.reverse(&back.undo.unwrap()).await.unwrap();
    assert_eq!(head(&folder), first);
}

#[tokio::test]
async fn goes_back_and_returns_to_where_it_was() {
    let folder = Folder::new("goback");
    let repo = committed(&folder).await;
    let first = head(&folder);
    let later = commit_file(&folder, "a.txt", "two\n");
    folder.write("c.txt", "untouched local work\n");

    assert!(repo.go_back(&later).await.is_err());
    assert!(repo.go_back("HEAD~1").await.is_err());
    let back = repo.go_back(&first).await.unwrap();
    assert_eq!(head(&folder), first);
    assert_eq!(folder.read("a.txt"), "one\n");
    assert_eq!(folder.read("c.txt"), "untouched local work\n");
    assert_eq!(hidden(&folder), vec![later.clone()]);
    // A commit that is not on this branch is refused.
    assert!(repo.go_back(&later).await.is_err());

    repo.reverse(&back.undo.unwrap()).await.unwrap();
    assert_eq!(head(&folder), later);
    assert_eq!(folder.read("a.txt"), "two\n");
}

#[tokio::test]
async fn refuses_to_go_back_over_local_work_the_reset_touches() {
    let folder = Folder::new("gobackwork");
    let repo = committed(&folder).await;
    let first = head(&folder);
    let later = commit_file(&folder, "a.txt", "two\n");
    folder.write("a.txt", "local\n");

    assert!(repo.go_back(&first).await.is_err());
    assert_eq!(head(&folder), later);
    assert_eq!(folder.read("a.txt"), "local\n");
    assert!(hidden(&folder).is_empty());
}

#[tokio::test]
async fn reverts_a_commit_and_undoes_the_revert() {
    let folder = Folder::new("revert");
    let repo = committed(&folder).await;
    let change = commit_file(&folder, "b.txt", "two\n");
    commit_file(&folder, "c.txt", "three\n");
    let before = head(&folder);

    let reverted = repo.revert(&change).await.unwrap();
    assert_eq!(reverted.facts["state"], "ready");
    assert!(!folder.0.join("b.txt").exists());
    assert_eq!(git(&folder.0, &["rev-parse", "HEAD~1"]).trim(), before);
    let record = reverted.undo.unwrap();

    // While the revert commit is still the last one, undo moves the branch back.
    let back = repo.reverse(&record).await.unwrap();
    assert_eq!(head(&folder), before);
    assert_eq!(folder.read("b.txt"), "two\n");

    // After a later commit, undo reverts the revert commit instead.
    let again = repo.reverse(&back.undo.unwrap()).await.unwrap();
    let revert_commit = head(&folder);
    commit_file(&folder, "d.txt", "four\n");
    repo.reverse(&again.undo.unwrap()).await.unwrap();
    assert_eq!(folder.read("b.txt"), "two\n");
    assert_eq!(
        git(&folder.0, &["rev-parse", "HEAD~2"]).trim(),
        revert_commit
    );

    git(&folder.0, &["switch", "-q", "-c", "side", &change]);
    commit_file(&folder, "e.txt", "side\n");
    let main = git(&folder.0, &["rev-parse", "--abbrev-ref", "@{-1}"]);
    git(&folder.0, &["switch", "-q", main.trim()]);
    git(&folder.0, &["merge", "-q", "--no-ff", "--no-edit", "side"]);
    let error = repo.revert(&head(&folder)).await.unwrap_err().to_string();
    assert!(error.contains("merge commit"), "{error}");
}

#[tokio::test]
async fn a_revert_conflict_can_be_aborted_or_finished() {
    let folder = Folder::new("revertconflict");
    let repo = committed(&folder).await;
    let change = commit_file(&folder, "a.txt", "two\n");
    commit_file(&folder, "a.txt", "three\n");
    let before = head(&folder);

    let stopped = repo.revert(&change).await.unwrap();
    assert_eq!(stopped.facts["state"], "reverting");
    assert_eq!(repo.status().await.unwrap()["state"], "reverting");
    assert_eq!(repo.conflicts().await.unwrap()[0]["path"], "a.txt");
    repo.abort().await.unwrap();
    assert_eq!(repo.status().await.unwrap()["state"], "ready");
    assert_eq!(head(&folder), before);
    assert_eq!(folder.read("a.txt"), "three\n");

    repo.revert(&change).await.unwrap();
    assert!(repo.finish().await.is_err());
    repo.take("a.txt", "theirs").await.unwrap();
    let done = repo.finish().await.unwrap();
    assert_eq!(repo.status().await.unwrap()["state"], "ready");
    assert_eq!(git(&folder.0, &["rev-parse", "HEAD~1"]).trim(), before);
    assert_eq!(done.facts["commit"], head(&folder).as_str());
    repo.reverse(&done.undo.unwrap()).await.unwrap();
    assert_eq!(head(&folder), before);
}

#[tokio::test]
async fn saves_staged_unstaged_and_new_work_aside_and_applies_it_back() {
    let folder = Folder::new("stash");
    let repo = committed(&folder).await;
    assert!(repo.stash_save("nothing").await.is_err());
    folder.write("b.txt", "base\n");
    folder.write(".gitignore", "*.log\n");
    git(&folder.0, &["add", "b.txt", ".gitignore"]);
    git(&folder.0, &["commit", "-q", "-m", "b"]);
    folder.write("a.txt", "staged\n");
    git(&folder.0, &["add", "a.txt"]);
    folder.write("b.txt", "unstaged\n");
    folder.write("new.txt", "new\n");
    folder.write("skip.log", "ignored\n");
    let before = git(&folder.0, &["status", "--porcelain"]);

    let saved = repo.stash_save("my save").await.unwrap();
    let commit = saved.facts["commit"].as_str().unwrap().to_owned();
    assert_eq!(git(&folder.0, &["status", "--porcelain"]), "");
    assert_eq!(folder.read("skip.log"), "ignored\n");
    let listed = repo.stashes().await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0]["commit"], commit.as_str());
    assert_eq!(listed[0]["index"], 0);
    assert!(listed[0]["text"].as_str().unwrap().contains("my save"));

    let applied = repo.stash_apply(&commit).await.unwrap();
    assert!(applied.undo.is_some());
    assert_eq!(git(&folder.0, &["status", "--porcelain"]), before);
    assert_eq!(git(&folder.0, &["show", ":a.txt"]), "staged\n");
    assert_eq!(folder.read("b.txt"), "unstaged\n");
    assert_eq!(folder.read("new.txt"), "new\n");
    assert_eq!(repo.stashes().await.unwrap().len(), 1);

    // Undo of Save aside applies the save with its staging area, then drops it.
    git(&folder.0, &["reset", "-q", "--keep", "HEAD"]);
    git(&folder.0, &["checkout", "--", "b.txt"]);
    fs::remove_file(folder.0.join("new.txt")).unwrap();
    git(
        &folder.0,
        &["restore", "--staged", "--worktree", "--", "a.txt"],
    );
    assert_eq!(git(&folder.0, &["status", "--porcelain"]), "");
    repo.reverse(&saved.undo.unwrap()).await.unwrap();
    assert_eq!(git(&folder.0, &["status", "--porcelain"]), before);
    assert_eq!(git(&folder.0, &["show", ":a.txt"]), "staged\n");
    assert!(repo.stashes().await.unwrap().is_empty());
}

#[tokio::test]
async fn drops_a_save_and_brings_it_back() {
    let folder = Folder::new("drop");
    let repo = committed(&folder).await;
    folder.write("a.txt", "first save\n");
    let older = repo.stash_save("older").await.unwrap();
    let older = older.facts["commit"].as_str().unwrap().to_owned();
    folder.write("a.txt", "second save\n");
    let newer = repo.stash_save("newer").await.unwrap();
    let newer = newer.facts["commit"].as_str().unwrap().to_owned();

    assert!(repo.stash_drop("stash@{0}").await.is_err());
    let dropped = repo.stash_drop(&older).await.unwrap();
    let listed = repo.stashes().await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0]["commit"], newer.as_str());
    assert_eq!(hidden(&folder), vec![older.clone()]);

    let back = repo.reverse(&dropped.undo.unwrap()).await.unwrap();
    let listed = repo.stashes().await.unwrap();
    assert_eq!(listed.len(), 2);
    let found = listed
        .iter()
        .find(|save| save["commit"] == older.as_str())
        .unwrap();
    assert!(found["text"].as_str().unwrap().contains("older"));
    repo.reverse(&back.undo.unwrap()).await.unwrap();
    assert_eq!(repo.stashes().await.unwrap().len(), 1);
}

#[tokio::test]
async fn a_save_that_conflicts_stays_in_the_list() {
    let folder = Folder::new("stashconflict");
    let repo = committed(&folder).await;
    folder.write("a.txt", "saved\n");
    let saved = repo.stash_save("mine").await.unwrap();
    let commit = saved.facts["commit"].as_str().unwrap().to_owned();

    // Local work in the way: Git refuses and nothing changes.
    folder.write("a.txt", "local\n");
    assert!(repo.stash_apply(&commit).await.is_err());
    assert_eq!(folder.read("a.txt"), "local\n");
    git(&folder.0, &["checkout", "--", "a.txt"]);

    commit_file(&folder, "a.txt", "committed\n");
    let applied = repo.stash_apply(&commit).await.unwrap();
    assert_eq!(applied.facts["conflicts"][0]["path"], "a.txt");
    assert!(applied.undo.is_some());
    assert_eq!(repo.stashes().await.unwrap()[0]["commit"], commit.as_str());
    // No unmerged entry is left, so the person can keep working in the app.
    assert_eq!(applied.facts["state"], "ready");
    assert!(
        repo.status().await.unwrap()["files"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| f["change"] != "conflict")
    );
    assert!(repo.stash_save("again").await.is_ok());
}

/// `main` and `side` both change `a.txt` after the first commit. Returns the name of `main`.
async fn diverged(folder: &Folder, ours: Option<&str>, theirs: Option<&str>) -> (Repo, String) {
    let repo = committed(folder).await;
    let main = current(folder);
    git(&folder.0, &["switch", "-q", "-c", "side"]);
    match theirs {
        Some(text) => commit_file(folder, "a.txt", text),
        None => {
            git(&folder.0, &["rm", "-q", "a.txt"]);
            git(&folder.0, &["commit", "-q", "-m", "remove"]);
            head(folder)
        }
    };
    git(&folder.0, &["switch", "-q", &main]);
    match ours {
        Some(text) => commit_file(folder, "a.txt", text),
        None => {
            git(&folder.0, &["rm", "-q", "a.txt"]);
            git(&folder.0, &["commit", "-q", "-m", "remove"]);
            head(folder)
        }
    };
    (repo, main)
}

#[tokio::test]
async fn a_clean_merge_makes_a_commit_and_can_be_undone() {
    let folder = Folder::new("merge");
    let repo = committed(&folder).await;
    let main = current(&folder);
    git(&folder.0, &["switch", "-q", "-c", "side"]);
    commit_file(&folder, "b.txt", "side\n");
    git(&folder.0, &["switch", "-q", &main]);
    let before = commit_file(&folder, "c.txt", "main\n");

    let merged = repo.merge("side").await.unwrap();
    assert_eq!(merged.facts["state"], "ready");
    assert_eq!(repo.status().await.unwrap()["state"], "ready");
    assert_eq!(
        git(&folder.0, &["rev-list", "--parents", "-n", "1", "HEAD"])
            .split_whitespace()
            .count(),
        3
    );
    assert_eq!(folder.read("b.txt"), "side\n");
    let message = git(&folder.0, &["log", "-1", "--format=%s"]);
    assert_eq!(message.trim(), "Merge branch 'side'");

    repo.reverse(&merged.undo.unwrap()).await.unwrap();
    assert_eq!(head(&folder), before);
    assert!(!folder.0.join("b.txt").exists());

    // Fast forward when Git can.
    git(&folder.0, &["switch", "-q", "-c", "ahead"]);
    let tip = commit_file(&folder, "d.txt", "ahead\n");
    git(&folder.0, &["switch", "-q", &main]);
    repo.merge("ahead").await.unwrap();
    assert_eq!(head(&folder), tip);
    assert!(repo.merge("missing").await.is_err());
}

#[tokio::test]
async fn a_conflict_lists_files_and_takes_ours_or_theirs() {
    let folder = Folder::new("conflict");
    let (repo, _) = diverged(&folder, Some("ours\n"), Some("theirs\n")).await;
    assert!(repo.conflicts().await.is_err());
    let before = head(&folder);

    let stopped = repo.merge("side").await.unwrap();
    assert_eq!(stopped.facts["state"], "merging");
    assert!(stopped.undo.is_none());
    assert_eq!(repo.status().await.unwrap()["state"], "merging");
    let conflicts = repo.conflicts().await.unwrap();
    assert_eq!(conflicts.len(), 1);
    assert_eq!(conflicts[0]["path"], "a.txt");
    assert_eq!(conflicts[0]["kind"], "both changed");
    assert!(repo.take("other.txt", "ours").await.is_err());
    assert!(repo.take("a.txt", "--theirs").await.is_err());

    let took = repo.take("a.txt", "theirs").await.unwrap();
    assert_eq!(folder.read("a.txt"), "theirs\n");
    assert!(repo.conflicts().await.unwrap().is_empty());
    // Undo puts the conflict back.
    repo.reverse(&took.undo.unwrap()).await.unwrap();
    assert_eq!(repo.conflicts().await.unwrap().len(), 1);
    repo.take("a.txt", "ours").await.unwrap();
    assert_eq!(folder.read("a.txt"), "ours\n");

    let done = repo.finish().await.unwrap();
    assert_eq!(repo.status().await.unwrap()["state"], "ready");
    assert_eq!(
        git(&folder.0, &["rev-list", "--parents", "-n", "1", "HEAD"])
            .split_whitespace()
            .count(),
        3
    );
    repo.reverse(&done.undo.unwrap()).await.unwrap();
    assert_eq!(head(&folder), before);
}

#[tokio::test]
async fn a_side_that_deleted_the_file_is_taken_by_removing_it() {
    let folder = Folder::new("deleted");
    let (repo, _) = diverged(&folder, Some("ours\n"), None).await;
    repo.merge("side").await.unwrap();
    let conflicts = repo.conflicts().await.unwrap();
    assert_eq!(conflicts[0]["kind"], "deleted by them");

    let took = repo.take("a.txt", "theirs").await.unwrap();
    assert!(!folder.0.join("a.txt").exists());
    assert!(repo.conflicts().await.unwrap().is_empty());
    repo.reverse(&took.undo.unwrap()).await.unwrap();
    assert_eq!(repo.conflicts().await.unwrap().len(), 1);
    repo.take("a.txt", "ours").await.unwrap();
    assert_eq!(folder.read("a.txt"), "ours\n");
    repo.finish().await.unwrap();
    assert_eq!(repo.status().await.unwrap()["state"], "ready");
}

#[tokio::test]
async fn aborting_a_merge_puts_the_folder_back() {
    let folder = Folder::new("abort");
    let (repo, _) = diverged(&folder, Some("ours\n"), Some("theirs\n")).await;
    let before = head(&folder);
    folder.write("notes.txt", "local untracked\n");

    // Local work in the way: Git refuses and nothing changes.
    folder.write("a.txt", "local\n");
    assert!(repo.merge("side").await.is_err());
    assert_eq!(repo.status().await.unwrap()["state"], "ready");
    assert_eq!(folder.read("a.txt"), "local\n");
    assert!(hidden(&folder).is_empty());
    git(&folder.0, &["checkout", "--", "a.txt"]);

    repo.merge("side").await.unwrap();
    repo.take("a.txt", "theirs").await.unwrap();
    let aborted = repo.abort().await.unwrap();
    assert!(aborted.undo.is_some());
    assert_eq!(repo.status().await.unwrap()["state"], "ready");
    assert_eq!(head(&folder), before);
    assert_eq!(folder.read("a.txt"), "ours\n");
    assert_eq!(folder.read("notes.txt"), "local untracked\n");
    assert!(repo.abort().await.is_err());
}

#[tokio::test]
async fn finish_is_refused_while_a_conflict_is_left() {
    let folder = Folder::new("finish");
    let (repo, _) = diverged(&folder, Some("ours\n"), Some("theirs\n")).await;
    folder.write("b.txt", "one\n");
    git(&folder.0, &["add", "b.txt"]);
    git(&folder.0, &["commit", "-q", "-m", "b"]);
    git(&folder.0, &["switch", "-q", "side"]);
    commit_file(&folder, "b.txt", "two\n");
    git(&folder.0, &["switch", "-q", "-"]);
    let before = head(&folder);

    repo.merge("side").await.unwrap();
    assert_eq!(repo.conflicts().await.unwrap().len(), 2);
    repo.take("a.txt", "ours").await.unwrap();
    let error = repo.finish().await.unwrap_err().to_string();
    assert!(error.contains("Decide each file"), "{error}");
    assert_eq!(repo.status().await.unwrap()["state"], "merging");
    assert_eq!(head(&folder), before);
}

#[tokio::test]
async fn a_refused_merge_hook_leaves_a_merge_to_finish_or_abort() {
    let folder = Folder::new("mergehook");
    let repo = committed(&folder).await;
    let main = current(&folder);
    git(&folder.0, &["switch", "-q", "-c", "side"]);
    commit_file(&folder, "b.txt", "side\n");
    git(&folder.0, &["switch", "-q", &main]);
    let before = commit_file(&folder, "c.txt", "main\n");
    assert_eq!(repo.status().await.unwrap()["mergeHooks"], false);
    fs::write(
        folder.0.join(".git/hooks/pre-merge-commit"),
        "#!/bin/sh\necho merge checks failed\nexit 1\n",
    )
    .unwrap();
    assert_eq!(repo.status().await.unwrap()["mergeHooks"], true);

    let stopped = repo.merge("side").await.unwrap();
    assert_eq!(stopped.facts["state"], "merging");
    assert!(
        stopped.facts["said"]
            .as_str()
            .unwrap()
            .contains("merge checks failed")
    );
    assert_eq!(repo.status().await.unwrap()["state"], "merging");
    assert!(repo.conflicts().await.unwrap().is_empty());

    // The person can stop it.
    repo.abort().await.unwrap();
    assert_eq!(head(&folder), before);
    assert!(!folder.0.join("b.txt").exists());

    // Or finish it. Only `git merge` runs the pre-merge-commit hook.
    repo.merge("side").await.unwrap();
    let done = repo.finish().await.unwrap();
    assert_eq!(repo.status().await.unwrap()["state"], "ready");
    assert_eq!(done.facts["commit"], head(&folder).as_str());
    assert_eq!(git(&folder.0, &["rev-parse", "HEAD~1"]).trim(), before);
    assert_eq!(folder.read("b.txt"), "side\n");
}

#[tokio::test]
async fn creates_and_deletes_tags_and_brings_one_back() {
    let folder = Folder::new("tags");
    let repo = committed(&folder).await;
    let first = head(&folder);
    let later = commit_file(&folder, "b.txt", "two\n");

    let light = repo.create_tag("v1", &first, None).await.unwrap();
    repo.create_tag("v2", &later, Some("Release two"))
        .await
        .unwrap();
    assert!(repo.create_tag("v1", &later, None).await.is_err());
    let listed = repo.tags().await.unwrap();
    assert_eq!(listed.len(), 2);
    let v1 = listed.iter().find(|tag| tag["name"] == "v1").unwrap();
    assert_eq!(v1["commit"], first.as_str());
    assert!(v1["text"].is_null());
    let v2 = listed.iter().find(|tag| tag["name"] == "v2").unwrap();
    assert_eq!(v2["commit"], later.as_str());
    assert_eq!(v2["text"], "Release two");

    let object = git(&folder.0, &["rev-parse", "refs/tags/v2"])
        .trim()
        .to_owned();
    let deleted = repo.delete_tag("v2").await.unwrap();
    assert_eq!(repo.tags().await.unwrap().len(), 1);
    assert_eq!(hidden(&folder), vec![object.clone()]);
    repo.reverse(&deleted.undo.unwrap()).await.unwrap();
    assert_eq!(
        git(&folder.0, &["rev-parse", "refs/tags/v2"]).trim(),
        object
    );
    let v2 = repo.tags().await.unwrap();
    assert_eq!(
        v2.iter().find(|tag| tag["name"] == "v2").unwrap()["text"],
        "Release two"
    );
    assert!(repo.delete_tag("missing").await.is_err());

    repo.reverse(&light.undo.unwrap()).await.unwrap();
    assert!(!tried(
        &folder.0,
        &["rev-parse", "--verify", "-q", "refs/tags/v1"]
    ));
}

/// A place for a worktree outside the opened folder. It does not exist yet.
fn outside(parent: &Folder, name: &str) -> String {
    parent.0.join(name).to_string_lossy().into_owned()
}

#[tokio::test]
async fn adds_lists_and_removes_a_worktree() {
    let folder = Folder::new("worktree");
    let place = Folder::new("worktree-place");
    let repo = committed(&folder).await;
    git(&folder.0, &["branch", "side"]);
    let commit = head(&folder);
    assert!(repo.worktree_place().ends_with("-worktrees"));

    let target = outside(&place, "side");
    let added = repo.add_worktree(&target, "side", None).await.unwrap();
    assert!(added.facts["folder"].as_str().unwrap().ends_with("side"));
    assert_eq!(
        fs::read_to_string(place.0.join("side/a.txt")).unwrap(),
        "one\n"
    );
    let listed = repo.worktrees().await.unwrap();
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0]["main"], true);
    assert_eq!(listed[1]["branch"], "side");
    assert_eq!(listed[1]["commit"], commit.as_str());
    let side = repo.branches().await.unwrap();
    let side = side.iter().find(|b| b["name"] == "side").unwrap();
    assert!(side["worktree"].as_str().is_some());
    // The branch is held, so a second worktree for it is refused.
    assert!(
        repo.add_worktree(&outside(&place, "again"), "side", None)
            .await
            .is_err()
    );
    assert!(repo.switch("side").await.is_err());

    let removed = repo.remove_worktree(&target).await.unwrap();
    assert!(!place.0.join("side").exists());
    assert_eq!(repo.worktrees().await.unwrap().len(), 1);
    assert_eq!(hidden(&folder), vec![commit.clone()]);
    let back = repo.reverse(&removed.undo.unwrap()).await.unwrap();
    assert_eq!(repo.worktrees().await.unwrap()[1]["branch"], "side");
    repo.reverse(&back.undo.unwrap()).await.unwrap();
    assert_eq!(repo.worktrees().await.unwrap().len(), 1);

    // A new branch for the worktree, and the inverse of Add.
    let made = repo
        .add_worktree(&outside(&place, "fresh"), "side", Some("fresh"))
        .await
        .unwrap();
    assert_eq!(repo.worktrees().await.unwrap()[1]["branch"], "fresh");
    repo.reverse(&made.undo.unwrap()).await.unwrap();
    assert_eq!(repo.worktrees().await.unwrap().len(), 1);
    assert!(
        repo.remove_worktree(&folder.0.to_string_lossy())
            .await
            .is_err()
    );
    assert!(
        repo.remove_worktree(&outside(&place, "unknown"))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn refuses_to_remove_a_worktree_with_changes() {
    let folder = Folder::new("worktree-changes");
    let place = Folder::new("worktree-changes-place");
    let repo = committed(&folder).await;
    git(&folder.0, &["branch", "side"]);
    let target = outside(&place, "side");
    repo.add_worktree(&target, "side", None).await.unwrap();
    fs::write(place.0.join("side/a.txt"), "changed\n").unwrap();

    let error = repo.remove_worktree(&target).await.unwrap_err().to_string();
    assert!(error.contains("modified or untracked"), "{error}");
    assert_eq!(
        fs::read_to_string(place.0.join("side/a.txt")).unwrap(),
        "changed\n"
    );
    assert_eq!(repo.worktrees().await.unwrap().len(), 2);
    assert!(hidden(&folder).is_empty());
    fs::write(place.0.join("side/a.txt"), "one\n").unwrap();
    repo.remove_worktree(&target).await.unwrap();
}

#[tokio::test]
async fn refuses_a_worktree_inside_the_opened_folder() {
    let folder = Folder::new("worktree-inside");
    let place = Folder::new("worktree-inside-place");
    let data = Folder::new("worktree-inside-data");
    let repo = committed(&folder).await.keep_out(&data.0);
    git(&folder.0, &["branch", "side"]);
    let inside = folder.0.join("trees").join("side");
    let full = place.0.join("full");
    fs::create_dir(&full).unwrap();
    fs::write(full.join("x.txt"), "x").unwrap();
    for target in [
        inside.to_string_lossy().into_owned(),
        "relative/side".to_owned(),
        outside(&place, "a/../b"),
        full.to_string_lossy().into_owned(),
        outside(&data, "side"),
        std::path::MAIN_SEPARATOR_STR.to_owned(),
    ] {
        assert!(
            repo.add_worktree(&target, "side", None).await.is_err(),
            "{target}"
        );
    }
    assert!(!inside.exists());
    assert_eq!(repo.worktrees().await.unwrap().len(), 1);
    assert!(
        repo.add_worktree(&outside(&place, "ok"), "-bad", None)
            .await
            .is_err()
    );
    assert!(
        repo.add_worktree(&outside(&place, "ok"), "side", Some("--force"))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn status_names_the_state_during_merge_and_revert() {
    let folder = Folder::new("states");
    assert_eq!(
        open(&folder).await.status().await.unwrap()["state"],
        "untracked"
    );
    let (repo, main) = diverged(&folder, Some("ours\n"), Some("theirs\n")).await;
    assert_eq!(repo.status().await.unwrap()["state"], "ready");
    assert_eq!(repo.status().await.unwrap()["branch"], main.as_str());

    repo.merge("side").await.unwrap();
    assert_eq!(repo.status().await.unwrap()["state"], "merging");
    assert!(repo.create_branch("x", None).await.is_err());
    assert!(repo.stash_save("x").await.is_err());
    repo.abort().await.unwrap();

    let change = git(&folder.0, &["rev-parse", "HEAD~0"]).trim().to_owned();
    commit_file(&folder, "a.txt", "later\n");
    repo.revert(&change).await.unwrap();
    assert_eq!(repo.status().await.unwrap()["state"], "reverting");
    repo.abort().await.unwrap();

    git(&folder.0, &["switch", "-q", "--detach", "HEAD~1"]);
    let seen = repo.status().await.unwrap();
    assert_eq!(seen["state"], "detached");
    assert!(seen["branch"].is_null());
    assert!(repo.delete_branch("side").await.is_err());
    repo.switch(&main).await.unwrap();
    assert_eq!(repo.status().await.unwrap()["state"], "ready");

    let dir = folder.0.join(".git");
    fs::write(dir.join("CHERRY_PICK_HEAD"), format!("{}\n", head(&folder))).unwrap();
    assert_eq!(repo.status().await.unwrap()["state"], "other");
    assert!(repo.undo_commit().await.is_err());
    fs::remove_file(dir.join("CHERRY_PICK_HEAD")).unwrap();
    assert_eq!(repo.status().await.unwrap()["state"], "ready");
}

fn all_refs(folder: &Folder) -> std::collections::BTreeMap<String, String> {
    git(
        &folder.0,
        &["for-each-ref", "--format=%(refname) %(objectname)"],
    )
    .lines()
    .filter_map(|line| line.split_once(' '))
    .map(|(name, id)| (name.to_owned(), id.to_owned()))
    .collect()
}

#[tokio::test]
async fn no_action_touches_refs_outside_heads_tags_stash_and_messy_bun() {
    let folder = Folder::new("refs");
    let repo = committed(&folder).await;
    let first = head(&folder);
    // Refs the app must leave alone.
    git(
        &folder.0,
        &["update-ref", "refs/remotes/origin/main", &first],
    );
    git(&folder.0, &["update-ref", "refs/notes/commits", &first]);
    git(&folder.0, &["update-ref", "refs/checkpoints/keep", &first]);
    let before = all_refs(&folder);

    let main = current(&folder);
    repo.create_branch("side", None).await.unwrap();
    repo.switch("side").await.unwrap();
    commit_file(&folder, "b.txt", "two\n");
    repo.switch(&main).await.unwrap();
    let merged = repo.merge("side").await.unwrap();
    repo.reverse(&merged.undo.unwrap()).await.unwrap();
    repo.create_tag("v1", &first, Some("one")).await.unwrap();
    repo.delete_tag("v1").await.unwrap();
    folder.write("a.txt", "aside\n");
    let saved = repo.stash_save("aside").await.unwrap();
    repo.stash_drop(saved.facts["commit"].as_str().unwrap())
        .await
        .unwrap();
    let later = commit_file(&folder, "c.txt", "three\n");
    repo.go_back(&first).await.unwrap();
    git(&folder.0, &["reset", "-q", "--keep", &later]);
    repo.undo_commit().await.unwrap();

    let after = all_refs(&folder);
    let kept = ["refs/heads/", "refs/tags/", "refs/stash", "refs/messy-bun/"];
    for (name, id) in &before {
        if !kept.iter().any(|prefix| name.starts_with(prefix)) {
            assert_eq!(after.get(name), Some(id), "{name}");
        }
    }
    for name in after.keys() {
        assert!(
            before.contains_key(name) || kept.iter().any(|prefix| name.starts_with(prefix)),
            "{name}"
        );
    }

    // At most a hundred hidden refs are kept. The oldest goes first.
    for n in 0..100 {
        git(
            &folder.0,
            &[
                "update-ref",
                &format!("refs/messy-bun/undo/{n:024}"),
                &first,
            ],
        );
    }
    repo.create_branch("gone", None).await.unwrap();
    repo.delete_branch("gone").await.unwrap();
    let names = git(
        &folder.0,
        &[
            "for-each-ref",
            "--format=%(refname)",
            "refs/messy-bun/undo/",
        ],
    );
    assert_eq!(names.lines().count(), 100);
    assert!(!names.contains(&format!("{:024}", 0)));
}

#[tokio::test]
async fn a_crlf_file_stays_clean_after_a_switch() {
    let folder = Folder::new("crlf");
    let repo = started(&folder).await;
    git(&folder.0, &["config", "core.autocrlf", "true"]);
    folder.write("a.txt", "one\r\ntwo\r\n");
    repo.commit("First", &files(&["a.txt"])).await.unwrap();
    let main = current(&folder);
    repo.create_branch("side", None).await.unwrap();
    repo.switch("side").await.unwrap();
    commit_file(&folder, "b.txt", "side\r\n");
    repo.switch(&main).await.unwrap();
    assert_eq!(git(&folder.0, &["status", "--porcelain"]), "");
    assert_eq!(
        repo.status().await.unwrap()["files"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(folder.read("a.txt"), "one\r\ntwo\r\n");
    assert_eq!(git(&folder.0, &["config", "core.autocrlf"]).trim(), "true");
}

#[tokio::test]
async fn a_branch_name_with_other_letter_case_is_not_the_current_branch() {
    let folder = Folder::new("case-delete");
    let repo = committed(&folder).await;
    let name = current(&folder);
    let shouted = name.to_uppercase();
    git(&folder.0, &["branch", "other"]);
    let error = repo.delete_branch(&shouted).await.unwrap_err().to_string();
    assert!(
        error.contains("no branch named") || error.contains("current branch"),
        "{error}"
    );
    assert_eq!(current(&folder), name);
    assert!(hidden(&folder).is_empty());
}

#[tokio::test]
async fn refuses_to_remove_a_worktree_that_holds_ignored_files() {
    let folder = Folder::new("worktree-ignored");
    let place = Folder::new("worktree-ignored-place");
    let repo = committed(&folder).await;
    commit_file(&folder, ".gitignore", "secret.env\n");
    git(&folder.0, &["branch", "side"]);
    let target = outside(&place, "side");
    repo.add_worktree(&target, "side", None).await.unwrap();
    fs::write(place.0.join("side/secret.env"), "key\n").unwrap();

    let error = repo.remove_worktree(&target).await.unwrap_err().to_string();
    assert!(error.contains("ignored files"), "{error}");
    assert!(place.0.join("side/secret.env").exists());
}

#[tokio::test]
async fn undoing_a_save_that_now_conflicts_keeps_the_save() {
    let folder = Folder::new("stash-undo-conflict");
    let repo = committed(&folder).await;
    folder.write("a.txt", "mine\n");
    let saved = repo.stash_save("work").await.unwrap();
    commit_file(&folder, "a.txt", "newer\n");

    let error = repo
        .reverse(&saved.undo.unwrap())
        .await
        .unwrap_err()
        .to_string();
    assert!(error.contains("stays in the list"), "{error}");
    assert_eq!(repo.stashes().await.unwrap().len(), 1);
}

#[tokio::test]
async fn undoing_a_revert_after_a_later_edit_can_stop_on_a_conflict() {
    let folder = Folder::new("revert-undo-conflict");
    let repo = committed(&folder).await;
    let change = commit_file(&folder, "a.txt", "two\n");
    let reverted = repo.revert(&change).await.unwrap();
    commit_file(&folder, "a.txt", "three\n");

    let back = repo.reverse(&reverted.undo.unwrap()).await.unwrap();
    assert_eq!(back.facts["state"], "reverting");
    assert!(back.undo.is_none());
    assert_eq!(repo.status().await.unwrap()["state"], "reverting");
}

#[tokio::test]
async fn finishing_a_revert_that_changes_nothing_says_why() {
    let folder = Folder::new("revert-empty");
    let repo = committed(&folder).await;
    let change = commit_file(&folder, "a.txt", "two\n");
    commit_file(&folder, "a.txt", "three\n");
    let reverted = repo.revert(&change).await.unwrap();
    assert_eq!(reverted.facts["state"], "reverting");
    repo.take("a.txt", "ours").await.unwrap();

    let error = repo.finish().await.unwrap_err().to_string();
    assert!(error.contains("nothing to commit"), "{error}");
    assert_eq!(repo.status().await.unwrap()["state"], "reverting");
    repo.abort().await.unwrap();
}

#[tokio::test]
async fn leaving_a_detached_head_keeps_its_commits() {
    let folder = Folder::new("detached-keep");
    let repo = committed(&folder).await;
    let first = head(&folder);
    let branch = current(&folder);
    git(&folder.0, &["switch", "-q", "--detach", &first]);
    let lone = commit_file(&folder, "b.txt", "two\n");

    repo.switch(&branch).await.unwrap();
    assert!(hidden(&folder).contains(&lone));
}

#[tokio::test]
async fn a_worktree_with_a_new_branch_can_be_added_again_after_undo() {
    let folder = Folder::new("worktree-redo");
    let place = Folder::new("worktree-redo-place");
    let repo = committed(&folder).await;
    git(&folder.0, &["branch", "side"]);
    let made = repo
        .add_worktree(&outside(&place, "fresh"), "side", Some("fresh"))
        .await
        .unwrap();
    let gone = repo.reverse(&made.undo.unwrap()).await.unwrap();
    repo.reverse(&gone.undo.unwrap()).await.unwrap();
    assert_eq!(repo.worktrees().await.unwrap()[1]["branch"], "fresh");
}
