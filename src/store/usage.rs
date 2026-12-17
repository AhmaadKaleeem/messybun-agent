//! How big a chat is, and the summary that stands for its older turns.
use super::*;

impl Store {
    /// What a provider last said its context holds for this chat, and its window.
    pub fn set_usage(
        &self,
        chat: &str,
        provider: &str,
        account: &str,
        used: u64,
        max: u64,
    ) -> io::Result<()> {
        self.0
            .execute(
                "INSERT OR REPLACE INTO context_usage (chat, provider, account, used, max)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![chat, provider, account, used as i64, max as i64],
            )
            .map(|_| ())
            .map_err(failed)
    }

    pub fn usage(
        &self,
        chat: &str,
        provider: &str,
        account: &str,
    ) -> io::Result<Option<(u64, u64)>> {
        self.0
            .query_row(
                "SELECT used, max FROM context_usage WHERE chat = ?1 AND provider = ?2 AND account = ?3",
                params![chat, provider, account],
                |row| Ok((row.get::<_, i64>(0)? as u64, row.get::<_, i64>(1)? as u64)),
            )
            .optional()
            .map_err(failed)
    }

    /// Messy Bun's own count for a chat, in tokens (4 characters each, an estimate): all that it
    /// recorded, and what it would send to a provider that cannot resume.
    pub fn chat_size(&self, chat: &str) -> io::Result<(u64, u64)> {
        let (upto, summary) = self.summary(chat)?.unwrap_or_default();
        let mut query = self
            .0
            .prepare(
                "SELECT rowid, length(prompt), length(output), length(steps) FROM runs
                 WHERE chat = ?1 ORDER BY rowid DESC",
            )
            .map_err(failed)?;
        let rows = query
            .query_map([chat], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)? as u64,
                    row.get::<_, i64>(2)? as u64,
                    row.get::<_, i64>(3)? as u64,
                ))
            })
            .map_err(failed)?;
        let (mut all, mut handoff) = (0, summary.len() as u64);
        for (index, row) in rows.enumerate() {
            let (id, prompt, output, steps) = row.map_err(failed)?;
            all += prompt + output + steps;
            // The handoff keeps the last 8 turns after the summary, each cut to these lengths.
            if index < 8 && id > upto {
                handoff += prompt.min(800) + output.min(2000) + steps.min(500);
            }
        }
        Ok((all / 4, handoff / 4))
    }

    /// The summary of the chat so far and the last turn it covers.
    pub fn summary(&self, chat: &str) -> io::Result<Option<(i64, String)>> {
        self.0
            .query_row(
                "SELECT upto, summary FROM chat_summary WHERE chat = ?1",
                [chat],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(failed)
    }

    /// Keeps a summary that covers every turn recorded so far. The turns stay in the history.
    pub fn set_summary(&self, chat: &str, summary: &str) -> io::Result<()> {
        self.0
            .execute(
                "INSERT OR REPLACE INTO chat_summary (chat, upto, summary)
                 SELECT ?1, COALESCE(MAX(rowid), 0), ?2 FROM runs WHERE chat = ?1",
                params![chat, summary],
            )
            .map(|_| ())
            .map_err(failed)
    }

    /// The recorded turns as plain text for a summary, newest kept when it is too long.
    pub fn chat_records(&self, chat: &str, limit: usize) -> io::Result<String> {
        let mut query = self
            .0
            .prepare("SELECT provider, prompt, output, steps FROM runs WHERE chat = ?1 ORDER BY rowid DESC")
            .map_err(failed)?;
        let rows = query
            .query_map([chat], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                ))
            })
            .map_err(failed)?;
        let mut parts = Vec::new();
        let mut size = 0;
        for row in rows {
            let (provider, prompt, output, steps) = row.map_err(failed)?;
            let steps: Vec<String> = serde_json::from_str(&steps).unwrap_or_default();
            let part = format!(
                "[{provider}]\nRequest: {}\nReply: {}\nSteps: {}\n",
                context_excerpt(&prompt, 2000),
                context_excerpt(&output, 4000),
                context_excerpt(&steps.join("; "), 800)
            );
            size += part.len();
            if size > limit && !parts.is_empty() {
                break;
            }
            parts.push(part);
        }
        parts.reverse();
        Ok(parts.join("\n"))
    }
}
