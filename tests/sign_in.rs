use messy_bun::codex::sign_in_page;
use messy_bun::{claude, codex};
use serde_json::json;
use tokio::io::BufReader;

const PAGE: &str = "https://auth.openai.com/oauth/authorize?state=x&scope=a+b";

#[test]
fn only_the_providers_own_pages_are_opened() {
    assert!(sign_in_page(PAGE));
    for bad in [
        "http://auth.openai.com/x",
        "https://auth.openai.com.example.net/x",
        "https://claude.ai/oauth/authorize",
        "https://example.net/?https://auth.openai.com/",
        "https://auth.openai.com@example.net/x",
        "file:///C:/Windows/System32/calc.exe",
        "https://auth.openai.com/x y",
    ] {
        assert!(!sign_in_page(bad), "{bad}");
    }
}

#[tokio::test]
async fn codex_opens_the_page_and_waits_for_the_matching_result() {
    let replies = format!(
        "{}\n{}\n{}\n{}\n",
        r#"{"id":1,"result":{}}"#,
        format_args!(
            r#"{{"id":2,"result":{{"type":"chatgpt","loginId":"mine","authUrl":"{PAGE}"}}}}"#
        ),
        r#"{"method":"account/login/completed","params":{"loginId":"other","success":true}}"#,
        r#"{"method":"account/login/completed","params":{"loginId":"mine","success":false,"error":"Not completed"}}"#,
    );
    let mut opened = String::new();
    let error = codex::sign_in_exchange(BufReader::new(replies.as_bytes()), Vec::new(), |url| {
        opened = url.to_owned()
    })
    .await
    .unwrap_err();
    assert_eq!(opened, PAGE);
    assert_eq!(error.to_string(), "Codex did not sign in. Not completed");
}

#[tokio::test]
async fn a_sign_in_without_an_attempt_id_does_not_open_the_browser() {
    let replies = format!(
        "{}\n{}\n{}\n",
        r#"{"id":1,"result":{}}"#,
        format_args!(r#"{{"id":2,"result":{{"type":"chatgpt","authUrl":"{PAGE}"}}}}"#),
        r#"{"method":"account/login/completed","params":{"success":true}}"#,
    );
    let mut opened = false;
    let result = codex::sign_in_exchange(BufReader::new(replies.as_bytes()), Vec::new(), |_| {
        opened = true;
    })
    .await;
    assert!(result.is_err());
    assert!(!opened);
}

#[test]
fn claude_status_says_when_use_is_billed_to_a_key() {
    let state = |status| claude::state_label(&status);
    let own = json!({"loggedIn":true,"authMethod":"claude.ai","apiProvider":"firstParty"});
    assert_eq!(state(own), "signed in");
    let key =
        json!({"loggedIn":true,"apiProvider":"firstParty","apiKeySource":"ANTHROPIC_API_KEY"});
    assert_eq!(state(key), "API key");
    let cloud = json!({"loggedIn":true,"apiProvider":"bedrock"});
    assert_eq!(state(cloud), "API key");
    assert_eq!(state(json!({"loggedIn":false})), "signed out");
}
