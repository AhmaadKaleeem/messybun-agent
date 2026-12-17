use std::env;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use messy_bun::codex;
use messy_bun::discovery::{self, Tool};

const USAGE: &str = "Usage: messy-bun doctor [workspace] | messy-bun inspect <workspace> <prompt>";

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let command = args.next();
    if command.is_none() {
        println!("Messy Bun Agent\n{USAGE}");
        return Ok(());
    }
    let (workspace, prompt) = match command.as_deref().and_then(|value| value.to_str()) {
        Some("doctor") => (
            args.next()
                .map(PathBuf::from)
                .unwrap_or(env::current_dir()?),
            None,
        ),
        Some("inspect") => (
            PathBuf::from(args.next().ok_or_else(|| io::Error::other(USAGE))?),
            Some(
                args.next()
                    .and_then(|value| value.into_string().ok())
                    .ok_or_else(|| io::Error::other(USAGE))?,
            ),
        ),
        _ => return Err(io::Error::other(USAGE)),
    };
    if args.next().is_some() {
        return Err(io::Error::other(USAGE));
    }
    let workspace = workspace.canonicalize()?;
    if !workspace.is_dir() {
        return Err(io::Error::other("Workspace must be a directory"));
    }
    let executable = discovery::find(Tool::Codex)?;
    if let Some(prompt) = prompt {
        let thread = codex::inspect(
            &executable,
            &workspace,
            None,
            &codex::TurnOptions::default(),
            &prompt,
            |update| match update {
                codex::Update::Text(delta) => {
                    print!("{delta}");
                    let _ = io::stdout().flush();
                }
                codex::Update::Step(line) => eprintln!("{line}"),
                codex::Update::Plan(_)
                | codex::Update::CommandResult { .. }
                | codex::Update::Usage { .. } => {}
            },
        )
        .await?;
        println!();
        eprintln!("Codex thread: {thread}");
    } else {
        let readiness = codex::probe(&executable, &workspace, None).await?;
        println!("Codex App Server: {}", readiness.label());
    }
    Ok(())
}
