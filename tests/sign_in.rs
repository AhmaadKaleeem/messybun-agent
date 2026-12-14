use messy_bun::codex::sign_in_page;
use messy_bun::{claude, codex};
use tokio::io::BufReader;

const PAGE: &str = "https://auth.openai.com/oauth/authorize?state=x&scope=a+b";

#[test]
fn only_the_providers_own_pages_are_opened() {
    assert!(sign_in_page(PAGE));
    assert!(sign_in_page(
        "https://claude.com/cai/oauth/authorize?code=true"
    ));
    for bad in [
        "http://auth.openai.com/x",
        "https://auth.openai.com.example.net/x",
        "https://example.net/?https://claude.ai/",
        "https://claude.ai@example.net/x",
        "file:///C:/Windows/System32/calc.exe",
        "https://claude.ai/x y",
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
async fn claude_signs_in_after_the_wait_reply() {
    let replies = concat!(
        r#"{"type":"control_response","response":{"subtype":"success","request_id":"start","response":{"automaticUrl":"https://claude.com/cai/oauth/authorize?code=true"}}}"#,
        "\n",
        r#"{"type":"control_response","response":{"subtype":"success","request_id":"wait","response":{"account":{}}}}"#,
        "\n",
    );
    let mut sent = Vec::new();
    let mut opened = false;
    claude::sign_in_exchange(BufReader::new(replies.as_bytes()), &mut sent, |_| {
        opened = true
    })
    .await
    .unwrap();
    let sent = String::from_utf8(sent).unwrap();
    assert!(opened);
    assert!(sent.contains("claude_authenticate"));
    assert!(sent.contains("claude_oauth_wait_for_completion"));
}

#[tokio::test]
async fn claude_reports_a_refusal_and_an_early_end() {
    let refused = concat!(
        r#"{"type":"control_response","response":{"subtype":"error","request_id":"start","error":"Login blocked"}}"#,
        "\n",
    );
    let error = claude::sign_in_exchange(BufReader::new(refused.as_bytes()), Vec::new(), |_| {})
        .await
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "Claude Code did not sign in. Login blocked"
    );
    assert!(
        claude::sign_in_exchange(BufReader::new(&b""[..]), Vec::new(), |_| {})
            .await
            .is_err()
    );
}
