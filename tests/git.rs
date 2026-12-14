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
