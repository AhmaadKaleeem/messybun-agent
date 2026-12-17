use messy_bun::claude::{read_overview, read_stream};
use messy_bun::codex::Update;
use serde_json::json;
use tokio::io::BufReader;

async fn run(lines: &[serde_json::Value]) -> (std::io::Result<String>, String) {
    let stream: String = lines.iter().map(|line| format!("{line}\n")).collect();
    let mut text = String::new();
    let result = read_stream(BufReader::new(stream.as_bytes()), |update| match update {
        Update::Text(delta) => text.push_str(delta),
        // Steps are marked so the assertions below would catch one leaking in as text.
        Update::Step(line) => text.push_str(&format!("[{line}]")),
        Update::Plan(_) | Update::Usage { .. } => {}
        Update::CommandResult { .. } => panic!("restricted Claude emitted a command result"),
    })
    .await;
    (result, text)
}

#[tokio::test]
async fn streams_main_thread_text_and_returns_the_session() {
    let (result, text) = run(&[
        json!({"type":"system","subtype":"init"}),
        json!({"type":"stream_event","parent_tool_use_id":null,"event":{"delta":{"type":"text_delta","text":"hello"}}}),
        json!({"type":"stream_event","parent_tool_use_id":"tool-1","event":{"delta":{"text":"subagent"}}}),
        json!({"type":"result","is_error":false,"session_id":"session-1"}),
    ])
    .await;
    assert_eq!(result.unwrap(), "session-1");
    assert_eq!(text, "hello");
}

#[tokio::test]
async fn an_error_result_or_a_cut_stream_fails() {
    let (result, _) =
        run(&[json!({"type":"result","is_error":true,"result":"Not logged in"})]).await;
    assert_eq!(result.unwrap_err().to_string(), "Not logged in");
    let (result, _) = run(&[json!({"type":"system"})]).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn tool_use_becomes_a_plain_step_without_credentials() {
    let call = |name: &str, input: serde_json::Value| {
        json!({"type":"assistant","parent_tool_use_id":null,
            "message":{"content":[{"type":"tool_use","name":name,"input":input}]}})
    };
    let (_, text) = run(&[
        call("Read", json!({"file_path":"C:\\work\\shop\\order.js"})),
        call("Grep", json!({"pattern":"orderForm"})),
        call("Grep", json!({"pattern":"api_key=abc"})),
        json!({"type":"result","is_error":false,"session_id":"s"}),
    ])
    .await;
    assert_eq!(text, "[Reading order.js][Searching for orderForm]");
}

#[tokio::test]
async fn a_reasoning_summary_shows_as_a_note_with_secrets_removed() {
    let (_, text) = run(&[
        json!({"type":"assistant","parent_tool_use_id":null,
            "message":{"content":[{"type":"thinking","thinking":"Check the form first.\napi_key=abc"}]}}),
        json!({"type":"result","is_error":false,"session_id":"s"}),
    ])
    .await;
    assert!(text.contains("Check the form first."), "{text}");
    assert!(!text.contains("abc"), "{text}");
}

fn replies(lines: &[serde_json::Value]) -> String {
    lines.iter().map(|line| format!("{line}\n")).collect()
}

fn reply(id: &str, response: serde_json::Value) -> serde_json::Value {
    json!({"type":"control_response","response":{"subtype":"success","request_id":id,"response":response}})
}

// Shapes recorded from Claude Code 2.1.334, shortened.
#[tokio::test]
async fn overview_reads_plan_current_models_and_both_windows() {
    let stream = replies(&[
        json!({"type":"system","subtype":"init"}),
        reply(
            "list_models",
            json!({"models":[
                {"value":"default","displayName":"Default (recommended)","supportsEffort":true,"supportedEffortLevels":["low"]},
                {"value":"opus","displayName":"Opus 5.5","supportsEffort":true,"supportedEffortLevels":["low","max"]},
                {"value":"claude-haiku-4-5","displayName":"Haiku 4.5"},
                {"value":"claude-old","displayName":"Old","overflow":true}
            ]}),
        ),
        reply(
            "get_usage",
            json!({"subscription_type":"pro","rate_limits":{
                "five_hour":{"utilization":0,"resets_at":"2026-12-14T18:50:00+00:00"},
                "seven_day":{"utilization":96,"resets_at":"2026-12-16T11:00:00+00:00"},
                "seven_day_opus":null
            }}),
        ),
    ]);
    let seen = read_overview(BufReader::new(stream.as_bytes()))
        .await
        .unwrap();
    assert_eq!(
        seen,
        json!({
            "plan":"pro",
            "models":[
                {"id":"opus","name":"Opus 5.5","efforts":["low","max"]},
                {"id":"claude-haiku-4-5","name":"Haiku 4.5","efforts":[]}
            ],
            "limits":[
                {"label":"5 hour","used":0.0,"resets":"2026-12-14T18:50:00+00:00"},
                {"label":"Weekly","used":96.0,"resets":"2026-12-16T11:00:00+00:00"}
            ]
        })
    );
}

#[tokio::test]
async fn overview_invents_nothing_when_a_request_fails_or_the_stream_ends() {
    let stream = replies(&[
        json!({"type":"control_response","response":{"subtype":"error","request_id":"list_models","error":"Unsupported"}}),
        reply(
            "get_usage",
            json!({"rate_limits":{"five_hour":{"resets_at":"later"}}}),
        ),
    ]);
    let empty = json!({"plan":null,"models":[],"limits":[]});
    let seen = read_overview(BufReader::new(stream.as_bytes()))
        .await
        .unwrap();
    assert_eq!(seen, empty);
    let cut = read_overview(BufReader::new(&b""[..])).await.unwrap();
    assert_eq!(cut, empty);
}

#[tokio::test]
async fn refuses_an_oversized_provider_frame() {
    let mut frame = vec![b'x'; 8 * 1024 * 1024 + 1];
    frame.push(b'\n');
    let error = messy_bun::claude::read_stream(frame.as_slice(), |_| {})
        .await
        .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert!(error.to_string().contains("frame limit"));
}

#[tokio::test]
async fn the_task_list_becomes_a_plan_and_text_blocks_stay_apart() {
    let block = json!({"type":"stream_event","parent_tool_use_id":null,
        "event":{"type":"content_block_start","content_block":{"type":"text"}}});
    let text = |part: &str| {
        json!({"type":"stream_event","parent_tool_use_id":null,
        "event":{"type":"content_block_delta","delta":{"type":"text_delta","text":part}}})
    };
    let task = |result: serde_json::Value| {
        json!({"type":"user","parent_tool_use_id":null,
        "tool_use_result":result})
    };
    let lines = [
        block.clone(),
        text("one"),
        task(json!({"task":{"id":"1","subject":"Read"}})),
        task(json!({"taskId":"1","statusChange":{"to":"completed"}})),
        block,
        text("two"),
        json!({"type":"result","is_error":false,"session_id":"s"}),
    ];
    let input: String = lines.iter().map(|line| format!("{line}\n")).collect();
    let (mut answer, mut plan) = (String::new(), serde_json::Value::Null);
    read_stream(input.as_bytes(), |update| match update {
        Update::Text(part) => answer.push_str(part),
        Update::Plan(now) => plan = now.clone(),
        _ => {}
    })
    .await
    .unwrap();
    assert_eq!(answer, "one\n\ntwo");
    assert_eq!(plan, json!([{"step":"Read","status":"completed"}]));
}
