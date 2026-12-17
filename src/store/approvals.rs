//! Approvals for commands and the evidence that a command ran.
use super::*;

impl Store {
    /// Store the exact requested invocation. Only the current run can spend the approval.
    pub fn request_project_command(&self, command: &ProjectCommand<'_>) -> io::Result<Value> {
        let (root, program, cwd) = Self::resolve_command(command)?;
        if command.argv.len() > 64
            || command.argv.iter().any(|arg| {
                arg.len() > 4096
                    || arg.chars().any(char::is_control)
                    || (!arg.is_empty() && crate::process::redact(arg) != arg.as_str())
            })
        {
            return Err(io::Error::other(
                "The requested command is outside its project scope.",
            ));
        }
        self.0
            .query_row(
                "INSERT INTO command_requests (project, program, cwd, created, argv, run_id, project_root)
             SELECT project, ?3, ?4, ?5, ?6, id, ?7 FROM runs
             WHERE id = ?1 AND project = ?2 AND status = 'running' RETURNING *",
                params![
                    command.run,
                    command.project,
                    program,
                    cwd,
                    now(),
                    json!(command.argv).to_string(),
                    root,
                ],
                command_request,
            )
            .optional()
            .map_err(failed)?
            .ok_or_else(|| io::Error::other("No active run owns this command."))
    }

    /// Match the stored executable, argv and working directory exactly, even when denying.
    pub fn decide_project_command(
        &self,
        id: &str,
        command: &ProjectCommand<'_>,
        approve: bool,
    ) -> io::Result<()> {
        let (root, program, cwd) = Self::resolve_command(command)?;
        let state = if approve { "running" } else { "denied" };
        let count = self
            .0
            .execute(
                "UPDATE command_requests SET status = ?2, decided = ?3,
             ended = CASE WHEN ?2 = 'denied' THEN ?3 END
             WHERE id = ?1 AND status = 'pending' AND run_id = ?4 AND project = ?5
             AND program = ?6 AND cwd = ?7 AND argv = ?8 AND project_root = ?9
             AND EXISTS(SELECT 1 FROM runs WHERE id = ?4 AND status = 'running')",
                params![
                    id,
                    state,
                    now(),
                    command.run,
                    command.project,
                    program,
                    cwd,
                    json!(command.argv).to_string(),
                    root,
                ],
            )
            .map_err(failed)?;
        if count != 1 {
            return Err(io::Error::other(
                "The command approval does not match an active request.",
            ));
        }
        Ok(())
    }
    pub fn record_evidence(
        &self,
        run: &str,
        project: &str,
        evidence: ExecutionEvidence<'_>,
    ) -> io::Result<()> {
        let (kind, subject, outcome, exit) = match evidence {
            ExecutionEvidence::FileKept(path) => ("file", path, "kept", None),
            ExecutionEvidence::FileRestored(path) => ("file", path, "restored", None),
            ExecutionEvidence::NativeCommand { status, exit_code } => {
                let outcome = match status {
                    "completed" => "completed",
                    "failed" => "failed",
                    "declined" => "declined",
                    _ => return Ok(()),
                };
                ("command", "Provider command", outcome, exit_code)
            }
        };
        let count = self
            .0
            .execute(
                "INSERT INTO execution_evidence (run_id, kind, subject, outcome, exit_code)
             SELECT id, ?3, ?4, ?5, ?6 FROM runs WHERE id = ?1 AND project = ?2
             AND ?3 = CASE status WHEN 'running' THEN 'command' WHEN 'completed' THEN 'file' END",
                params![
                    run,
                    project,
                    kind,
                    context_excerpt(subject, 300),
                    outcome,
                    exit
                ],
            )
            .map_err(failed)?;
        if count != 1 {
            return Err(io::Error::other(
                "This action is not associated with an eligible run.",
            ));
        }
        Ok(())
    }

    pub fn verify_completed_run(&self, run: &str, project: &str) -> io::Result<()> {
        let eligible: bool = self.0.query_row(
            "SELECT EXISTS(SELECT 1 FROM runs WHERE id = ?1 AND project = ?2 AND status = 'completed')",
            [run, project], |row| row.get(0),
        ).map_err(failed)?;
        if !eligible {
            return Err(io::Error::other(
                "This file review belongs to another run or project.",
            ));
        }
        Ok(())
    }

    pub fn file_review(&self, run: &str, index: usize) -> io::Result<Option<Value>> {
        let decisions: String = self
            .0
            .query_row("SELECT decisions FROM runs WHERE id = ?1", [run], |row| {
                row.get(0)
            })
            .map_err(failed)?;
        let value: Value = serde_json::from_str(&decisions).map_err(io::Error::other)?;
        Ok(value.get(index.to_string()).cloned())
    }

    /// Commit the review state and its forensic receipt together after the file action.
    pub fn finish_file_review(
        &self,
        run: &str,
        project: &str,
        index: usize,
        decision: Option<Value>,
        evidence: ExecutionEvidence<'_>,
    ) -> io::Result<()> {
        let transaction = self.0.unchecked_transaction().map_err(failed)?;
        let raw: String = transaction.query_row(
            "SELECT decisions FROM runs WHERE id = ?1 AND project = ?2 AND status = 'completed'",
            [run, project], |row| row.get(0),
        ).map_err(failed)?;
        let mut decisions: serde_json::Map<String, Value> =
            serde_json::from_str(&raw).map_err(io::Error::other)?;
        let key = index.to_string();
        match decision {
            Some(value) => {
                decisions.insert(key, value);
            }
            None => {
                decisions.remove(&key);
            }
        }
        transaction
            .execute(
                "UPDATE runs SET decisions = ?2 WHERE id = ?1",
                [run, &Value::Object(decisions).to_string()],
            )
            .map_err(failed)?;
        self.record_evidence(run, project, evidence)?;
        transaction.commit().map_err(failed)
    }
    /// A command the person typed. No provider run owns it, and the stored line is what runs.
    pub fn request_person_command(&self, project: &str, line: &str) -> io::Result<Value> {
        let shell = crate::commands::shell();
        let shell = shell.to_string_lossy();
        let (root, program, cwd) = Self::resolve_command(&ProjectCommand {
            run: "",
            project,
            program: &shell,
            cwd: project,
            argv: &[],
        })?;
        if line.trim().is_empty() || line.len() > 4096 || line.chars().any(char::is_control) {
            return Err(io::Error::other("Type one command on one line."));
        }
        if crate::process::redact(line) != line.trim() {
            return Err(io::Error::other(
                "This looks like it holds a password or key, so it is not saved or run.",
            ));
        }
        self.0
            .query_row(
                "INSERT INTO command_requests (project, program, cwd, created, argv, project_root)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6) RETURNING *",
                params![
                    project,
                    program,
                    cwd,
                    now(),
                    json!(["/d", "/c", line]).to_string(),
                    root,
                ],
                command_request,
            )
            .map_err(failed)
    }

    /// Spends the one decision on a typed command and returns its folder and line.
    pub fn decide_person_command(&self, id: &str, approve: bool) -> io::Result<(String, String)> {
        let (project, root, argv): (String, String, String) = self
            .0
            .query_row(
                "SELECT project, project_root, argv FROM command_requests
                 WHERE id = ?1 AND status = 'pending' AND run_id IS NULL AND argv IS NOT NULL",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(failed)?
            .ok_or_else(|| io::Error::other("This request has already been decided or expired."))?;
        let same = Path::new(&project)
            .canonicalize()
            .is_ok_and(|now| now.to_str() == Some(root.as_str()));
        if approve && !same {
            return Err(io::Error::other(
                "The folder changed. Ask for the command again.",
            ));
        }
        let count = self
            .0
            .execute(
                "UPDATE command_requests SET status = ?2, decided = ?3,
                 ended = CASE WHEN ?2 = 'denied' THEN ?3 END
                 WHERE id = ?1 AND status = 'pending'",
                params![id, if approve { "running" } else { "denied" }, now()],
            )
            .map_err(failed)?;
        if count != 1 {
            return Err(io::Error::other(
                "This request has already been decided or expired.",
            ));
        }
        let argv: Vec<String> = serde_json::from_str(&argv).map_err(io::Error::other)?;
        let line = argv.into_iter().nth(2).unwrap_or_default();
        Ok((project, line))
    }

    pub fn request_command(&self, project: &str, program: &str, cwd: &str) -> io::Result<Value> {
        self.0.query_row(
            "INSERT INTO command_requests (project, program, cwd, created) VALUES (?1, ?2, ?3, ?4)
             RETURNING *",
            params![project, program, cwd, now()],
            command_request,
        ).map_err(failed)
    }

    pub fn command_requests(&self, project: &str) -> io::Result<Vec<Value>> {
        let mut query = self
            .0
            .prepare(
                "SELECT * FROM command_requests WHERE project = ?1 ORDER BY rowid DESC LIMIT 100",
            )
            .map_err(failed)?;
        let rows = query
            .query_map([project], command_request)
            .map_err(failed)?;
        rows.collect::<Result<_, _>>().map_err(failed)
    }

    pub fn decide_command(&self, id: &str, approve: bool) -> io::Result<(String, String)> {
        let state = if approve { "running" } else { "denied" };
        self.0
            .query_row(
                "UPDATE command_requests SET status = ?2, decided = ?3,
             ended = CASE WHEN ?2 = 'denied' THEN ?3 END
             WHERE id = ?1 AND status = 'pending' AND argv IS NULL RETURNING program, cwd",
                params![id, state, now()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(failed)?
            .ok_or_else(|| io::Error::other("This request has already been decided or expired."))
    }

    pub fn finish_command(&self, id: &str, status: &str, exit_code: Option<i32>) -> io::Result<()> {
        if !matches!(status, "completed" | "failed" | "cancelled") {
            return Err(io::Error::other("Invalid command outcome."));
        }
        let updated = self
            .0
            .execute(
                "UPDATE command_requests SET status = ?2, exit_code = ?3, ended = ?4
             WHERE id = ?1 AND status = 'running'",
                params![id, status, exit_code, now()],
            )
            .map_err(failed)?;
        if updated != 1 {
            return Err(io::Error::other("This command is no longer running."));
        }
        Ok(())
    }
}
