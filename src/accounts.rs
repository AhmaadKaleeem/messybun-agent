//! Account profiles: a provider, a label and the native runtime's config directory.
//! No secrets are stored here; each CLI keeps its own credentials in that directory.
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    Codex,
    Claude,
}

impl Provider {
    pub fn parse(value: &str) -> io::Result<Self> {
        match value {
            "codex" => Ok(Self::Codex),
            "claude" => Ok(Self::Claude),
            _ => Err(io::Error::new(ErrorKind::InvalidInput, "Unknown provider")),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Claude => "claude",
        }
    }
}

/// The profile every provider has: the CLI's own default config directory.
pub const DEFAULT: &str = "default";

pub fn validate(name: &str) -> io::Result<&str> {
    let valid = !name.is_empty()
        && name.len() <= 32
        && name != DEFAULT
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
    if valid {
        return Ok(name);
    }
    Err(io::Error::new(
        ErrorKind::InvalidInput,
        "Use 1 to 32 letters, digits, - or _ for an account name",
    ))
}

/// `None` means the CLI's default directory.
pub fn home(root: &Path, provider: Provider, name: &str) -> io::Result<Option<PathBuf>> {
    if name == DEFAULT {
        return Ok(None);
    }
    let directory = root.join(provider.name()).join(validate(name)?);
    if !directory.is_dir() {
        return Err(io::Error::new(ErrorKind::NotFound, "Account not found"));
    }
    Ok(Some(directory))
}

pub fn add(root: &Path, provider: Provider, name: &str) -> io::Result<PathBuf> {
    let directory = root.join(provider.name()).join(validate(name)?);
    fs::create_dir_all(&directory)?;
    Ok(directory)
}

/// Deletes the profile folder, including the sign in and history the provider kept there.
/// The CLI's default directory is never touched.
pub fn remove(root: &Path, provider: Provider, name: &str) -> io::Result<()> {
    fs::remove_dir_all(root.join(provider.name()).join(validate(name)?))
}

pub fn list(root: &Path) -> io::Result<Vec<Value>> {
    let mut accounts = Vec::new();
    for provider in [Provider::Codex, Provider::Claude] {
        accounts.push(json!({"provider": provider.name(), "name": DEFAULT, "home": null}));
        let entries = match fs::read_dir(root.join(provider.name())) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry?;
            if entry.file_type()?.is_dir()
                && let Some(name) = entry.file_name().to_str()
                && validate(name).is_ok()
            {
                names.push(name.to_owned());
            }
        }
        names.sort();
        for name in names {
            let home = root.join(provider.name()).join(&name);
            accounts.push(json!({"provider": provider.name(), "name": name, "home": home}));
        }
    }
    Ok(accounts)
}
