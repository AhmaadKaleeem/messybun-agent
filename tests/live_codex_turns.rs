//! `cargo test --locked --test live_codex_turns -- --ignored --nocapture --test-threads=1`
use messy_bun::codex::{self, TurnOptions, Update};
use messy_bun::discovery::{self, Tool};

async fn ask(options: &TurnOptions, prompt: &str) -> (String, String) {
    let exe = discovery::find(Tool::Codex).unwrap();
    let mut answer = String::new();
    let session = codex::inspect(
        &exe,
        &std::env::temp_dir(),
        None,
        options,
        prompt,
        |update| {
            if let Update::Text(text) = update {
                answer.push_str(text);
            }
        },
    )
    .await
    .unwrap_or_else(|error| panic!("{options:?}: {error}"));
    (answer, session)
}

#[tokio::test]
#[ignore = "needs a signed-in Codex account and uses quota"]
async fn a_follow_up_resumes_the_same_session() {
    let (_, session) = ask(
        &TurnOptions::default(),
        "Remember the word PEAR-173. Reply only ok. Do not use tools.",
    )
    .await;
    let options = TurnOptions {
        resume: Some(session.clone()),
        ..Default::default()
    };
    let (answer, again) = ask(&options, "Which word did I give you? Do not use tools.").await;
    assert_eq!(again, session);
    assert!(answer.contains("PEAR-173"), "{answer:?}");
}

#[tokio::test]
#[ignore = "needs a signed-in Codex account and uses quota"]
async fn every_effort_the_account_offers_is_accepted_and_answered() {
    let exe = discovery::find(Tool::Codex).unwrap();
    let models = codex::models(&exe, &std::env::temp_dir(), None)
        .await
        .unwrap();
    let model = models
        .iter()
        .find(|model| !model["efforts"].as_array().unwrap().is_empty())
        .expect("the account reports no model with effort levels");
    let id = model["id"].as_str().unwrap();
    for effort in model["efforts"].as_array().unwrap() {
        let effort = effort.as_str().unwrap();
        let options = TurnOptions {
            model: Some(id.into()),
            effort: Some(effort.into()),
            ..Default::default()
        };
        let (answer, _) = ask(&options, "Reply with the single word pong.").await;
        println!("{id} {effort}: {answer:?}");
        assert!(answer.to_lowercase().contains("pong"), "{id} at {effort}");
    }
}

#[tokio::test]
#[ignore = "asks the installed CLI about the signed-in account; no model turn"]
async fn the_account_reports_its_usage_windows() {
    let exe = discovery::find(Tool::Codex).unwrap();
    let seen = codex::usage(&exe, &std::env::temp_dir(), None)
        .await
        .unwrap();
    println!("{seen:#}");
    assert!(!seen["limits"].as_array().unwrap().is_empty());
}
