import { useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Checkpoint = { id: string; time: number; label: string };
type Change = { path: string; change: "added" | "removed" | "changed" };
type Skipped = { path: string; reason: string };

/** What restoring does to a file, told from the change made since the checkpoint. */
const EFFECT = { added: "Will be deleted", removed: "Will come back", changed: "Will go back" };

const when = (time: number) => new Date(time * 1000).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });
const count = (n: number) => `${n} ${n === 1 ? "file" : "files"}`;

export function History({ folder, name }: { folder: string; name: string }) {
  const [list, setList] = useState<Checkpoint[]>([]);
  const [open, setOpen] = useState<{ id: string; changes: Change[] }>();
  const [chosen, setChosen] = useState<string[]>([]);
  const [label, setLabel] = useState("");
  const [note, setNote] = useState("");
  const [skipped, setSkipped] = useState<Skipped[]>([]);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [gitReady, setGitReady] = useState(false);
  const dialog = useRef<HTMLDialogElement>(null);

  async function run(work: () => Promise<void>) {
    setBusy(true);
    setError("");
    try {
      await work();
    } catch (reason) {
      setError(String(reason));
    }
    setBusy(false);
  }
  const reload = async () => setList(await invoke<Checkpoint[]>("list_checkpoints", { project: folder }));
  async function openHistory() {
    if (!await invoke<boolean>("git_available")) {
      throw new Error("Install Git to use version history.");
    }
    setGitReady(true);
    await reload();
  }
  const save = () => run(async () => {
    const done = await invoke<{ skipped: Skipped[] }>("save_checkpoint", { project: folder, label });
    setLabel("");
    setNote("Saved");
    setSkipped(done.skipped);
    await reload();
  });
  const show = (id: string) => run(async () => {
    const changes = await invoke<Change[]>("compare_checkpoint", { project: folder, id });
    setOpen({ id, changes });
    setChosen(changes.map((c) => c.path));
    setNote("");
    setSkipped([]);
  });
  const restore = (id: string) => run(async () => {
    const done = await invoke<{ files: string[]; skipped: Skipped[] }>("restore_checkpoint", { project: folder, id, files: chosen });
    setOpen(undefined);
    setNote(`Restored ${count(done.files.length)}. What you had before is saved as Before restore.`);
    setSkipped(done.skipped);
    await reload();
  });

  return (
    <>
      <button type="button" className="quiet-btn" onClick={() => {
        setOpen(undefined); setNote(""); setSkipped([]); setList([]); setGitReady(false);
        dialog.current?.showModal();
        void run(openHistory);
      }}>History</button>
      <dialog ref={dialog} className="instructions history" aria-labelledby="history-title"
        onKeyDown={(event) => { if (event.key === "Escape") event.stopPropagation(); }}>
        {/* Not a <form>: this sits inside the composer's form, and forms cannot nest. */}
        <div className="body">
          <h2 id="history-title">History of {name}</h2>
          <div className="save-row">
            <input aria-label="Name for this checkpoint" placeholder="Name this checkpoint" maxLength={80} value={label}
              onChange={(event) => setLabel(event.target.value)}
              onKeyDown={(event) => { if (event.key === "Enter") { event.preventDefault(); if (gitReady && !busy) void save(); } }} />
            <button type="button" className="btn" disabled={busy || !gitReady} onClick={() => void save()}>Save now</button>
          </div>
          <p className="quiet" role="status">{busy ? "Working…" : note}</p>
          {error && <p className="error" role="alert">{error}</p>}
          {!!skipped.length && (
            <details>
              <summary>{count(skipped.length)} not covered</summary>
              <ul>{skipped.map((s) => <li key={s.path}>{s.path}<small>{s.reason}</small></li>)}</ul>
            </details>
          )}
          {!list.length && !busy && !error && <p className="quiet">Nothing saved yet. Messy Bun also saves one before it changes a file.</p>}
          <ul className="points">
            {list.map((point) => (
              <li key={point.id}>
                <span>{point.label}<small>{when(point.time)}</small></span>
                <button type="button" className="quiet-btn" disabled={busy} aria-expanded={open?.id === point.id}
                  onClick={() => (open?.id === point.id ? setOpen(undefined) : void show(point.id))}>See changes</button>
                {open?.id === point.id && (
                  <div className="changes">
                    {!open.changes.length && <p className="quiet">Your files match this checkpoint.</p>}
                    {open.changes.map((c) => (
                      <label key={c.path}>
                        <input type="checkbox" checked={chosen.includes(c.path)}
                          onChange={(event) => setChosen((now) => event.target.checked ? [...now, c.path] : now.filter((p) => p !== c.path))} />
                        <span>{c.path}<small>{EFFECT[c.change]}</small></span>
                      </label>
                    ))}
                    {!!open.changes.length && (
                      <button type="button" className="btn primary" disabled={busy || !chosen.length} onClick={() => void restore(point.id)}>
                        Restore {count(chosen.length)}
                      </button>
                    )}
                  </div>
                )}
              </li>
            ))}
          </ul>
          <div className="actions">
            <button type="button" className="btn" onClick={() => dialog.current?.close()}>Close</button>
          </div>
        </div>
      </dialog>
    </>
  );
}
