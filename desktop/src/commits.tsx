import { useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { allows, BUSY, doneNote, isBusy, needs, sortConflicts } from "./commits-logic";
import type { Action, Branch, Conflict, Done, Save, State, Tag, Worktree } from "./commits-logic";
import { Asks, Confirm, count, Difference, when, type Kit } from "./commits-ui";
import { Branches } from "./commits-branches";
import { MergeBanner } from "./commits-merge";
import { SavedAside } from "./commits-aside";
import { Tags, Worktrees } from "./commits-places";
import { RecentActions } from "./commits-recent";

type File = { path: string; change: "added" | "removed" | "changed" | "conflict" };
type Status = { repository: boolean; branch: string | null; files: File[]; hooks: boolean; mergeHooks: boolean; state: State; head: string | null };
type Commit = { id: string; time: number; author: string; message: string };
type Lists = { branches: Branch[]; saves: Save[]; tags: Tag[]; worktrees: Worktree[]; place: string; actions: Action[]; conflicts: Conflict[] };

const WORD = { added: "New", removed: "Deleted", changed: "Changed", conflict: "Needs a decision" };
const EMPTY: Lists = { branches: [], saves: [], tags: [], worktrees: [], place: "", actions: [], conflicts: [] };

/** `writing` is true while a run that may change files runs in this folder. */
export function Commits({ folder, name, writing = false }: { folder: string; name: string; writing?: boolean }) {
  const [status, setStatus] = useState<Status>();
  const [log, setLog] = useState<Commit[]>([]);
  const [lists, setLists] = useState<Lists>(EMPTY);
  const [chosen, setChosen] = useState<string[]>([]);
  const [message, setMessage] = useState("");
  const [open, setOpen] = useState<{ id: string; files: File[] }>();
  const [shown, setShown] = useState<{ key: string; text: string }>();
  const [confirm, setConfirm] = useState("");
  const [ask, setAsk] = useState("");
  const [tagging, setTagging] = useState({ name: "", text: "" });
  const [from, setFrom] = useState("");
  const [note, setNote] = useState("");
  const [said, setSaid] = useState("");
  const [error, setError] = useState("");
  const [refused, setRefused] = useState(false);
  const [busy, setBusy] = useState(false);
  const dialog = useRef<HTMLDialogElement>(null);
  const locked = writing || refused;

  async function run(work: () => Promise<void>) {
    setBusy(true);
    setError("");
    setNote("");
    setSaid("");
    try {
      await work();
    } catch (reason) {
      const text = String(reason);
      if (isBusy(text)) setRefused(true);
      setError(text);
    }
    setBusy(false);
  }
  async function reload() {
    const now = await invoke<Status>("git_status", { project: folder });
    setStatus(now);
    setChosen(now.files.filter((f) => f.change !== "conflict").map((f) => f.path));
    setLog(await invoke<Commit[]>("git_log", { project: folder }));
    setShown(undefined);
    setConfirm("");
    setAsk("");
    const can = allows(now.state);
    if (!can.decide) setFrom("");
    const project = { project: folder };
    const [branches, saves, tags, trees, actions, conflicts] = await Promise.all([
      can.branches ? invoke<Branch[]>("git_branches", project) : [],
      can.everything ? invoke<Save[]>("git_stashes", project) : [],
      can.everything ? invoke<Tag[]>("git_tags", project) : [],
      can.everything ? invoke<{ worktrees: Worktree[]; place: string }>("git_worktrees", project) : { worktrees: [], place: "" },
      can.recent ? invoke<Action[]>("git_actions", project) : [],
      can.decide ? invoke<Conflict[]>("git_conflicts", project) : [],
    ]);
    setLists({ branches, saves, tags, worktrees: trees.worktrees, place: trees.place, actions, conflicts: sortConflicts(conflicts) });
  }
  const act: Kit["act"] = (command, args, words) => run(async () => {
    const done = await invoke<Done>(command, { project: folder, ...args });
    if (typeof done?.said === "string") setSaid(done.said);
    const what = words(done);
    await reload();
    setRefused(false);
    setNote(doneNote(what, done));
  });
  const start = () => run(async () => {
    await invoke("git_init", { project: folder });
    await reload();
  });
  const commit = () => run(async () => {
    await invoke("git_commit", { project: folder, message, files: chosen });
    setMessage("");
    await reload();
    setNote(`Committed ${count(chosen.length)}`);
  });
  const saveAside = () => void act("git_stash_save", { text: message.trim() }, () => {
    setMessage("");
    return "Your changes are saved aside and your folder is clean.";
  });
  const see = (id: string | null, file: string) => {
    const key = `${id} ${file}`;
    if (shown?.key === key) return setShown(undefined);
    void run(async () => setShown({ key, text: await invoke<string>("git_diff", { project: folder, id, file }) }));
  };
  const openCommit = (id: string) => {
    setShown(undefined);
    setConfirm("");
    setAsk("");
    setTagging({ name: "", text: "" });
    if (open?.id === id) return setOpen(undefined);
    void run(async () => setOpen({ id, files: await invoke<File[]>("git_files", { project: folder, id }) }));
  };
  const putBack = (id: string, file: string) => run(async () => {
    await invoke("git_put_back", { project: folder, id, file });
    await reload();
    setNote(`${file} was put back. What you had before is in History.`);
  });
  const addTag = (id: string) => void act("git_tag_create", { name: tagging.name.trim(), commit: id, text: tagging.text.trim() || null }, () => {
    const made = tagging.name.trim();
    setTagging({ name: "", text: "" });
    return `Added tag ${made}.`;
  });

  const seeButton = (id: string | null, file: string) => (
    <button type="button" className="quiet-btn" disabled={busy} aria-expanded={shown?.key === `${id} ${file}`}
      aria-label={`See the change in ${file}`} onClick={() => see(id, file)}>See</button>
  );
  const kit: Kit = {
    busy, locked, ask, setAsk, act,
    see: (path) => (
      <>
        {seeButton(null, path)}
        {shown?.key === `null ${path}` && <Difference text={shown.text} />}
      </>
    ),
  };
  const state = status?.state ?? "ready";
  const can = allows(state);
  const off = busy || locked;

  return (
    <>
      <button type="button" className="quiet-btn" onClick={() => {
        setStatus(undefined); setLog([]); setLists(EMPTY); setOpen(undefined); setShown(undefined); setAsk(""); setRefused(false);
        dialog.current?.showModal();
        void run(reload);
      }}>Commits</button>
      <dialog ref={dialog} className="instructions history commits" aria-labelledby="commits-title"
        onKeyDown={(event) => { if (event.key === "Escape") event.stopPropagation(); }}>
        {/* Not a <form>: this sits inside the composer's form, and forms cannot nest. */}
        <div className="body">
          <h2 id="commits-title">Commits in {name}</h2>
          <p className="quiet" role="status">{busy ? "Working…" : note}</p>
          {said && <pre className="git-said" aria-label="What Git said">{said}</pre>}
          {locked && (
            <div className="git-busy" role="alert">
              <p>{BUSY}</p>
              {!writing && <button type="button" className="quiet-btn" disabled={busy} onClick={() => { setRefused(false); setError(""); }}>Try again</button>}
            </div>
          )}
          {error && !isBusy(error) && <p className="error" role="alert">{error}</p>}
          {status && !status.repository && (
            <>
              <p>Git is not tracking this folder yet. Starting adds a hidden .git folder. Your files stay as they are.</p>
              <button type="button" className="btn primary" disabled={busy} onClick={() => void start()}>Start tracking</button>
            </>
          )}
          {status?.repository && state === "other" && (
            <p>Git is in the middle of another operation here, such as a rebase. Finish it in another Git program, then open Commits again.</p>
          )}
          {status?.repository && state !== "other" && (
            <>
              <Branches kit={kit} state={state} branch={status.branch} branches={lists.branches} mergeHooks={status.mergeHooks}
                onMergeStopped={setFrom} />
              {can.decide && (
                <MergeBanner kit={kit} state={state} branch={status.branch} from={from} conflicts={lists.conflicts} mergeHooks={status.mergeHooks} />
              )}
              <h3>Not committed yet {status.branch && <small>on {status.branch}</small>}</h3>
              {!status.files.length && <p className="quiet">Everything is committed.</p>}
              {!!status.files.length && (
                <>
                  <ul className="points">
                    {status.files.map((file) => (
                      <li key={file.path}>
                        <label>
                          <input type="checkbox" disabled={file.change === "conflict"} checked={chosen.includes(file.path)}
                            onChange={(event) => setChosen((now) => event.target.checked ? [...now, file.path] : now.filter((p) => p !== file.path))} />
                          <span>{file.path}<small>{WORD[file.change]}</small></span>
                        </label>
                        {seeButton(null, file.path)}
                        {shown?.key === `null ${file.path}` && <Difference text={shown.text} />}
                      </li>
                    ))}
                  </ul>
                  {can.commit && (
                    <div className="save-row">
                      <input aria-label="What changed" placeholder="What changed" maxLength={200} value={message}
                        onChange={(event) => setMessage(event.target.value)}
                        onKeyDown={(event) => { if (event.key === "Enter") { event.preventDefault(); if (!off && message.trim() && chosen.length) void commit(); } }} />
                      <button type="button" className="btn primary" disabled={off || !message.trim() || !chosen.length} onClick={() => void commit()}>
                        Commit {count(chosen.length)}
                      </button>
                      {can.everything && (
                        <button type="button" className="btn" disabled={off} aria-label="Save all changes aside" onClick={saveAside}>Save aside</button>
                      )}
                    </div>
                  )}
                  {can.commit && status.hooks && <p className="quiet">This project runs its own checks when you commit.</p>}
                  {can.everything && <p className="quiet">Save aside keeps every change, new files too. What you wrote above becomes its name.</p>}
                </>
              )}
              {!!log.length && <h3>Earlier commits</h3>}
              <ul className="points">
                {log.map((entry, at) => {
                  const last = at === 0 && log.length > 1 && entry.id === status.head;
                  return (
                    <li key={entry.id}>
                      <span>{entry.message}<small>{entry.author}, {when(entry.time)}</small></span>
                      <button type="button" className="quiet-btn" disabled={busy} aria-expanded={open?.id === entry.id}
                        aria-label={`See files and actions for ${entry.message}`}
                        onClick={() => openCommit(entry.id)}>See files</button>
                      {open?.id === entry.id && (
                        <div className="changes">
                          {can.everything && !ask.endsWith(` ${entry.id}`) && (
                            <div className="git-acts">
                              {last && <Asks kit={kit} id={`undo ${entry.id}`} label="Undo this commit" name="Undo this commit" />}
                              {!last && <Asks kit={kit} id={`back ${entry.id}`} label="Go back here" name="Go back to this commit" />}
                              <Asks kit={kit} id={`revert ${entry.id}`} label="Revert" name="Revert this commit" />
                              <button type="button" className="quiet-btn" disabled={off} onClick={() => setAsk(`tagging ${entry.id}`)}>Add a tag</button>
                            </div>
                          )}
                          {ask === `undo ${entry.id}` && (
                            <Confirm kit={kit} say="The commit goes away. Its changes stay in your folder, ready to commit." action="Undo this commit"
                              onYes={() => void act("git_undo_commit", {}, () => "The last commit is undone. Its changes are in your folder.")} />
                          )}
                          {ask === `back ${entry.id}` && (
                            <Confirm kit={kit} say="Your branch moves back to this commit. Later commits stay in Recent actions." action="Go back here"
                              onYes={() => void act("git_go_back", { commit: entry.id }, () => "Your branch is back at this commit.")} />
                          )}
                          {ask === `revert ${entry.id}` && (
                            <Confirm kit={kit} say="A new commit undoes the changes of this one." action="Revert"
                              onYes={() => void act("git_revert", { commit: entry.id }, (done) => done.state === "reverting"
                                ? `The revert stopped. ${needs(Array.isArray(done.conflicts) ? done.conflicts.length : 0)}`
                                : "A new commit undid the changes of that commit.")} />
                          )}
                          {ask === `tagging ${entry.id}` && (
                            <div className="git-form">
                              <input aria-label="Tag name" placeholder="Tag name" maxLength={200} autoFocus value={tagging.name}
                                onChange={(event) => setTagging({ ...tagging, name: event.target.value })}
                                onKeyDown={(event) => { if (event.key === "Enter") { event.preventDefault(); if (!off && tagging.name.trim()) addTag(entry.id); } }} />
                              <input aria-label="Tag note, optional" placeholder="Note, optional" maxLength={500} value={tagging.text}
                                onChange={(event) => setTagging({ ...tagging, text: event.target.value })} />
                              <button type="button" className="btn" disabled={off || !tagging.name.trim()} onClick={() => addTag(entry.id)}>Add tag</button>
                              <button type="button" className="quiet-btn" onClick={() => setAsk("")}>Not now</button>
                            </div>
                          )}
                          {open.files.map((file) => (
                            <div key={file.path} className="file">
                              <span>{file.path}<small>{WORD[file.change]}</small></span>
                              {seeButton(entry.id, file.path)}
                              {file.change !== "removed" && confirm !== file.path && (
                                <button type="button" className="quiet-btn" disabled={off} onClick={() => setConfirm(file.path)}>Put back</button>
                              )}
                              {confirm === file.path && (
                                <p className="confirm-remove" role="alert">
                                  <span className="ask">This replaces the file in your folder with the version from this commit.</span>
                                  <button type="button" className="btn primary" disabled={off} onClick={() => void putBack(entry.id, file.path)}>Put it back</button>
                                  <button type="button" className="quiet-btn" onClick={() => setConfirm("")}>Not now</button>
                                </p>
                              )}
                              {shown?.key === `${entry.id} ${file.path}` && <Difference text={shown.text} />}
                            </div>
                          ))}
                        </div>
                      )}
                    </li>
                  );
                })}
              </ul>
              {can.everything && <SavedAside kit={kit} saves={lists.saves} />}
              {can.everything && <Tags kit={kit} tags={lists.tags} />}
              {can.everything && <Worktrees kit={kit} worktrees={lists.worktrees} place={lists.place} branches={lists.branches} />}
              {can.recent && <RecentActions kit={kit} actions={lists.actions} />}
            </>
          )}
          <div className="actions">
            <button type="button" className="btn" onClick={() => dialog.current?.close()}>Close</button>
          </div>
        </div>
      </dialog>
    </>
  );
}
