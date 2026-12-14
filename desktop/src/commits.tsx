import { useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type File = { path: string; change: "added" | "removed" | "changed" | "conflict" };
type Status = { repository: boolean; branch: string | null; files: File[]; hooks: boolean };
type Commit = { id: string; time: number; author: string; message: string };

const WORD = { added: "New", removed: "Deleted", changed: "Changed", conflict: "Needs a decision" };
const when = (time: number) => new Date(time * 1000).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });
const count = (n: number) => `${n} ${n === 1 ? "file" : "files"}`;

function Difference({ text }: { text: string }) {
  if (!text) return <p className="quiet">Nothing to show for this file.</p>;
  // The lines before the first hunk are Git's own header. A new file has none.
  const all = text.split("\n");
  const first = all.findIndex((line) => line.startsWith("@@"));
  return (
    <pre className="diff">
      {all.slice(first + 1).map((line, at) => (
        <span key={at} className={line[0] === "+" ? "add" : line[0] === "-" ? "del" : undefined}>
          <i>{line.startsWith("@@") ? "" : line[0]}</i>{line.startsWith("@@") ? "…" : line.slice(1)}
        </span>
      ))}
    </pre>
  );
}

export function Commits({ folder, name }: { folder: string; name: string }) {
  const [status, setStatus] = useState<Status>();
  const [log, setLog] = useState<Commit[]>([]);
  const [chosen, setChosen] = useState<string[]>([]);
  const [message, setMessage] = useState("");
  const [open, setOpen] = useState<{ id: string; files: File[] }>();
  const [shown, setShown] = useState<{ key: string; text: string }>();
  const [confirm, setConfirm] = useState("");
  const [note, setNote] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const dialog = useRef<HTMLDialogElement>(null);

  async function run(work: () => Promise<void>) {
    setBusy(true);
    setError("");
    setNote("");
    try {
      await work();
    } catch (reason) {
      setError(String(reason));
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
  }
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
  const see = (id: string | null, file: string) => {
    const key = `${id} ${file}`;
    if (shown?.key === key) return setShown(undefined);
    void run(async () => setShown({ key, text: await invoke<string>("git_diff", { project: folder, id, file }) }));
  };
  const openCommit = (id: string) => {
    setShown(undefined);
    setConfirm("");
    if (open?.id === id) return setOpen(undefined);
    void run(async () => setOpen({ id, files: await invoke<File[]>("git_files", { project: folder, id }) }));
  };
  const putBack = (id: string, file: string) => run(async () => {
    await invoke("git_put_back", { project: folder, id, file });
    await reload();
    setNote(`${file} was put back. What you had before is in History.`);
  });

  const seeButton = (id: string | null, file: string) => (
    <button type="button" className="quiet-btn" disabled={busy} aria-expanded={shown?.key === `${id} ${file}`}
      aria-label={`See the change in ${file}`} onClick={() => see(id, file)}>See</button>
  );

  return (
    <>
      <button type="button" className="quiet-btn" onClick={() => {
        setStatus(undefined); setLog([]); setOpen(undefined); setShown(undefined);
        dialog.current?.showModal();
        void run(reload);
      }}>Commits</button>
      <dialog ref={dialog} className="instructions history commits" aria-labelledby="commits-title"
        onKeyDown={(event) => { if (event.key === "Escape") event.stopPropagation(); }}>
        {/* Not a <form>: this sits inside the composer's form, and forms cannot nest. */}
        <div className="body">
          <h2 id="commits-title">Commits in {name}</h2>
          <p className="quiet" role="status">{busy ? "Working…" : note}</p>
          {error && <p className="error" role="alert">{error}</p>}
          {status && !status.repository && (
            <>
              <p>Git is not tracking this folder yet. Starting adds a hidden .git folder. Your files stay as they are.</p>
              <button type="button" className="btn primary" disabled={busy} onClick={() => void start()}>Start tracking</button>
            </>
          )}
          {status?.repository && (
            <>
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
                  <div className="save-row">
                    <input aria-label="What changed" placeholder="What changed" maxLength={200} value={message}
                      onChange={(event) => setMessage(event.target.value)}
                      onKeyDown={(event) => { if (event.key === "Enter") { event.preventDefault(); if (!busy && message.trim() && chosen.length) void commit(); } }} />
                    <button type="button" className="btn primary" disabled={busy || !message.trim() || !chosen.length} onClick={() => void commit()}>
                      Commit {count(chosen.length)}
                    </button>
                  </div>
                  {status.hooks && <p className="quiet">This project runs its own checks when you commit.</p>}
                </>
              )}
              {!!log.length && <h3>Earlier commits</h3>}
              <ul className="points">
                {log.map((entry) => (
                  <li key={entry.id}>
                    <span>{entry.message}<small>{entry.author}, {when(entry.time)}</small></span>
                    <button type="button" className="quiet-btn" disabled={busy} aria-expanded={open?.id === entry.id}
                      onClick={() => openCommit(entry.id)}>See files</button>
                    {open?.id === entry.id && (
                      <div className="changes">
                        {open.files.map((file) => (
                          <div key={file.path} className="file">
                            <span>{file.path}<small>{WORD[file.change]}</small></span>
                            {seeButton(entry.id, file.path)}
                            {file.change !== "removed" && confirm !== file.path && (
                              <button type="button" className="quiet-btn" disabled={busy} onClick={() => setConfirm(file.path)}>Put back</button>
                            )}
                            {confirm === file.path && (
                              <p className="confirm-remove" role="alert">
                                <span className="ask">This replaces the file in your folder with the version from this commit.</span>
                                <button type="button" className="btn primary" disabled={busy} onClick={() => void putBack(entry.id, file.path)}>Put it back</button>
                                <button type="button" className="quiet-btn" onClick={() => setConfirm("")}>Not now</button>
                              </p>
                            )}
                            {shown?.key === `${entry.id} ${file.path}` && <Difference text={shown.text} />}
                          </div>
                        ))}
                      </div>
                    )}
                  </li>
                ))}
              </ul>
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
