//! Claude Code print mode, one read-only turn per process.
use std::io::{self, ErrorKind};
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::codex::{RUN_LIMIT, SIGN_IN_LIMIT, TurnOptions, Update, sign_in_page, step};
use crate::process::{Spec, redact, start};

/// `--restricted` drops code-running tools, ignores settings files (and their hooks)
/// and confines file tools to the working directory.
const READ_ONLY_ARGS: &[&str] = &[
    "--print",
    "--output-format",
    "stream-json",
    "--verbose",
    "--include-partial-messages",
    "--restricted",
    "--tools",
    "Read,Glob,Grep",
    "--strict-mcp-config",
    "--permission-mode",
    "dontAsk",
];

/// Control requests only. No prompt is sent, so no model turn is used.
const CONTROL_ARGS: &[&str] = &[
    "--print",
    "--input-format",
    "stream-json",
    "--output-format",
    "stream-json",
    "--verbose",
    "--restricted",
    "--strict-mcp-config",
    "--tools",
    "",
    "--no-session-persistence",
];

const OVERRIDES: &[&str] = &[
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
    "CLAUDE_CODE_USE_BEDROCK",
    "CLAUDE_CODE_USE_VERTEX",
];

fn spec(executable: &Path, home: Option<&Path>, cwd: &Path) -> Spec {
    let spec = Spec::new(executable, cwd);
    match home {
        Some(home) => spec.env("CLAUDE_CONFIG_DIR", home),
        None => spec,
    }
}

/// Whether the profile has a native Claude sign-in.
pub async fn signed_in(executable: &Path, home: Option<&Path>) -> io::Result<bool> {
    let spec = spec(executable, home, &std::env::temp_dir()).args(["auth", "status"]);
    let mut run = start(&spec)?;
    drop(run.stdin()?);
    let mut output = run.stdout()?.take(64 * 1024);
    let mut reply = Vec::new();
    run.finish(
        "Claude status check",
        Some(Duration::from_secs(15)),
        output.read_to_end(&mut reply),
    )
    .await?;
    let status: Value = serde_json::from_slice(&reply)
        .map_err(|_| io::Error::new(ErrorKind::InvalidData, "Invalid Claude status response"))?;
    Ok(status["loggedIn"] == true)
}

/// An override would answer for some other account or endpoint than the profile's own.
fn refuse_overrides() -> io::Result<()> {
    if OVERRIDES
        .iter()
        .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
    {
        return Err(io::Error::other(
            "Claude API or endpoint override is set. Native subscription required.",
        ));
    }
    Ok(())
}

/// The plan, models and usage windows of a profile. No prompt is sent, so no model turn is used.
pub async fn overview(executable: &Path, home: Option<&Path>) -> io::Result<Value> {
    refuse_overrides()?;
    let spec = spec(executable, home, &std::env::temp_dir()).args(CONTROL_ARGS);
    let mut run = start(&spec)?;
    let mut input = run.stdin()?;
    let output = run.stdout()?;
    run.finish(
        "Claude account query",
        Some(Duration::from_secs(30)),
        async {
            for request in ["list_models", "get_usage"] {
                let line = json!({"type":"control_request","request_id":request,
                "request":{"subtype":request}});
                input.write_all(format!("{line}\n").as_bytes()).await?;
            }
            // Stdin stays open until both replies are in.
            let seen = read_overview(output).await;
            drop(input);
            seen
        },
    )
    .await
}

/// Claude Code's own sign-in. `open` gets the page to show; Claude Code keeps the credentials.
pub async fn sign_in(
    executable: &Path,
    home: Option<&Path>,
    open: impl FnOnce(&str),
) -> io::Result<()> {
    let spec = spec(executable, home, &std::env::temp_dir()).args(CONTROL_ARGS);
    let mut run = start(&spec)?;
    let input = run.stdin()?;
    let output = run.stdout()?;
    let exchange = sign_in_exchange(output, input, open);
    run.finish("Claude sign in", Some(SIGN_IN_LIMIT), exchange)
        .await
}

/// The requests Anthropic's own editor extension uses. They are not a documented interface.
pub async fn sign_in_exchange(
    input: impl AsyncBufRead + Unpin,
    mut output: impl AsyncWrite + Unpin,
    open: impl FnOnce(&str),
) -> io::Result<()> {
    let ask = |id: &str, request: Value| {
        format!(
            "{}\n",
            json!({"type":"control_request","request_id":id,"request":request})
        )
    };
    let start = json!({"subtype":"claude_authenticate","loginWithClaudeAi":true});
    output.write_all(ask("start", start).as_bytes()).await?;
    let mut open = Some(open);
    let mut lines = input.take(1024 * 1024).lines();
    while let Some(line) = lines.next_line().await? {
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if message["type"] != "control_response" {
            continue;
        }
        let reply = &message["response"];
        if reply["subtype"] != "success" {
            let reason = reply["error"].as_str().unwrap_or_default();
            return Err(io::Error::other(format!(
                "Claude Code did not sign in. {}",
                redact(reason)
            )));
        }
        match reply["request_id"].as_str() {
            Some("start") => {
                let url = reply["response"]["automaticUrl"]
                    .as_str()
                    .filter(|url| sign_in_page(url))
                    .ok_or_else(|| io::Error::other("Claude Code did not give a sign in page."))?;
                if let Some(open) = open.take() {
                    open(url);
                }
                let wait = json!({"subtype":"claude_oauth_wait_for_completion"});
                output.write_all(ask("wait", wait).as_bytes()).await?;
            }
            // The reply names the account; it is not kept.
            Some("wait") => return Ok(()),
            _ => {}
        }
    }
    Err(io::Error::new(
        ErrorKind::UnexpectedEof,
        "Claude Code closed before the sign in finished.",
    ))
}

/// Reads the two replies. Whatever is missing stays empty: nothing is estimated.
pub async fn read_overview(mut input: impl AsyncBufRead + Unpin) -> io::Result<Value> {
    const MAX_REPLY_BYTES: u64 = 8 * 1024 * 1024;
    let (mut models, mut usage) = (None, None);
    let mut lines = (&mut input).take(MAX_REPLY_BYTES).lines();
    while models.is_none() || usage.is_none() {
        let Some(line) = lines.next_line().await? else {
            break;
        };
        let Ok(mut message) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if message["type"] != "control_response" {
            continue;
        }
        // An error reply has no `response`, so it reads as empty.
        let body = message["response"]["response"].take();
        match message["response"]["request_id"].as_str() {
            Some("list_models") => models = Some(body),
            Some("get_usage") => usage = Some(body),
            _ => {}
        }
    }
    let (models, usage) = (models.unwrap_or_default(), usage.unwrap_or_default());
    let models: Vec<Value> = models["models"]
        .as_array()
        .into_iter()
        .flatten()
        // "default" is the picker's "automatic model"; overflow entries are older models.
        .filter(|model| model["value"] != "default" && model["overflow"] != true)
        .filter_map(|model| {
            let id = model["value"].as_str()?;
            let efforts = model["supportedEffortLevels"].as_array().cloned();
            Some(
                json!({"id": id, "name": model["displayName"].as_str().unwrap_or(id),
                "efforts": efforts.unwrap_or_default()}),
            )
        })
        .collect();
    let limits: Vec<Value> = [
        ("five_hour", "5 hour"),
        ("seven_day", "Weekly"),
        ("seven_day_opus", "Weekly Opus"),
        ("seven_day_sonnet", "Weekly Sonnet"),
    ]
    .into_iter()
    .filter_map(|(key, label)| {
        let window = &usage["rate_limits"][key];
        let used = window["utilization"].as_f64()?;
        Some(json!({"label": label, "used": used, "resets": window["resets_at"].as_str()}))
    })
    .collect();
    Ok(json!({"plan": usage["subscription_type"].as_str(), "models": models, "limits": limits}))
}

pub async fn inspect(
    executable: &Path,
    workspace: &Path,
    home: Option<&Path>,
    options: &TurnOptions,
    prompt: &str,
    on_update: impl FnMut(Update<'_>),
) -> io::Result<String> {
    if prompt.trim().is_empty() {
        return Err(io::Error::new(ErrorKind::InvalidInput, "Prompt is empty"));
    }
    refuse_overrides()?;
    let mut spec = spec(executable, home, workspace).args(READ_ONLY_ARGS.iter().copied());
    if let Some(model) = &options.model {
        spec = spec.args(["--model", model]);
    }
    if let Some(effort) = &options.effort {
        spec = spec.args(["--effort", effort]);
    }
    if let Some(session) = &options.resume {
        spec = spec.args(["--resume", session]);
    }
    let mut run = start(&spec)?;
    let mut input = run.stdin()?;
    let output = run.stdout()?;
    run.finish("Claude run", Some(RUN_LIMIT), async {
        // The prompt goes over stdin so it is never parsed as a flag.
        input.write_all(prompt.as_bytes()).await?;
        drop(input);
        read_stream(output, on_update).await
    })
    .await
}

/// Forwards text deltas and returns the native session ID once the run succeeds.
pub async fn read_stream(
    mut input: impl AsyncBufRead + Unpin,
    mut on_update: impl FnMut(Update<'_>),
) -> io::Result<String> {
    const MAX_LINE_BYTES: u64 = 8 * 1024 * 1024;
    let mut line = String::new();
    loop {
        line.clear();
        let bytes = (&mut input)
            .take(MAX_LINE_BYTES)
            .read_line(&mut line)
            .await?;
        if bytes == 0 {
            return Err(io::Error::new(
                ErrorKind::UnexpectedEof,
                "Claude Code ended without a result. Check that this account is signed in.",
            ));
        }
        if bytes as u64 == MAX_LINE_BYTES {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "Claude Code message exceeded the frame limit",
            ));
        }
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        match message["type"].as_str() {
            Some("stream_event") if message["parent_tool_use_id"].is_null() => {
                if let Some(text) = message["event"]["delta"]["text"].as_str() {
                    on_update(Update::Text(text));
                }
            }
            Some("assistant") if message["parent_tool_use_id"].is_null() => {
                for block in message["message"]["content"]
                    .as_array()
                    .into_iter()
                    .flatten()
                {
                    if block["type"] != "tool_use" {
                        continue;
                    }
                    let input = &block["input"];
                    let text = |name: &str| input[name].as_str().unwrap_or_default();
                    let line = match block["name"].as_str() {
                        Some("Read") => {
                            let file = text("file_path").rsplit(['/', '\\']).next();
                            step("Reading", file.unwrap_or_default())
                        }
                        Some("Glob") => step("Looking for", text("pattern")),
                        Some("Grep") => step("Searching for", text("pattern")),
                        name => step("Using", name.unwrap_or_default()),
                    };
                    if let Some(line) = line {
                        on_update(Update::Step(&line));
                    }
                }
            }
            Some("result") => {
                if message["is_error"] != false {
                    let reason = message["result"].as_str().unwrap_or("Claude run failed");
                    return Err(io::Error::other(reason.to_owned()));
                }
                return message["session_id"]
                    .as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| io::Error::other("Claude did not provide a session ID"));
            }
            _ => {}
        }
    }
}
