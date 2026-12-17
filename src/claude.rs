//! Claude Code print mode, one turn per process.
use std::io::{self, ErrorKind};
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::checkpoints::UNSAVED_SECRETS;
use crate::process::{Spec, error_tail, redact, run_text, start};
use crate::turn::{NOTE, Policy, RUN_LIMIT, SIGN_IN_LIMIT, TurnOptions, Update, ask, short, step};

mod manage;
pub use manage::*;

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

/// For a person who lets Claude Code change files. `--restricted` keeps the file tools in the
/// working directory, through links too, and holds back git, tool and editor settings. No tool
/// here runs a program.
const EDIT_ARGS: &[&str] = &[
    "--print",
    "--output-format",
    "stream-json",
    "--verbose",
    "--include-partial-messages",
    "--restricted",
    "--tools",
    "Read,Glob,Grep,Edit,Write",
    "--strict-mcp-config",
    "--permission-mode",
    "acceptEdits",
];

/// The command line for one turn.
pub fn turn_args(edits: bool) -> Vec<String> {
    let base = if edits { EDIT_ARGS } else { READ_ONLY_ARGS };
    let mut args: Vec<String> = base.iter().map(|arg| (*arg).to_owned()).collect();
    if edits {
        let deny: Vec<String> = UNSAVED_SECRETS
            .iter()
            .map(|name| format!("Edit(**/{name})"))
            .collect();
        args.push("--disallowedTools".to_owned());
        args.push(deny.join(","));
    }
    args
}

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

static AUTOCOMPACT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The size at which Claude Code compacts a chat by itself. 0 means its own choice. Claude
/// Code accepts 100000 or more.
pub fn set_autocompact(tokens: u32) -> io::Result<()> {
    if tokens != 0 && !(100_000..=2_000_000).contains(&tokens) {
        return Err(io::Error::other("Use 0, or 100000 tokens or more."));
    }
    AUTOCOMPACT.store(tokens, std::sync::atomic::Ordering::Relaxed);
    Ok(())
}

fn with_autocompact(spec: Spec) -> Spec {
    match AUTOCOMPACT.load(std::sync::atomic::Ordering::Relaxed) {
        0 => spec,
        tokens => spec.args(["--autocompact", &tokens.to_string()]),
    }
}

fn spec(executable: &Path, home: Option<&Path>, cwd: &Path) -> Spec {
    let spec = Spec::new(executable, cwd);
    match home {
        Some(home) => spec.env("CLAUDE_CONFIG_DIR", home),
        None => spec,
    }
}

/// How the profile is signed in: "signed in", "API key" or "signed out".
pub async fn sign_in_state(executable: &Path, home: Option<&Path>) -> io::Result<&'static str> {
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
    Ok(state_label(&status))
}

/// Claude Code decides which of its sign-in methods it uses. The app only says when it is billed by use.
pub fn state_label(status: &Value) -> &'static str {
    if status["loggedIn"] != true {
        return "signed out";
    }
    let billed_by_use = status["apiKeySource"].is_string()
        || status["apiProvider"]
            .as_str()
            .is_some_and(|provider| provider != "firstParty");
    if billed_by_use {
        "API key"
    } else {
        "signed in"
    }
}

/// The plan, models and usage windows of a profile. No prompt is sent, so no model turn is used.
pub async fn overview(executable: &Path, home: Option<&Path>) -> io::Result<Value> {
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

/// `claude auth login` as Anthropic publishes it. Claude Code opens the page itself and keeps
/// the credentials; what it prints is not read. It runs outside a job object so that a browser
/// it has to start stays open afterwards.
pub async fn sign_in(executable: &Path, home: Option<&Path>) -> io::Result<()> {
    let spec = spec(executable, home, &std::env::temp_dir());
    let mut command = tokio::process::Command::new(&spec.program);
    command
        .args(["auth", "login"])
        .current_dir(&spec.cwd)
        .envs(spec.env.iter().map(|(name, value)| (name, value)))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    let mut child = command.spawn()?;
    // Held open: the command also waits at a prompt, and a closed input would end it.
    let _input = child.stdin.take();
    let errors = child
        .stderr
        .take()
        .map(|errors| tokio::spawn(error_tail(errors)));
    let status = tokio::time::timeout(SIGN_IN_LIMIT, child.wait())
        .await
        .map_err(|_| io::Error::new(ErrorKind::TimedOut, "Claude sign in timed out"))??;
    if status.success() {
        return Ok(());
    }
    let detail = match errors {
        Some(errors) => tokio::time::timeout(Duration::from_secs(1), errors)
            .await
            .ok()
            .and_then(Result::ok)
            .unwrap_or_default(),
        None => String::new(),
    };
    Err(io::Error::other(format!(
        "Claude Code did not sign in. {detail}"
    )))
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
    let args = if options.trusted {
        trusted_args(options.policy)
    } else {
        turn_args(options.edits)
    };
    let mut spec = spec(executable, home, workspace).args(args);
    if let Some(model) = &options.model {
        spec = spec.args(["--model", model]);
    }
    if let Some(effort) = &options.effort {
        spec = spec.args(["--effort", effort]);
    }
    if let Some(session) = &options.resume {
        spec = spec.args(["--resume", session]);
    }
    let spec = with_autocompact(spec);
    let mut run = start(&spec)?;
    let mut input = run.stdin()?;
    let output = run.stdout()?;
    run.finish("Claude run", Some(RUN_LIMIT), async {
        // The prompt goes over stdin so it is never parsed as a flag.
        if options.trusted {
            // Stdin stays open for the answers to permission requests.
            let message = json!({"type":"user","message":{"role":"user","content":prompt}});
            input.write_all(format!("{message}\n").as_bytes()).await?;
            input.flush().await?;
            converse(output, input, options, on_update).await
        } else {
            input.write_all(prompt.as_bytes()).await?;
            drop(input);
            read_stream(output, on_update).await
        }
    })
    .await
}

/// Forwards text deltas and returns the native session ID once the run succeeds.
pub async fn read_stream(
    input: impl AsyncBufRead + Unpin,
    on_update: impl FnMut(Update<'_>),
) -> io::Result<String> {
    converse(input, tokio::io::sink(), &TurnOptions::default(), on_update).await
}

/// `read_stream` that also answers permission requests on `output`.
pub async fn converse(
    mut input: impl AsyncBufRead + Unpin,
    mut output: impl AsyncWrite + Unpin,
    options: &TurnOptions,
    mut on_update: impl FnMut(Update<'_>),
) -> io::Result<String> {
    const MAX_LINE_BYTES: u64 = 8 * 1024 * 1024;
    let mut line = String::new();
    let (mut tasks, mut wrote) = (Vec::new(), false);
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
            Some("control_request") => {
                let reply = permission(options, &message).await;
                output.write_all(format!("{reply}\n").as_bytes()).await?;
                output.flush().await?;
            }
            Some("stream_event") if message["parent_tool_use_id"].is_null() => {
                let event = &message["event"];
                // Each new block of the answer is its own paragraph.
                if event["type"] == "content_block_start"
                    && event["content_block"]["type"] == "text"
                    && wrote
                {
                    on_update(Update::Text("\n\n"));
                }
                if let Some(text) = event["delta"]["text"].as_str() {
                    wrote = true;
                    on_update(Update::Text(text));
                }
            }
            Some("assistant") if message["parent_tool_use_id"].is_null() => {
                for block in message["message"]["content"]
                    .as_array()
                    .into_iter()
                    .flatten()
                {
                    // Claude's own reasoning summary, shown as written between the steps.
                    if block["type"] == "thinking" {
                        let thought = redact(block["thinking"].as_str().unwrap_or_default());
                        if !thought.trim().is_empty() {
                            on_update(Update::Step(&format!("{NOTE}{}", thought.trim())));
                        }
                        continue;
                    }
                    if block["type"] != "tool_use" {
                        continue;
                    }
                    let input = &block["input"];
                    let text = |name: &str| input[name].as_str().unwrap_or_default();
                    // The task list shows as a plan, so its own calls are not steps.
                    if matches!(
                        block["name"].as_str(),
                        Some("ToolSearch" | "TaskCreate" | "TaskUpdate" | "TaskGet" | "TaskList")
                    ) {
                        continue;
                    }
                    let line = match block["name"].as_str() {
                        Some("Read") => {
                            let file = text("file_path").rsplit(['/', '\\']).next();
                            step("Reading", file.unwrap_or_default())
                        }
                        Some("Edit" | "Write") => {
                            let file = block["input"]["file_path"].as_str();
                            step("Editing", file.unwrap_or_default())
                        }
                        Some("Glob") => step("Looking for", text("pattern")),
                        Some("Grep") => step("Searching for", text("pattern")),
                        Some("Bash" | "PowerShell") => step("Running", text("command")),
                        Some("Skill") => step("Using the skill", text("skill")),
                        Some("Agent" | "Task") => step("Starting a helper to", text("description")),
                        Some("WebSearch") => step("Searching the web for", text("query")),
                        Some("WebFetch") => step("Reading the page", text("url")),
                        Some(name) => match name
                            .strip_prefix("mcp__")
                            .and_then(|n| n.split_once("__"))
                        {
                            Some((server, tool)) => step("Using", &format!("{tool} from {server}")),
                            None => step("Using", name),
                        },
                        None => None,
                    };
                    if let Some(line) = line {
                        on_update(Update::Step(&line));
                    }
                }
            }
            Some("user") if message["parent_tool_use_id"].is_null() => {
                if track(&mut tasks, &message["tool_use_result"]) {
                    let plan = tasks.iter().map(|(_, task)| task.clone()).collect();
                    on_update(Update::Plan(&plan));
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

/// A trusted folder loads the person's own settings, so no `--restricted`, tool list or
/// MCP limit. Everything those settings do not already allow is asked on stdin.
const TRUSTED_ARGS: &[&str] = &[
    "-p",
    "--input-format",
    "stream-json",
    "--output-format",
    "stream-json",
    "--verbose",
    "--include-partial-messages",
    // Claude Code's task list is off in this mode unless it is named. It changes nothing.
    "--allowedTools",
    "TaskCreate,TaskUpdate",
    "--permission-prompts",
    "host",
    "--permission-prompt-tool",
    "stdio",
];

pub fn trusted_args(policy: Policy) -> Vec<String> {
    let mode: &[&str] = match policy {
        Policy::Ask => &["--permission-mode", "manual"],
        Policy::WhenNeeded => &["--permission-mode", "acceptEdits"],
        Policy::Never => &[
            "--permission-mode",
            "bypassPermissions",
            "--allow-dangerously-skip-permissions",
        ],
    };
    TRUSTED_ARGS
        .iter()
        .chain(mode)
        .map(|arg| (*arg).to_owned())
        .collect()
}

/// Claude Code reports its task list one change at a time. Returns true after a change.
fn track(tasks: &mut Vec<(String, Value)>, result: &Value) -> bool {
    if let (Some(id), Some(subject)) = (
        result["task"]["id"].as_str(),
        result["task"]["subject"].as_str(),
    ) {
        tasks.push((id.to_owned(), json!({"step": subject, "status": "pending"})));
        return true;
    }
    let status = match result["statusChange"]["to"].as_str() {
        Some("in_progress") => "inProgress",
        Some("completed") => "completed",
        Some("pending") => "pending",
        Some("deleted") => "deleted",
        _ => return false,
    };
    let Some(at) = tasks
        .iter()
        .position(|(id, _)| result["taskId"] == id.as_str())
    else {
        return false;
    };
    if status == "deleted" {
        tasks.remove(at);
    } else {
        tasks[at].1["status"] = status.into();
    }
    true
}

async fn permission(options: &TurnOptions, message: &Value) -> Value {
    let id = &message["request_id"];
    let request = &message["request"];
    if request["subtype"] != "can_use_tool" {
        return json!({"type":"control_response","response":
            {"subtype":"error","request_id":id,"error":"Not supported"}});
    }
    let input = &request["input"];
    let tool = request["tool_name"].as_str().unwrap_or("Unknown tool");
    let action = match input["command"].as_str() {
        Some(command) => format!("{tool}\n{command}"),
        None => format!("{tool}\n{input}"),
    };
    // Claude Code's own words for why it asks.
    let reason = ["description", "decision_reason", "title"]
        .iter()
        .find_map(|name| {
            request[*name]
                .as_str()
                .filter(|text| !text.trim().is_empty())
        });
    let response = if ask(options, action, true, reason).await {
        json!({"behavior":"allow","updatedInput":input})
    } else {
        json!({"behavior":"deny","message":"The person did not allow this. Do not try another way."})
    };
    json!({"type":"control_response","response":
        {"subtype":"success","request_id":id,"response":response}})
}
