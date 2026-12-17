use crate::*;

#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub(crate) async fn run_task(
    app: AppHandle,
    runs: State<'_, Runs>,
    db: State<'_, Db>,
    id: String,
    chat: String,
    question: String,
    provider: String,
    account: String,
    model: Option<String>,
    effort: Option<String>,
    project: String,
    prompt: String,
    edits: bool,
    on_output: Channel<String>,
    on_step: Channel<String>,
    on_plan: Channel<Value>,
    on_ask: Channel<Value>,
    // The checkpoints around the run: `{"restore": id}` before it and `{"restoreEnd": id}` after it.
    on_saved: Channel<Value>,
    approvals: State<'_, Approvals>,
) -> Result<String, String> {
    let (provider, home) = profile(&app, &provider, &account)?;
    let policy = Policy::from_level(db.lock()?.trust_level(&project).map_err(text)?);
    let trusted = policy.is_some();
    // Trust covers file changes, and asks for them.
    let edits = edits && !trusted;
    if edits && !matches!(provider, Provider::Claude) {
        return Err("Only Claude Code can change files itself for now.".to_owned());
    }
    let mut options = options(model, effort)?;
    db.lock()?
        .check_allowed(
            provider.name(),
            &account,
            &project,
            options.model.as_deref().unwrap_or_default(),
        )
        .map_err(text)?;
    options.edits = edits;
    options.trusted = trusted;
    options.policy = policy.unwrap_or_default();
    let (approve, mut asked) = mpsc::unbounded_channel::<Ask>();
    options.approve = Some(approve);
    let path = Path::new(&project)
        .canonicalize()
        .map_err(|_| "Could not open that project folder.".to_owned())?;
    if !path.is_dir() {
        return Err("Select a project folder.".to_owned());
    }
    let request = NewRun {
        id: &id,
        chat: &chat,
        provider: provider.name(),
        account: &account,
        model: options.model.as_deref().unwrap_or_default(),
        effort: options.effort.as_deref().unwrap_or_default(),
        project: &project,
        prompt: &question,
        may_write: edits || trusted,
    };
    let (instructions, continuation) = {
        let store = db.lock()?;
        let continuation = store.continuation(&request).map_err(text)?;
        store.open_project(&project).map_err(text)?;
        let instructions = store.project_context(&project).map_err(text)?;
        // Record intent before launch, so a crash leaves evidence.
        store.begin(&request).map_err(text)?;
        (instructions, continuation)
    };
    options.resume = continuation.session;
    let instructions = if instructions.is_empty() {
        String::new()
    } else {
        format!("{instructions}\n\n")
    };
    let prompt = if continuation.context.is_empty() {
        format!("{instructions}{prompt}")
    } else {
        format!("{instructions}{}\n\n{prompt}", continuation.context)
    };
    let (cancel, cancelled) = oneshot::channel();
    runs.0
        .lock()
        .map_err(|_| "Run state is unavailable.")?
        .insert(id.clone(), cancel);
    let mut output = String::new();
    let mut written = Instant::now();
    let mut steps = Vec::new();
    let forward = |update: Update<'_>| match update {
        Update::Text(delta) => {
            let _ = on_output.send(delta.to_owned());
            output.push_str(delta);
            if written.elapsed() > Duration::from_secs(1) {
                written = Instant::now();
                // A missed partial save is repaired by the next one or by the final write.
                let _ = db
                    .lock()
                    .and_then(|store| store.output(&id, &output).map_err(text));
            }
        }
        Update::Step(line) => {
            if steps.len() < 200 {
                let _ = on_step.send(line.to_owned());
                steps.push(line.to_owned());
                let _ = db
                    .lock()
                    .and_then(|store| store.steps(&id, &steps).map_err(text));
            }
        }
        Update::Plan(plan) => {
            let _ = on_plan.send(plan.clone());
        }
        Update::Usage { used, max } => {
            let _ = db.lock().and_then(|store| {
                store
                    .set_usage(&chat, provider.name(), &account, used, max)
                    .map_err(text)
            });
        }
        Update::CommandResult { status, exit_code } => {
            let _ = db.lock().and_then(|store| {
                store
                    .record_evidence(
                        &id,
                        &project,
                        ExecutionEvidence::NativeCommand { status, exit_code },
                    )
                    .map_err(text)
            });
        }
    };
    // Set once the folder has been saved, so what changed can be listed afterwards.
    let mut before = None;
    let run = async {
        if edits || trusted {
            // Nothing may change unless the folder could be saved first.
            let history = app.state::<History>();
            let _turn = history.0.lock().await;
            let saved = checkpoints(&app, &project)
                .await
                .map_err(std::io::Error::other)?
                .save("Before a provider changes files")
                .await?;
            let _ = on_saved.send(serde_json::json!({ "restore": saved.id }));
            // Kept with the run, so its changes can be reviewed after a restart.
            let _ = db
                .lock()
                .and_then(|store| store.set_restore(&id, &saved.id).map_err(text));
            before = Some(saved.id);
        }
        match provider {
            Provider::Codex => {
                let executable = discovery::find(Tool::Codex)?;
                codex::inspect(
                    &executable,
                    &path,
                    home.as_deref(),
                    &options,
                    &prompt,
                    forward,
                )
                .await
            }
            Provider::Claude => {
                let executable = discovery::find(Tool::Claude)?;
                claude::inspect(
                    &executable,
                    &path,
                    home.as_deref(),
                    &options,
                    &prompt,
                    forward,
                )
                .await
            }
        }
    };
    let mut decided = Vec::new();
    let asking = async {
        let mut count = 0;
        while let Some(ask) = asked.recv().await {
            let name = provider.name();
            let saved = ask.rememberable
                && db
                    .lock()
                    .and_then(|store| store.allowed(&project, name, &ask.action).map_err(text))
                    .unwrap_or(false);
            let (allow, label) = if saved {
                (true, "Allowed by your saved rule")
            } else {
                count += 1;
                let question = format!("{id}-{count}");
                let (answer, answered) = oneshot::channel();
                let shown = approvals.0.lock().is_ok_and(|mut waiting| {
                    waiting.insert(question.clone(), (id.clone(), answer));
                    on_ask
                        .send(json!({"id": question, "run": id, "action": ask.action,
                            "rememberable": ask.rememberable, "reason": ask.reason}))
                        .is_ok()
                });
                let verdict = match answered.await {
                    Ok(verdict) if shown => verdict,
                    _ => Verdict {
                        allow: false,
                        always: false,
                    },
                };
                if verdict.allow && verdict.always && ask.rememberable {
                    // A rule that could not be saved only means the app asks again.
                    let _ = db
                        .lock()
                        .and_then(|store| store.allow(&project, name, &ask.action).map_err(text));
                }
                match verdict.allow {
                    true => (true, "You allowed"),
                    false => (false, "You denied"),
                }
            };
            let what = ask.action.lines().take(2).collect::<Vec<_>>().join(" ");
            let line = format!("{label} {}", what.chars().take(200).collect::<String>());
            let _ = on_step.send(line.clone());
            decided.push(line);
            let _ = ask.reply.send(allow);
        }
        std::future::pending::<()>().await
    };
    // Dropping the run future kills the provider's whole process tree.
    let result = tokio::select! {
        result = run => result.map_err(text),
        _ = cancelled => Err("cancelled".to_owned()),
        _ = asking => Err("The approval channel closed.".to_owned()),
    };
    if let Ok(mut waiting) = approvals.0.lock() {
        waiting.retain(|_, (run, _)| *run != id);
    }
    if !decided.is_empty() {
        steps.append(&mut decided);
        db.lock()?.steps(&id, &steps).map_err(text)?;
    }
    if let Ok(mut active) = runs.0.lock() {
        active.remove(&id);
    }
    let (status, session, error) = match &result {
        Ok(session) => ("completed", session.as_str(), ""),
        Err(error) if error == "cancelled" => ("cancelled", "", ""),
        Err(error) => ("failed", "", error.as_str()),
    };
    if let Some(before) = before {
        // What the run left behind, so a later run does not show up in this run's review.
        if let Some(end) = save_end(&app, &db, &project, &id).await {
            let _ = on_saved.send(serde_json::json!({ "restoreEnd": end }));
        }
        for line in changed_since(&app, &project, &before).await {
            let _ = on_step.send(line.clone());
            steps.push(line);
        }
        db.lock()?.steps(&id, &steps).map_err(text)?;
    }
    db.lock()?
        .finish(&id, status, &output, session, error)
        .map_err(text)?;
    result
}

/// Saves the folder as the end of a run and keeps the checkpoint with the run.
pub(crate) async fn save_end(app: &AppHandle, db: &Db, project: &str, run: &str) -> Option<String> {
    let history = app.state::<History>();
    let _turn = history.0.lock().await;
    let saved = checkpoints(app, project)
        .await
        .ok()?
        .save("After a provider changed files")
        .await
        .ok()?;
    db.lock().ok()?.set_restore_end(run, &saved.id).ok()?;
    Some(saved.id)
}

/// After an undo, the review of that run compares against the folder as it is now.
#[tauri::command]
pub(crate) async fn end_review(
    app: AppHandle,
    db: State<'_, Db>,
    project: String,
    run: String,
) -> Result<Option<String>, String> {
    Ok(save_end(&app, &db, &project, &run).await)
}

/// One plain line for each file that differs from the checkpoint, whoever changed it.
pub(crate) async fn changed_since(app: &AppHandle, project: &str, id: &str) -> Vec<String> {
    const SHOWN: usize = 50;
    let history = app.state::<History>();
    let _turn = history.0.lock().await;
    let changes = match checkpoints(app, project).await {
        Ok(folder) => folder.compare(id).await.map_err(text),
        Err(error) => Err(error),
    };
    let Ok(changes) = changes else {
        return vec!["Changed files could not be listed. Open History to check.".to_owned()];
    };
    let mut lines: Vec<String> = changes
        .iter()
        .take(SHOWN)
        .map(|change| {
            let verb = match change["change"].as_str() {
                Some("added") => "Added",
                Some("removed") => "Removed",
                _ => "Changed",
            };
            let path = change["path"].as_str().unwrap_or_default();
            format!("{verb} {}", path.replace(char::is_control, ""))
        })
        .collect();
    if changes.len() > SHOWN {
        lines.push(format!(
            "Changed {} more files. Open History to see them.",
            changes.len() - SHOWN
        ));
    }
    lines
}

#[tauri::command]
pub(crate) fn answer_approval(
    approvals: State<'_, Approvals>,
    id: String,
    allow: bool,
    always: bool,
) -> Result<(), String> {
    let (_, answer) = approvals
        .0
        .lock()
        .map_err(|_| "Approval state is unavailable.".to_owned())?
        .remove(&id)
        .ok_or_else(|| "That question is no longer open.".to_owned())?;
    let _ = answer.send(Verdict { allow, always });
    Ok(())
}

#[tauri::command]
pub(crate) fn cancel_task(runs: State<'_, Runs>, id: String) {
    if let Some(cancel) = runs.0.lock().ok().and_then(|mut active| active.remove(&id)) {
        let _ = cancel.send(());
    }
}
