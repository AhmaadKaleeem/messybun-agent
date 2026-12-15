//! One approved command inside Codex's protected Windows sandbox.
//! It can write in the project folder and temporary folders only, and has no network.
//! It can still read other files on the computer.
use std::io;
use std::path::{Path, PathBuf};

use tokio::io::AsyncReadExt;

use crate::process::{Spec, start};

/// Output past this is read and thrown away.
const MAX_SHOWN: usize = 1024 * 1024;

/// Holds the typed line. cmd reads it from here, so no quoting on the way can change it.
const LINE: &str = "MESSYBUN_COMMAND";

/// The program every typed command runs in.
pub fn shell() -> PathBuf {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    PathBuf::from(root).join("System32").join("cmd.exe")
}

/// True once Codex's protected mode has been set up on this computer. Starting it before
/// that would put a Windows administrator question in front of the person unasked.
pub fn set_up() -> bool {
    let home = std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|home| Path::new(&home).join(".codex")));
    home.is_some_and(|home| home.join(".sandbox").join("setup_marker.json").is_file())
}

/// `codex` must be absolute. `line` is what the person approved, as they would type it.
// shortcut: %NAME% inside the line stays as written, run a script file if that is needed.
pub fn sandboxed(codex: &Path, project: &Path, line: &str) -> Spec {
    // Both settings are forced here, so the person's own Codex settings cannot widen them.
    Spec::new(codex, project)
        .args(["sandbox", "-c", r#"windows.sandbox="elevated""#])
        .args(["-P", ":workspace", "-C"])
        .args([project])
        .args(["--"])
        .args([shell()])
        .args(["/d", "/c"])
        .args([format!("%{LINE}%")])
        .env(LINE, line)
}

/// Runs it and passes output on as it arrives. Dropping the future stops everything it started.
// shortcut: each piece is read as UTF-8, so other alphabets can show wrong characters.
pub async fn run(spec: &Spec, mut show: impl FnMut(&str)) -> io::Result<Option<i32>> {
    let mut process = start(spec)?;
    drop(process.stdin()?);
    let mut out = process.stdout()?;
    let mut errors = process.stderr()?;
    let (mut one, mut two) = ([0u8; 4096], [0u8; 4096]);
    let (mut out_open, mut errors_open) = (true, true);
    let mut shown = 0;
    let mut pass = |bytes: &[u8]| {
        if shown < MAX_SHOWN {
            shown += bytes.len();
            show(&String::from_utf8_lossy(bytes));
            if shown >= MAX_SHOWN {
                show("\nThe rest of the output is not shown.\n");
            }
        }
    };
    while out_open || errors_open {
        tokio::select! {
            read = out.read(&mut one), if out_open => match read? {
                0 => out_open = false,
                count => pass(&one[..count]),
            },
            read = errors.read(&mut two), if errors_open => match read? {
                0 => errors_open = false,
                count => pass(&two[..count]),
            },
        }
    }
    Ok(process.wait().await?.code())
}
