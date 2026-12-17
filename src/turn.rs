//! What a turn needs from any provider: how it is asked to run, how it reports progress, and
//! how it asks the person before an action. Claude Code and Codex both build on this.
use std::time::Duration;

use serde_json::Value;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::oneshot;

use crate::process::redact;

/// Long work is normal; the person stops it sooner with Stop.
pub const RUN_LIMIT: Duration = Duration::from_secs(30 * 60);

/// How long a person has to finish signing in on the provider's page.
pub const SIGN_IN_LIMIT: Duration = Duration::from_secs(10 * 60);

/// One short line: the first sentence, cut at `max` characters.
pub fn short(text: &str, max: usize) -> String {
    let first = text
        .split(". ")
        .next()
        .unwrap_or(text)
        .trim()
        .trim_end_matches('.');
    match first.char_indices().nth(max) {
        Some((cut, _)) => format!("{}...", first[..cut].trim_end()),
        None => first.to_owned(),
    }
}

/// `None` leaves the runtime default.
#[derive(Debug, Default)]
pub struct TurnOptions {
    pub model: Option<String>,
    pub effort: Option<String>,
    /// The provider's own session to continue. `None` starts a new one.
    pub resume: Option<String>,
    /// Let the provider change files itself. Off unless the person turned it on.
    pub edits: bool,
    /// The person trusts this folder: load their own setup and ask before actions.
    pub trusted: bool,
    /// How often a trusted turn asks.
    pub policy: Policy,
    /// Where a trusted turn asks. Without it every request is refused.
    pub approve: Option<UnboundedSender<Ask>>,
}

/// How often a trusted turn asks, as the person chose for the folder.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Policy {
    /// Before anything that changes something.
    #[default]
    Ask,
    /// Changes inside the folder run. The rest asks.
    WhenNeeded,
    /// Nothing asks and nothing is sandboxed.
    Never,
}

impl Policy {
    /// The level saved for a folder. Zero and unknown levels are not trusted.
    pub fn from_level(level: u8) -> Option<Self> {
        match level {
            1 => Some(Self::Ask),
            2 => Some(Self::WhenNeeded),
            3 => Some(Self::Never),
            _ => None,
        }
    }
}

/// Starts a step that holds the provider's own words, shown as written.
pub const NOTE: &str = "» ";

/// One action a provider wants to take. A dropped reply means no.
#[derive(Debug)]
pub struct Ask {
    pub action: String,
    /// Whether the same text later means the same action, so it may be saved as a rule.
    pub rememberable: bool,
    /// The provider's own words for why it asks.
    pub reason: Option<String>,
    pub reply: oneshot::Sender<bool>,
}

pub(crate) async fn ask(
    options: &TurnOptions,
    action: String,
    rememberable: bool,
    reason: Option<&str>,
) -> bool {
    if options.trusted && options.policy == Policy::Never {
        return true;
    }
    let Some(approve) = &options.approve else {
        return false;
    };
    let (reply, answer) = oneshot::channel();
    let ask = Ask {
        action,
        rememberable,
        reason: reason.map(redact).filter(|reason| !reason.is_empty()),
        reply,
    };
    approve.send(ask).is_ok() && answer.await.unwrap_or(false)
}

/// What a running turn reports as it goes.
pub enum Update<'a> {
    Text(&'a str),
    /// One plain line about a file read, a search or a command.
    Step(&'a str),
    /// The provider's own task list, each entry `{"step", "status"}` with status
    /// "pending", "inProgress" or "completed".
    Plan(&'a Value),
    CommandResult {
        status: &'a str,
        exit_code: Option<i32>,
    },
    /// What the thread's context holds now, and its window, in tokens.
    Usage {
        used: u64,
        max: u64,
    },
}

/// A step line is agent output: one line, bounded, without anything naming a credential.
pub(crate) fn step(verb: &str, subject: &str) -> Option<String> {
    let line = redact(subject.lines().next().unwrap_or_default());
    let line: String = line.chars().filter(|c| !c.is_control()).take(160).collect();
    (!line.is_empty()).then(|| format!("{verb} {line}"))
}
