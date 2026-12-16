//! Runs provider and tool processes under a shared supervisor.
//! On Windows every child joins a Job Object that is terminated when the run ends
//! or when this app exits. This stops runaway processes; it is not a sandbox.
use std::ffi::OsString;
use std::future::Future;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::process::{ExitStatus, Stdio};
use std::time::Duration;

#[cfg(unix)]
use process_wrap::tokio::ProcessGroup;
use process_wrap::tokio::{ChildWrapper, CommandWrap, KillOnDrop};
#[cfg(windows)]
use process_wrap::tokio::{CreationFlags, JobObject};
use tokio::io::{AsyncRead, AsyncReadExt, BufReader};
use tokio::process::{ChildStderr, ChildStdin, ChildStdout};
use tokio::time::timeout;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const ERROR_TAIL_BYTES: usize = 16 * 1024;

pub struct Spec {
    /// Must be absolute. The supervisor passes an argument list without building a shell command.
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub cwd: PathBuf,
    /// Added to the inherited environment.
    pub env: Vec<(OsString, OsString)>,
}

impl Spec {
    pub fn new(program: impl Into<PathBuf>, cwd: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            cwd: cwd.into(),
            env: Vec::new(),
        }
    }

    pub fn args<I: IntoIterator<Item = S>, S: Into<OsString>>(mut self, args: I) -> Self {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }

    pub fn env(mut self, name: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.env.push((name.into(), value.into()));
        self
    }
}

/// A started process tree. Dropping it kills the whole tree.
pub struct Supervised(Box<dyn ChildWrapper>);

/// An error means the process never ran. After `Ok` it may already have acted.
static NODE_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// The folder that holds the Node.js copy of Messy Bun. Provider processes find `node`,
/// `npm` and `npx` there when the person's own PATH has none. The person's Node comes first.
pub fn set_node_dir(dir: PathBuf) {
    let _ = NODE_DIR.set(dir);
}

fn path_with_node(spec: &Spec) -> Option<(&'static str, OsString)> {
    let dir = NODE_DIR.get()?;
    let own = spec
        .env
        .iter()
        .rev()
        .find(|(name, _)| name == "PATH")
        .map(|(_, value)| value.clone())
        .or_else(|| std::env::var_os("PATH"))
        .unwrap_or_default();
    let mut paths: Vec<PathBuf> = std::env::split_paths(&own).collect();
    paths.push(dir.clone());
    std::env::join_paths(paths)
        .ok()
        .map(|joined| ("PATH", joined))
}

pub fn start(spec: &Spec) -> io::Result<Supervised> {
    if !spec.program.is_absolute() {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "Program path must be absolute",
        ));
    }
    let mut command = CommandWrap::with_new(&spec.program, |command| {
        command
            .args(&spec.args)
            .current_dir(&spec.cwd)
            .envs(spec.env.iter().map(|(name, value)| (name, value)))
            .envs(path_with_node(spec))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
    });
    command.wrap(KillOnDrop);
    #[cfg(windows)]
    command.wrap(CreationFlags(CREATE_NO_WINDOW));
    #[cfg(windows)]
    command.wrap(JobObject);
    #[cfg(unix)]
    command.wrap(ProcessGroup::leader());
    Ok(Supervised(command.spawn()?))
}

fn missing(pipe: &str) -> io::Error {
    io::Error::other(format!("Process {pipe} was already taken"))
}

impl Supervised {
    pub fn stdin(&mut self) -> io::Result<ChildStdin> {
        self.0.stdin().take().ok_or_else(|| missing("input"))
    }

    pub fn stdout(&mut self) -> io::Result<BufReader<ChildStdout>> {
        let output = self.0.stdout().take().ok_or_else(|| missing("output"))?;
        Ok(BufReader::new(output))
    }

    pub fn stderr(&mut self) -> io::Result<ChildStderr> {
        self.0.stderr().take().ok_or_else(|| missing("errors"))
    }

    /// Waits for the program and, on Windows, the whole job. Drain both outputs while waiting.
    pub async fn wait(&mut self) -> io::Result<ExitStatus> {
        self.0.wait().await
    }

    pub async fn stop(&mut self) -> io::Result<()> {
        self.0.start_kill()?;
        self.0.wait().await.map(|_| ())
    }

    /// Drives one protocol exchange, then kills the tree. `limit` covers all of `work`,
    /// including writing input. A failure carries the end of the error output.
    pub async fn finish<T>(
        mut self,
        label: &str,
        limit: Option<Duration>,
        work: impl Future<Output = io::Result<T>>,
    ) -> io::Result<T> {
        let tail = self
            .stderr()
            .ok()
            .map(|errors| tokio::spawn(error_tail(errors)));
        let result = match limit {
            Some(limit) => timeout(limit, work).await.unwrap_or_else(|_| {
                Err(io::Error::new(
                    ErrorKind::TimedOut,
                    format!("{label} timed out"),
                ))
            }),
            None => work.await,
        };
        let cleanup = self.stop().await;
        let result = result.and_then(|value| cleanup.map(|()| value));
        let Err(error) = result else {
            return result;
        };
        let detail = match tail {
            Some(tail) => match timeout(Duration::from_secs(1), tail).await {
                Ok(Ok(detail)) => detail,
                _ => String::new(),
            },
            None => String::new(),
        };
        if detail.is_empty() {
            return Err(error);
        }
        Err(io::Error::new(error.kind(), format!("{error}\n{detail}")))
    }
}

impl Drop for Supervised {
    fn drop(&mut self) {
        let _ = self.0.start_kill();
    }
}

/// The last lines of an error stream, without lines that may name a credential.
pub async fn error_tail(mut errors: impl AsyncRead + Unpin) -> String {
    let mut kept = Vec::new();
    let mut starts_mid_line = false;
    let mut chunk = [0; 4096];
    while let Ok(read @ 1..) = errors.read(&mut chunk).await {
        kept.extend_from_slice(&chunk[..read]);
        if kept.len() > ERROR_TAIL_BYTES {
            let discarded = kept.len() - ERROR_TAIL_BYTES;
            starts_mid_line = kept[discarded - 1] != b'\n';
            kept.drain(..discarded);
        }
    }
    // A clipped line may have lost the marker that would have caused redaction.
    let start = if starts_mid_line {
        kept.iter()
            .position(|&byte| byte == b'\n')
            .map_or(kept.len(), |newline| newline + 1)
    } else {
        0
    };
    let mut detail = redact(&String::from_utf8_lossy(&kept[start..]));
    let mut excess = detail.len().saturating_sub(ERROR_TAIL_BYTES);
    while !detail.is_char_boundary(excess) {
        excess += 1;
    }
    detail.drain(..excess);
    detail
}

pub(crate) fn redact(text: &str) -> String {
    const MARKERS: &[&str] = &[
        "token",
        "secret",
        "password",
        "authorization",
        "bearer",
        "api_key",
        "apikey",
        "api key",
        "sk-",
    ];
    text.lines()
        .filter(|line| {
            let line = line.to_ascii_lowercase();
            !MARKERS.iter().any(|marker| line.contains(marker))
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned()
}

/// Runs one command to its end and returns what it printed, up to 4 MiB. A failure to start,
/// or the time limit, is an error.
pub async fn run_text(
    spec: &Spec,
    what: &'static str,
    limit: std::time::Duration,
) -> io::Result<String> {
    use tokio::io::AsyncReadExt;
    let mut run = start(spec)?;
    drop(run.stdin()?);
    let mut output = run.stdout()?.take(4 * 1024 * 1024);
    let mut reply = Vec::new();
    run.finish(what, Some(limit), output.read_to_end(&mut reply))
        .await?;
    Ok(String::from_utf8_lossy(&reply).into_owned())
}
