use messy_bun::codex::{
    AccountReadiness, TurnOptions, Update, list_models, read_account, run_read_only_turn,
};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, duplex, split};

#[tokio::test]
async fn codex_usage_reads_the_reported_windows_and_leaves_unknown_values_empty() {
    let replies = [
        json!({"id":1,"result":{}}),
        json!({"id":2,"result":{"account":{"type":"chatgpt"}}}),
        json!({"id":3,"result":{
            "rateLimits":{"primary":{"usedPercent":99}},
            "rateLimitsByLimitId":{"codex":{
                "primary":{"usedPercent":7,"windowDurationMins":300,"resetsAt":1800000000},
                "secondary":{"usedPercent":25,"windowDurationMins":10080,"resetsAt":null}
            }}
        }}),
    ]
    .map(|reply| format!("{reply}\n"))
    .concat();
    let mut requests = Vec::new();
    let usage = messy_bun::codex::read_usage(replies.as_bytes(), &mut requests)
        .await
        .unwrap();
    assert_eq!(
        usage["limits"],
        json!([
            {"label":"5 hour","used":7,"resets":1800000000000_i64},
            {"label":"Weekly","used":25,"resets":null}
        ])
    );
    let sent = String::from_utf8(requests).unwrap();
    assert!(sent.contains("account/rateLimits/read"));
    assert!(!sent.contains("turn/start"));

    let replies = "{\"id\":1,\"result\":{}}\n{\"id\":2,\"result\":{\"account\":null}}\n";
    let usage = messy_bun::codex::read_usage(replies.as_bytes(), tokio::io::sink())
        .await
        .unwrap();
    assert_eq!(usage["limits"], json!([]));
}

#[tokio::test]
async fn reads_the_native_account_without_refresh_and_ignores_unrelated_events() {
    let (client, server) = duplex(4096);
    let (client_read, client_write) = split(client);
    let (server_read, mut server_write) = split(server);
    let mut requests = BufReader::new(server_read).lines();
    let fixture = async {
        let initialize: Value =
            serde_json::from_str(&requests.next_line().await.unwrap().unwrap()).unwrap();
        assert_eq!(initialize["method"], "initialize");
        assert_eq!(initialize["params"]["clientInfo"]["name"], "messy_bun");
        server_write
            .write_all(format!("{}\n", json!({"id": initialize["id"], "result": {}})).as_bytes())
            .await
            .unwrap();

        let initialized: Value =
            serde_json::from_str(&requests.next_line().await.unwrap().unwrap()).unwrap();
        assert_eq!(initialized, json!({"method": "initialized"}));
        let account: Value =
            serde_json::from_str(&requests.next_line().await.unwrap().unwrap()).unwrap();
        assert_eq!(account["method"], "account/read");
        assert_eq!(account["params"], json!({"refreshToken": false}));
        for message in [
            json!({"method":"account/updated","params":{}}),
            json!({"id":account["id"],"result":{"account":{"type":"chatgpt","email":"fixture@example.test"}}}),
        ] {
            server_write
                .write_all(format!("{message}\n").as_bytes())
                .await
                .unwrap();
        }
    };
    let (readiness, ()) = tokio::join!(
        read_account(BufReader::new(client_read), client_write),
        fixture
    );
    assert_eq!(readiness.unwrap(), AccountReadiness::NativeSubscription);
}

#[tokio::test]
async fn a_read_only_turn_streams_only_its_own_output_and_disallows_approval() {
    let (client, server) = duplex(8192);
    let (client_read, client_write) = split(client);
    let (server_read, mut server_write) = split(server);
    let mut requests = BufReader::new(server_read).lines();
    let fixture = async {
        for method in [
            "initialize",
            "initialized",
            "account/read",
            "thread/start",
            "turn/start",
        ] {
            let request: Value =
                serde_json::from_str(&requests.next_line().await.unwrap().unwrap()).unwrap();
            assert_eq!(request["method"], method);
            let id = &request["id"];
            let mut messages = Vec::new();
            let result = match method {
                "initialized" => continue,
                "account/read" => json!({"account":{"type":"chatgpt"}}),
                "thread/start" => {
                    assert_eq!(request["params"]["sandbox"], "read-only");
                    assert_eq!(request["params"]["approvalPolicy"], "never");
                    json!({"thread":{"id":"thread-1"}})
                }
                "turn/start" => {
                    assert_eq!(request["params"]["model"], "model-a");
                    assert_eq!(request["params"]["effort"], "low");
                    assert_eq!(request["params"]["approvalPolicy"], "never");
                    assert_eq!(
                        request["params"]["sandboxPolicy"],
                        json!({"type": "readOnly", "networkAccess": false})
                    );
                    messages.push(json!({"method":"item/started","params":{
                        "threadId":"thread-1","turnId":"turn-1",
                        "item":{"type":"agentMessage","id":"preamble","phase":"commentary","text":""}
                    }}));
                    messages.push(json!({"method":"item/agentMessage/delta","params":{
                        "threadId":"thread-1","turnId":"turn-1","itemId":"preamble",
                        "delta":"Checking skills.::browser-complete{title=\"Could not open workspace\"}"
                    }}));
                    messages.push(json!({"method":"item/agentMessage/delta","params":{
                        "threadId":"thread-1","turnId":"turn-1","delta":"first"
                    }}));
                    json!({"turn":{"id":"turn-1"}})
                }
                _ => json!({}),
            };
            messages.push(json!({"id":id,"result":result}));
            if method == "turn/start" {
                messages.extend([
                    json!({"method":"item/agentMessage/delta","params":{
                        "threadId":"thread-1","turnId":"other-turn","delta":"ignore"
                    }}),
                    json!({"method":"item/agentMessage/delta","params":{
                        "threadId":"thread-1","turnId":"turn-1","delta":" second"
                    }}),
                    json!({"method":"turn/completed","params":{
                        "threadId":"thread-1","turn":{"id":"turn-1","status":"completed"}
                    }}),
                ]);
            }
            for message in messages {
                server_write
                    .write_all(format!("{message}\n").as_bytes())
                    .await
                    .unwrap();
            }
        }
    };
    let mut result_text = String::new();
    let options = TurnOptions {
        resume: None,
        model: Some("model-a".into()),
        effort: Some("low".into()),
        edits: false,
        ..Default::default()
    };
    let (result, ()) = tokio::join!(
        run_read_only_turn(
            BufReader::new(client_read),
            client_write,
            &options,
            "Inspect the project",
            |update| match update {
                Update::Text(delta) => result_text.push_str(delta),
                Update::Step(line) => result_text.push_str(&format!("[{line}]")),
                Update::Plan(_) | Update::Usage { .. } => {}
                Update::CommandResult { .. } => panic!("the fixture sends no command result"),
            }
        ),
        fixture
    );
    assert_eq!(result.unwrap(), "thread-1");
    assert_eq!(result_text, "first second");
}

#[tokio::test]
async fn lists_visible_models_with_their_efforts() {
    let replies = [
        json!({"id":1,"result":{}}),
        json!({"id":2,"result":{"account":{"type":"chatgpt"}}}),
        json!({"id":3,"result":{"data":[
            {"model":"model-a","displayName":"Model A","supportedReasoningEfforts":[{"reasoningEffort":"low"}]},
            {"model":"secret","hidden":true}
        ]}}),
    ]
    .map(|reply| format!("{reply}\n"))
    .concat();
    let models = list_models(BufReader::new(replies.as_bytes()), tokio::io::sink())
        .await
        .unwrap();
    assert_eq!(
        models,
        vec![json!({"id":"model-a","name":"Model A","efforts":["low"]})]
    );
}

#[tokio::test]
async fn a_follow_up_resumes_the_thread_read_only_and_reports_commands() {
    let replies = [
        json!({"id":1,"result":{}}),
        json!({"id":2,"result":{"account":{"type":"chatgpt"}}}),
        json!({"id":3,"result":{"thread":{"id":"thread-7"}}}),
        json!({"id":4,"result":{"turn":{"id":"turn-2"}}}),
        json!({"method":"item/started","params":{"threadId":"thread-7","turnId":"turn-2",
            "item":{"type":"commandExecution","command":"C:/Program Files/WindowsApps/runtime/pwsh.exe -Command Get-ChildItem"}}}),
        json!({"method":"item/started","params":{"threadId":"thread-7","turnId":"turn-2",
            "item":{"type":"commandExecution","command":"git log"}}}),
        json!({"method":"item/completed","params":{"threadId":"other-thread","turnId":"turn-2",
            "item":{"type":"commandExecution","status":"completed","exitCode":0}}}),
        json!({"method":"item/completed","params":{"threadId":"thread-7","turnId":"turn-2",
            "item":{"type":"commandExecution","status":"failed","exitCode":2}}}),
        json!({"id":"permission-request","method":"item/commandExecution/requestApproval",
            "params":{"threadId":"thread-7","turnId":"turn-2"}}),
        json!({"method":"turn/completed","params":{"threadId":"thread-7",
            "turn":{"id":"turn-2","status":"completed"}}}),
    ];
    let input: String = replies.iter().map(|reply| format!("{reply}\n")).collect();
    let mut sent = Vec::new();
    let mut seen = Vec::new();
    let mut exits = Vec::new();
    let options = TurnOptions {
        resume: Some("thread-7".into()),
        ..Default::default()
    };
    let thread = run_read_only_turn(
        input.as_bytes(),
        &mut sent,
        &options,
        "And now?",
        |update| match update {
            Update::Step(line) => seen.push(line.to_owned()),
            Update::CommandResult { status, exit_code } => {
                exits.push((status.to_owned(), exit_code))
            }
            Update::Text(_) | Update::Plan(_) | Update::Usage { .. } => {}
        },
    )
    .await
    .unwrap();
    assert_eq!(thread, "thread-7");
    assert_eq!(
        seen,
        [
            "Running Get-ChildItem",
            "Running git log",
            "Declined an action in read-only mode"
        ]
    );
    assert_eq!(exits, [("failed".to_owned(), Some(2))]);
    let sent = String::from_utf8(sent).unwrap();
    assert!(
        sent.lines()
            .any(|line| serde_json::from_str::<Value>(line).unwrap()
                == json!({"id":"permission-request","result":{"decision":"decline"}}))
    );
    let resume: Value = sent
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|request| request["id"] == 3)
        .unwrap();
    assert_eq!(resume["method"], "thread/resume");
    assert_eq!(
        resume["params"],
        json!({"threadId":"thread-7","sandbox":"read-only","approvalPolicy":"never"})
    );
}

#[tokio::test]
async fn a_failed_turn_says_why_without_repeating_credentials() {
    let replies = [
        json!({"id":1,"result":{}}),
        json!({"id":2,"result":{"account":{"type":"chatgpt"}}}),
        json!({"id":3,"result":{"thread":{"id":"thread-7"}}}),
        json!({"id":4,"result":{"turn":{"id":"turn-2"}}}),
        json!({"method":"turn/completed","params":{"threadId":"thread-7","turn":{
            "id":"turn-2","status":"failed",
            "error":{"message":"You've hit your usage limit.\nAuthorization: Bearer abc"}}}}),
    ];
    let input: String = replies.iter().map(|reply| format!("{reply}\n")).collect();
    let mut sent = Vec::new();
    let error = run_read_only_turn(
        input.as_bytes(),
        &mut sent,
        &TurnOptions::default(),
        "Hello",
        |_| {},
    )
    .await
    .unwrap_err()
    .to_string();
    assert!(error.contains("usage limit"), "{error}");
    assert!(!error.contains("Bearer"), "{error}");
}

#[tokio::test]
async fn refuses_an_oversized_provider_frame() {
    let mut frame = vec![b'x'; 8 * 1024 * 1024 + 1];
    frame.push(b'\n');
    let error = read_account(frame.as_slice(), tokio::io::sink())
        .await
        .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert!(error.to_string().contains("frame limit"));
}

#[tokio::test]
async fn codex_words_are_shown_as_written_and_messages_stay_apart() {
    let item = |method: &str, item: Value| json!({"method": method, "params": {"threadId":"t","turnId":"u","item": item}});
    let delta = |id: &str, text: &str| {
        json!({"method":"item/agentMessage/delta",
            "params":{"threadId":"t","turnId":"u","itemId":id,"delta":text}})
    };
    let replies = [
        json!({"id":1,"result":{}}),
        json!({"id":2,"result":{"account":{"type":"chatgpt"}}}),
        json!({"id":3,"result":{"thread":{"id":"t"}}}),
        json!({"id":4,"result":{"turn":{"id":"u"}}}),
        item(
            "item/started",
            json!({"type":"agentMessage","id":"c","phase":"commentary"}),
        ),
        delta("c", "I will read."),
        item(
            "item/completed",
            json!({"type":"agentMessage","id":"c","phase":"commentary",
            "text":"I will read `a.txt`."}),
        ),
        item(
            "item/completed",
            json!({"type":"reasoning","id":"r","summary":["**Looking**"]}),
        ),
        item("item/started", json!({"type":"agentMessage","id":"a"})),
        delta("a", "one"),
        item("item/started", json!({"type":"agentMessage","id":"b"})),
        delta("b", "two"),
        json!({"method":"turn/completed","params":{"threadId":"t",
            "turn":{"id":"u","status":"completed"}}}),
    ];
    let input: String = replies.iter().map(|reply| format!("{reply}\n")).collect();
    let (mut answer, mut steps) = (String::new(), Vec::new());
    run_read_only_turn(
        input.as_bytes(),
        &mut Vec::new(),
        &TurnOptions::default(),
        "Go",
        |update| match update {
            Update::Text(text) => answer.push_str(text),
            Update::Step(line) => steps.push(line.to_owned()),
            _ => {}
        },
    )
    .await
    .unwrap();
    assert_eq!(answer, "one\n\ntwo");
    assert_eq!(steps, ["» I will read `a.txt`.", "» **Looking**"]);
}
