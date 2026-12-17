//! Folders the person opened: instructions, trust and saved rules.
use super::*;

impl Store {
    /// Remembers a folder the person opened. Its instructions are kept.
    pub fn open_project(&self, path: &str) -> io::Result<()> {
        self.0
            .execute(
                "INSERT INTO projects (path, opened) VALUES (?1, ?2) \
                 ON CONFLICT (path) DO UPDATE SET opened = ?2",
                params![path, now()],
            )
            .map(|_| ())
            .map_err(failed)
    }

    /// Deletes everything saved for a folder: its chats, their evidence, command
    /// records, instructions and notes. Refused while a chat there is working.
    pub fn delete_project_data(&self, path: &str) -> io::Result<()> {
        let working: bool = self
            .0
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM runs WHERE project = ?1 AND status = 'running')",
                [path],
                |row| row.get(0),
            )
            .map_err(failed)?;
        if working {
            return Err(io::Error::other(
                "A chat in this folder is still working. Stop it first.",
            ));
        }
        let change = self.0.unchecked_transaction().map_err(failed)?;
        for table in ["runs", "command_requests", "approval_rules"] {
            change
                .execute(&format!("DELETE FROM {table} WHERE project = ?1"), [path])
                .map_err(failed)?;
        }
        change
            .execute("DELETE FROM projects WHERE path = ?1", [path])
            .map_err(failed)?;
        change.commit().map_err(failed)
    }

    /// Last opened first.
    pub fn projects(&self) -> io::Result<Vec<Value>> {
        let mut query = self
            .0
            .prepare(
                "SELECT path, instructions, trusted FROM projects ORDER BY opened DESC, rowid DESC",
            )
            .map_err(failed)?;
        let rows = query
            .query_map([], |row| {
                Ok(json!({
                    "path": row.get::<_, String>(0)?,
                    "instructions": row.get::<_, String>(1)?,
                    "trusted": row.get::<_, u8>(2)?,
                }))
            })
            .map_err(failed)?;
        rows.collect::<Result<_, _>>().map_err(failed)
    }

    pub fn instructions(&self, path: &str) -> io::Result<String> {
        self.0
            .query_row(
                "SELECT instructions FROM projects WHERE path = ?1",
                [path],
                |row| row.get(0),
            )
            .optional()
            .map(Option::unwrap_or_default)
            .map_err(failed)
    }

    /// Keep explicitly confirmed notes distinct from ordinary project instructions.
    pub fn project_context(&self, path: &str) -> io::Result<String> {
        let instructions = self.instructions(path)?;
        let mut ordinary = Vec::new();
        let mut decisions = Vec::new();
        let mut unresolved = Vec::new();
        for line in instructions.lines() {
            if let Some(value) = line.strip_prefix("Decision: ") {
                decisions.push(value);
            } else if let Some(value) = line.strip_prefix("Open requirement: ") {
                unresolved.push(value);
            } else {
                ordinary.push(line);
            }
        }
        let mut sections = Vec::new();
        if !ordinary.join("\n").trim().is_empty() {
            sections.push(format!(
                "Instructions for this project:\n{}",
                ordinary.join("\n")
            ));
        }
        for (heading, notes) in [
            ("Confirmed project decisions", decisions),
            ("Unresolved project requirements", unresolved),
        ] {
            let excerpt = context_excerpt(&notes.join("\n"), 2000);
            if !excerpt.is_empty() {
                sections.push(format!("{heading}:\n{excerpt}"));
            }
        }
        Ok(sections.join("\n\n"))
    }

    /// Trust lets providers load the person's own setup in this folder. Removing it also
    /// forgets the saved approvals.
    /// Level zero is not trusted. Higher levels ask less often.
    pub fn set_trust(&self, path: &str, level: u8) -> io::Result<()> {
        if level > 3 {
            return Err(io::Error::other("That permission level does not exist."));
        }
        self.open_project(path)?;
        self.0
            .execute(
                "UPDATE projects SET trusted = ?2 WHERE path = ?1",
                params![path, level],
            )
            .map_err(failed)?;
        if level == 0 {
            self.0
                .execute("DELETE FROM approval_rules WHERE project = ?1", [path])
                .map_err(failed)?;
        }
        Ok(())
    }

    pub fn trust_level(&self, path: &str) -> io::Result<u8> {
        self.0
            .query_row(
                "SELECT trusted FROM projects WHERE path = ?1",
                [path],
                |row| row.get(0),
            )
            .optional()
            .map(Option::unwrap_or_default)
            .map_err(failed)
    }

    /// Exact text only: any change in the action asks again.
    pub fn allowed(&self, project: &str, provider: &str, action: &str) -> io::Result<bool> {
        self.0
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM approval_rules
                 WHERE project = ?1 AND provider = ?2 AND action = ?3)",
                [project, provider, action],
                |row| row.get(0),
            )
            .map_err(failed)
    }

    pub fn allow(&self, project: &str, provider: &str, action: &str) -> io::Result<()> {
        self.0
            .execute(
                "INSERT OR IGNORE INTO approval_rules (project, provider, action) VALUES (?1, ?2, ?3)",
                [project, provider, action],
            )
            .map(|_| ())
            .map_err(failed)
    }

    pub fn rules(&self, project: &str) -> io::Result<Vec<Value>> {
        let mut query = self
            .0
            .prepare(
                "SELECT provider, action FROM approval_rules WHERE project = ?1
                 ORDER BY provider, action",
            )
            .map_err(failed)?;
        let rows = query
            .query_map([project], |row| {
                Ok(json!({"provider": row.get::<_, String>(0)?, "action": row.get::<_, String>(1)?}))
            })
            .map_err(failed)?;
        rows.collect::<Result<_, _>>().map_err(failed)
    }

    pub fn forget(&self, project: &str, provider: &str, action: &str) -> io::Result<()> {
        self.0
            .execute(
                "DELETE FROM approval_rules WHERE project = ?1 AND provider = ?2 AND action = ?3",
                [project, provider, action],
            )
            .map(|_| ())
            .map_err(failed)
    }

    pub fn set_instructions(&self, path: &str, instructions: &str) -> io::Result<()> {
        if instructions.len() > MAX_INSTRUCTIONS {
            return Err(io::Error::other("Those instructions are too long."));
        }
        self.open_project(path)?;
        self.0
            .execute(
                "UPDATE projects SET instructions = ?2 WHERE path = ?1",
                [path, instructions.trim()],
            )
            .map(|_| ())
            .map_err(failed)
    }
}
