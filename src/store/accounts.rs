//! What each account may do: its order, its group, and the folders and models it is limited to.
use super::*;

/// Empty `projects` or `models` means no limit. A higher `priority` sorts first.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Rules {
    pub priority: i64,
    pub group: String,
    pub projects: Vec<String>,
    pub models: Vec<String>,
}

impl Store {
    pub fn set_account_rules(
        &self,
        provider: &str,
        account: &str,
        rules: &Rules,
    ) -> io::Result<()> {
        self.0
            .execute(
                "INSERT OR REPLACE INTO account_rules (provider, account, priority, grp, projects, models)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    provider,
                    account,
                    rules.priority,
                    rules.group.trim(),
                    json!(rules.projects).to_string(),
                    json!(rules.models).to_string()
                ],
            )
            .map(|_| ())
            .map_err(failed)
    }

    pub fn account_rules(&self, provider: &str, account: &str) -> io::Result<Rules> {
        let saved = self
            .0
            .query_row(
                "SELECT priority, grp, projects, models FROM account_rules WHERE provider = ?1 AND account = ?2",
                [provider, account],
                |row| Ok((row.get(0)?, row.get(1)?, row.get::<_, String>(2)?, row.get::<_, String>(3)?)),
            )
            .optional()
            .map_err(failed)?;
        Ok(
            saved.map_or_else(Rules::default, |(priority, group, projects, models)| {
                Rules {
                    priority,
                    group,
                    projects: serde_json::from_str(&projects).unwrap_or_default(),
                    models: serde_json::from_str(&models).unwrap_or_default(),
                }
            }),
        )
    }

    /// Every saved account with its rules, for the accounts screen.
    pub fn all_rules(&self) -> io::Result<Vec<Value>> {
        let mut query = self
            .0
            .prepare("SELECT provider, account, priority, grp, projects, models FROM account_rules")
            .map_err(failed)?;
        let rows = query
            .query_map([], |row| {
                let list = |index| -> rusqlite::Result<Value> {
                    let text: String = row.get(index)?;
                    Ok(serde_json::from_str(&text).unwrap_or(json!([])))
                };
                Ok(json!({
                    "provider": row.get::<_, String>(0)?, "account": row.get::<_, String>(1)?,
                    "priority": row.get::<_, i64>(2)?, "group": row.get::<_, String>(3)?,
                    "projects": list(4)?, "models": list(5)?,
                }))
            })
            .map_err(failed)?;
        rows.collect::<Result<_, _>>().map_err(failed)
    }

    /// Turns one account off or on for one folder. Off keeps its chats, but refuses new runs there.
    pub fn set_account_off(
        &self,
        provider: &str,
        account: &str,
        project: &str,
        off: bool,
    ) -> io::Result<()> {
        let sql = if off {
            "INSERT OR IGNORE INTO account_off (provider, account, project) VALUES (?1, ?2, ?3)"
        } else {
            "DELETE FROM account_off WHERE provider = ?1 AND account = ?2 AND project = ?3"
        };
        self.0
            .execute(sql, [provider, account, project])
            .map(|_| ())
            .map_err(failed)
    }

    /// The accounts turned off in one folder.
    pub fn accounts_off(&self, project: &str) -> io::Result<Vec<Value>> {
        let mut query = self
            .0
            .prepare(
                "SELECT provider, account FROM account_off WHERE project = ?1 ORDER BY provider, account",
            )
            .map_err(failed)?;
        let rows = query
            .query_map([project], |row| {
                Ok(json!({"provider": row.get::<_, String>(0)?, "account": row.get::<_, String>(1)?}))
            })
            .map_err(failed)?;
        rows.collect::<Result<_, _>>().map_err(failed)
    }

    /// Refuses a run the account is not allowed to make. An empty `model` is the provider's own
    /// default, so only a named model is checked.
    pub fn check_allowed(
        &self,
        provider: &str,
        account: &str,
        project: &str,
        model: &str,
    ) -> io::Result<()> {
        let off: bool = self
            .0
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM account_off WHERE provider = ?1 AND account = ?2 AND project = ?3)",
                [provider, account, project],
                |row| row.get(0),
            )
            .map_err(failed)?;
        if off {
            return Err(io::Error::other(format!(
                "The account {account} is turned off in this folder. Turn it on in the Setup tab."
            )));
        }
        let rules = self.account_rules(provider, account)?;
        if !rules.projects.is_empty() && !rules.projects.iter().any(|path| path == project) {
            return Err(io::Error::other(format!(
                "The account {account} is not allowed in this folder. Change its limits on the Accounts page."
            )));
        }
        if !model.is_empty()
            && !rules.models.is_empty()
            && !rules.models.iter().any(|name| name == model)
        {
            return Err(io::Error::other(format!(
                "The account {account} is not allowed to use {model}. Change its limits on the Accounts page."
            )));
        }
        Ok(())
    }
}
