//! Branch and tag names from the screen. Each is checked before Git sees it.

use std::io::{self, ErrorKind};

use super::Repo;

fn refused() -> io::Error {
    io::Error::new(
        ErrorKind::InvalidInput,
        "That name cannot be used. Use letters, digits, dots, slashes and hyphens, and start with a letter or digit.",
    )
}

/// Git accepts `@` and `refs/heads/x` as branch names, so these extra checks are required.
fn plain(name: &str) -> io::Result<()> {
    let bad = name.is_empty()
        || name.len() > 200
        || name.starts_with('-')
        || name.starts_with("refs/")
        || name.starts_with('@')
        || name == "HEAD"
        || name.chars().any(char::is_control);
    if bad { Err(refused()) } else { Ok(()) }
}

impl Repo {
    pub(super) async fn branch_name(&self, name: &str) -> io::Result<()> {
        plain(name)?;
        self.run(&["check-ref-format", "--branch", name])
            .await
            .map(drop)
            .map_err(|_| refused())
    }

    pub(super) async fn tag_name(&self, name: &str) -> io::Result<()> {
        plain(name)?;
        self.run(&["check-ref-format", &format!("refs/tags/{name}")])
            .await
            .map(drop)
            .map_err(|_| refused())
    }

    /// The commit a local branch points to.
    pub(super) async fn branch_commit(&self, name: &str) -> io::Result<String> {
        self.branch_name(name).await?;
        // Windows folders ignore letter case, so a loose ref file could match `MASTER`. Git's own list does not.
        let wanted = format!("refs/heads/{name}");
        let listed = self
            .text(&["for-each-ref", "--format=%(refname)", "refs/heads/"])
            .await?;
        if !listed.lines().any(|line| line == wanted) {
            return Err(io::Error::other(format!(
                "There is no branch named {name}."
            )));
        }
        self.resolve(&wanted)
            .await
            .ok_or_else(|| io::Error::other(format!("There is no branch named {name}.")))
    }
}
