//! A real agent turn changes files in a trusted folder, then the changes are reviewed and undone.
//! `cargo test --locked --test live_review -- --ignored`
use std::fs;

use messy_bun::checkpoints::Checkpoints;
use messy_bun::codex::{Ask, TurnOptions};
use messy_bun::discovery::{self, Tool};
use messy_bun::{claude, codex};
use tokio::sync::mpsc;

const PROMPT: &str = "Do exactly three things in this folder with your tools, then say done. \
    First delete gone.txt. Second rename old.txt to moved.txt. Third create new.txt that holds the word fresh.";

#[tokio::test]
#[ignore = "uses the signed-in Claude account"]
async fn a_real_claude_change_is_reviewed_and_undone() {
    reviewed_and_undone("claude").await;
}

#[tokio::test]
#[ignore = "uses the signed-in Codex account"]
async fn a_real_codex_change_is_reviewed_and_undone() {
    reviewed_and_undone("codex").await;
}

async fn reviewed_and_undone(provider: &str) {
    let root =
        std::env::temp_dir().join(format!("messybun-review-{provider}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let project = root.join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join("gone.txt"), "bye\n").unwrap();
    fs::write(project.join("old.txt"), "same words\n").unwrap();
    fs::write(project.join("quiet.txt"), "untouched\n").unwrap();

    let git = discovery::find(Tool::Git).unwrap();
    let history = Checkpoints::open(&git, &root.join("data"), &project)
        .await
        .unwrap();
    let before = history
        .save("Before a provider changes files")
        .await
        .unwrap();

    let (approve, mut asked) = mpsc::unbounded_channel::<Ask>();
    let options = TurnOptions {
        trusted: true,
        approve: Some(approve),
        model: (provider == "claude").then(|| "haiku".into()),
        ..Default::default()
    };
    let person = async {
        // Only the three files in this test may be touched.
        while let Some(ask) = asked.recv().await {
            let ours = ["gone.txt", "old.txt", "moved.txt", "new.txt"]
                .iter()
                .any(|name| ask.action.contains(name));
            println!("asked {} -> {ours}", ask.action);
            let _ = ask.reply.send(ours);
        }
    };
    let run = async {
        let result = if provider == "claude" {
            let exe = discovery::find(Tool::Claude).unwrap();
            claude::inspect(&exe, &project, None, &options, PROMPT, |_| {}).await
        } else {
            let exe = discovery::find(Tool::Codex).unwrap();
            codex::inspect(&exe, &project, None, &options, PROMPT, |_| {}).await
        };
        drop(options);
        result
    };
    let (result, ()) = tokio::join!(run, person);
    result.unwrap();

    let review = history.review(&before.id, None).await.unwrap();
    println!("{review:#}");
    let find = |path: &str| {
        review["files"]
            .as_array()
            .unwrap()
            .iter()
            .find(|file| file["path"] == path)
            .cloned()
    };
    assert_eq!(find("gone.txt").unwrap()["change"], "removed");
    let moved = find("moved.txt").expect("the rename is in the review");
    assert_eq!(moved["from"], "old.txt");
    assert_eq!(find("new.txt").unwrap()["change"], "added");
    assert!(find("quiet.txt").is_none(), "an untouched file was listed");

    let all: Vec<String> = ["gone.txt", "moved.txt", "old.txt", "new.txt"]
        .map(str::to_owned)
        .to_vec();
    history.restore(&before.id, Some(&all)).await.unwrap();
    assert_eq!(
        fs::read_to_string(project.join("gone.txt")).unwrap(),
        "bye\n"
    );
    assert_eq!(
        fs::read_to_string(project.join("old.txt")).unwrap(),
        "same words\n"
    );
    assert!(!project.join("moved.txt").exists() && !project.join("new.txt").exists());
    let _ = fs::remove_dir_all(&root);
}
