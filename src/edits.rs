//! Applies a change the user approved. Providers stay read-only; this is the only write path.
//! `file` and the text come from agent output, so both are untrusted.
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Component, Path, PathBuf};

/// Small enough that the UI can always keep a copy for undo.
const MAX_BYTES: u64 = 200 * 1024;

/// The file's content around one change, kept so the change can be undone.
#[derive(Debug, PartialEq)]
pub struct Applied {
    pub before: Option<String>,
    pub after: String,
}

fn refuse(message: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidInput, message)
}

/// Names Windows treats specially, or that could read differently on screen.
fn is_odd(part: &std::ffi::OsStr) -> bool {
    let name = part.to_string_lossy();
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.ends_with(|c: char| c.is_ascii_digit()));
    let hidden = |c: char| {
        c.is_control()
            || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}')
    };
    device || name.ends_with(['.', ' ']) || name.chars().any(hidden)
}

fn is_git(part: &std::ffi::OsStr) -> bool {
    // Windows drops trailing dots and spaces, so ".git." is ".git".
    part.to_string_lossy()
        .trim_end_matches(['.', ' '])
        .eq_ignore_ascii_case(".git")
}

/// Resolves `file` inside `project`, following links, and refuses anything outside it or in `.git`.
pub(crate) fn resolve(project: &Path, file: &str) -> io::Result<PathBuf> {
    let relative = Path::new(file);
    let plain = !file.is_empty()
        && !file.contains(':')
        && relative
            .components()
            .all(|c| matches!(c, Component::Normal(part) if !is_git(part) && !is_odd(part)));
    if !plain {
        return Err(refuse(
            "That file is not an ordinary file inside your folder.",
        ));
    }
    let root = project.canonicalize()?;
    let target = root.join(relative);
    // The deepest part that already exists decides where the write really lands.
    let mut existing = target.as_path();
    while existing.symlink_metadata().is_err() {
        existing = existing.parent().ok_or_else(|| refuse("Bad file path."))?;
    }
    let real = existing.canonicalize()?;
    let inside = real
        .strip_prefix(&root)
        .is_ok_and(|rest| !rest.components().any(|c| is_git(c.as_os_str())));
    if !inside {
        return Err(refuse("That change points outside your folder."));
    }
    Ok(target)
}

fn read(path: &Path) -> io::Result<Option<String>> {
    match fs::metadata(path) {
        Ok(data) if data.len() > MAX_BYTES => Err(refuse("That file is too large to change here.")),
        Ok(_) => fs::read_to_string(path).map(Some),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Writes beside the target and renames over it, so a failure never leaves half a file.
fn write(path: &Path, content: &str) -> io::Result<()> {
    // A link inside the project keeps pointing at its file.
    let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let temp = path.with_file_name(format!(".messybun-{}.tmp", std::process::id()));
    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(content.as_bytes())?;
        if let Ok(data) = fs::metadata(&path) {
            file.set_permissions(data.permissions())?;
        }
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, &path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// Where `old` appears as whole lines.
fn line_matches(content: &str, old: &str) -> Vec<usize> {
    content
        .match_indices(old)
        .map(|(start, _)| start)
        .filter(|&start| {
            let end = start + old.len();
            let rest = &content[end..];
            (start == 0 || content[..start].ends_with('\n'))
                && (old.ends_with('\n')
                    || rest.is_empty()
                    || rest.starts_with('\n')
                    || rest.starts_with("\r\n"))
        })
        .collect()
}

/// Replaces the one place `old` appears, as whole lines, with `new`. An empty `old` creates a new file.
pub fn apply(project: &Path, file: &str, old: &str, new: &str) -> io::Result<Applied> {
    let path = resolve(project, file)?;
    let before = read(&path)?;
    let after = match &before {
        None if old.is_empty() => new.to_owned(),
        None => return Err(refuse("That file does not exist.")),
        Some(_) if old.is_empty() => return Err(refuse("That file already exists.")),
        Some(content) => {
            // Agents answer with plain newlines; keep the file's Windows line endings.
            let crlf = content.contains("\r\n");
            let fit = |text: &str| {
                let plain = text.replace("\r\n", "\n");
                if crlf {
                    plain.replace('\n', "\r\n")
                } else {
                    plain
                }
            };
            let old = fit(old);
            let [start] = line_matches(content, &old)[..] else {
                return Err(refuse(
                    "The file no longer matches this change. Nothing was changed.",
                ));
            };
            let mut changed = content.clone();
            changed.replace_range(start..start + old.len(), &fit(new));
            changed
        }
    };
    if after.len() as u64 > MAX_BYTES {
        return Err(refuse("That file is too large to change here."));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    write(&path, &after)?;
    Ok(Applied { before, after })
}

/// Puts the file back, but only if nobody has edited it since the change.
pub fn revert(project: &Path, file: &str, before: Option<&str>, after: &str) -> io::Result<()> {
    let path = resolve(project, file)?;
    if read(&path)?.as_deref() != Some(after) {
        return Err(refuse(
            "The file was edited after this change, so it was left alone.",
        ));
    }
    match before {
        Some(content) => write(&path, content),
        None => fs::remove_file(path),
    }
}

/// Deletes one text file and keeps its text, so undo can bring it back.
pub fn remove(project: &Path, file: &str) -> io::Result<Applied> {
    let path = resolve(project, file)?;
    let Some(before) = read(&path)? else {
        return Err(refuse("That file does not exist."));
    };
    fs::remove_file(&path)?;
    Ok(Applied {
        before: Some(before),
        after: String::new(),
    })
}

/// Puts a deleted file back, unless something took its place.
pub fn restore(project: &Path, file: &str, before: &str) -> io::Result<()> {
    let path = resolve(project, file)?;
    if path.symlink_metadata().is_ok() {
        return Err(refuse("A file is there now, so it was left alone."));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    write(&path, before)
}

/// Moves one file. It never replaces a file and never leaves the folder.
pub fn rename(project: &Path, from: &str, to: &str) -> io::Result<()> {
    let (source, target) = (resolve(project, from)?, resolve(project, to)?);
    if !fs::metadata(&source)?.is_file() {
        return Err(refuse("Only a file can be renamed here."));
    }
    if target.symlink_metadata().is_ok() {
        return Err(refuse("A file with that name already exists."));
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::rename(source, target)
}

/// Moves a renamed file back, unless something took its old place.
pub fn unrename(project: &Path, from: &str, to: &str) -> io::Result<()> {
    rename(project, to, from)
}
