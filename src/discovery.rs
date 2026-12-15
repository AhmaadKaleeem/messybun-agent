//! Finds the command line tools Messy Bun drives. Only absolute paths are returned.
//! The extra folders follow cezar's `claude-bin.ts` (MIT): an app started from a
//! launcher often has an older PATH than the person's terminal.
use std::env;
use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::io::AsyncReadExt;

use crate::process::{Spec, start};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Codex,
    Claude,
    Git,
    /// The Windows package installer, used only when the person asks to install a provider.
    Winget,
}

impl Tool {
    fn command(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Claude => "claude",
            Self::Git => "git",
            Self::Winget => "winget.exe",
        }
    }

    /// Arguments for winget. The licence questions are left for the person to answer.
    pub fn install_args(self) -> Option<[&'static str; 10]> {
        let id = match self {
            Self::Codex => "OpenAI.Codex",
            Self::Claude => "Anthropic.ClaudeCode",
            Self::Git | Self::Winget => return None,
        };
        Some([
            "install",
            "--id",
            id,
            "--exact",
            "--source",
            "winget",
            "--scope",
            "user",
            "--interactive",
            "--no-upgrade",
        ])
    }

    fn missing(self) -> &'static str {
        match self {
            Self::Codex => {
                "Codex executable was not found. Install it from https://developers.openai.com/codex/cli"
            }
            Self::Claude => {
                "Claude Code executable was not found. Install it from https://code.claude.com/docs"
            }
            Self::Git => "Git executable was not found. Install it from https://git-scm.com",
            Self::Winget => {
                "Windows package installer was not found. Get App Installer from https://learn.microsoft.com/windows/package-manager/winget"
            }
        }
    }
}

/// PATH first, then where the native, npm, winget and Git installers put things.
fn search_folders() -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = env::var_os("PATH")
        .map(|path| env::split_paths(&path).collect())
        .unwrap_or_default();
    let extra: &[(&str, &str)] = &[
        ("USERPROFILE", ".local/bin"),
        ("APPDATA", "npm"),
        ("LOCALAPPDATA", "Microsoft/WinGet/Links"),
        ("LOCALAPPDATA", "Microsoft/WindowsApps"),
        ("ProgramFiles", "Git/cmd"),
        ("HOME", ".local/bin"),
    ];
    folders.extend(
        extra
            .iter()
            .filter_map(|(root, rest)| Some(Path::new(&env::var_os(root)?).join(rest))),
    );
    folders
}

/// A relative folder such as `.` is skipped, so a project cannot plant a tool.
pub fn find_in(tool: Tool, folders: impl IntoIterator<Item = PathBuf>) -> io::Result<PathBuf> {
    let not_found = || io::Error::new(ErrorKind::NotFound, tool.missing());
    let folders: Vec<PathBuf> = folders.into_iter().filter(|f| f.is_absolute()).collect();
    let joined: OsString = env::join_paths(folders).map_err(|_| not_found())?;
    which::which_in_global(tool.command(), Some(joined))
        .map_err(|_| not_found())?
        .find(|path| path.is_absolute())
        .ok_or_else(not_found)
}

pub fn find(tool: Tool) -> io::Result<PathBuf> {
    find_in(tool, search_folders())
}

/// The first line of `--version`.
pub async fn version(executable: &Path) -> io::Result<String> {
    let mut run = start(&Spec::new(executable, env::temp_dir()).args(["--version"]))?;
    drop(run.stdin()?);
    const LIMIT: usize = 4096;
    let mut output = run.stdout()?.take(LIMIT as u64 + 1);
    let mut errors = run.stderr()?;
    let mut reply = Vec::new();
    let status = tokio::time::timeout(Duration::from_secs(15), async {
        let read_version = async {
            output.read_to_end(&mut reply).await?;
            if reply.len() > LIMIT {
                return Err(io::Error::other(
                    "The tool reported too much version output",
                ));
            }
            Ok(())
        };
        let mut discard = tokio::io::sink();
        let (_, _, status) = tokio::try_join!(
            read_version,
            tokio::io::copy(&mut errors, &mut discard),
            run.wait()
        )?;
        Ok::<_, io::Error>(status)
    })
    .await
    .map_err(|_| io::Error::new(ErrorKind::TimedOut, "Version check timed out"))??;
    if !status.success() {
        return Err(io::Error::other(format!("Version check failed ({status})")));
    }
    String::from_utf8_lossy(&reply)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| io::Error::other("The tool did not report a version"))
}
