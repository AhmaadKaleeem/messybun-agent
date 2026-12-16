//! Opt-in: reads the context of a real Claude Code session.
//! `MESSY_SESSION=<id> MESSY_FOLDER=<folder> cargo test --locked --test live_context -- --ignored`
use messy_bun::{claude, discovery};

#[tokio::test]
#[ignore = "needs a signed-in Claude Code and a session id"]
async fn a_real_session_reports_how_full_its_context_is() {
    let session = std::env::var("MESSY_SESSION").expect("MESSY_SESSION");
    let folder = std::env::var("MESSY_FOLDER").expect("MESSY_FOLDER");
    let executable = discovery::find(discovery::Tool::Claude).unwrap();
    let usage = claude::context_usage(&executable, None, std::path::Path::new(&folder), &session)
        .await
        .unwrap();
    assert!(usage["used"].as_u64().unwrap() > 0, "{usage}");
    assert!(usage["max"].as_u64().unwrap() >= usage["used"].as_u64().unwrap());
    println!("{usage}");
}
