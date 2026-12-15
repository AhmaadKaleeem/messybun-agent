import { useEffect, useRef, useState } from "react";
import { Channel, invoke } from "@tauri-apps/api/core";

type Request = { id: string; argv: string[] | null; status: string; exitCode: number | null; created: number };

const PAST: Record<string, string> = {
  completed: "Worked", failed: "Failed", cancelled: "Stopped", interrupted: "Cut off", running: "Running",
};
/** Only the newest part of long output stays on screen. */
const KEPT = 200_000;

export function Commands({ folder, name }: { folder: string; name: string }) {
  const [line, setLine] = useState("");
  const [asked, setAsked] = useState<{ id: string; line: string }>();
  const [running, setRunning] = useState(false);
  const [output, setOutput] = useState("");
  const [outcome, setOutcome] = useState("");
  const [earlier, setEarlier] = useState<Request[]>([]);
  const [error, setError] = useState("");
  const dialog = useRef<HTMLDialogElement>(null);
  const live = useRef("");

  // Changing folder removes this component, and with it the only Stop button.
  useEffect(() => () => { if (live.current) void invoke("cancel_task", { id: live.current }); }, []);

  const reload = () => invoke<Request[]>("list_commands", { project: folder }).then(setEarlier, (reason) => setError(String(reason)));

  async function review() {
    if (!line.trim() || running) return;
    setError(""); setOutput(""); setOutcome("");
    try {
      const request = await invoke<Request>("request_command", { project: folder, line });
      setAsked({ id: request.id, line: line.trim() });
    } catch (reason) {
      setError(String(reason));
    }
  }

  async function run(id: string) {
    setError(""); setRunning(true);
    live.current = id;
    const onOutput = new Channel<string>();
    onOutput.onmessage = (text) => setOutput((now) => (now + text).slice(-KEPT));
    try {
      const done = await invoke<{ status: string; exitCode: number | null }>("run_command", { id, project: folder, onOutput });
      setOutcome(done.status === "completed" ? "Finished" : done.status === "cancelled" ? "Stopped"
        : `Failed with code ${done.exitCode ?? "unknown"}`);
      setAsked(undefined);
    } catch (reason) {
      setError(String(reason));
    }
    live.current = "";
    setRunning(false);
    void reload();
  }

  async function deny(id: string) {
    setAsked(undefined);
    try {
      await invoke("deny_command", { id });
    } catch (reason) {
      setError(String(reason));
    }
    void reload();
  }

  return (
    <>
      <button type="button" className="quiet-btn" onClick={() => { dialog.current?.showModal(); void reload(); }}>Commands</button>
      <dialog ref={dialog} className="instructions history commands" aria-labelledby="commands-title"
        onKeyDown={(event) => { if (event.key === "Escape") event.stopPropagation(); }}>
        {/* Not a <form>: this sits inside the composer's form, and forms cannot nest. */}
        <div className="body">
          <h2 id="commands-title">Commands in {name}</h2>
          <div className="save-row">
            <input aria-label="Command" placeholder="Type a command, for example npm test" spellCheck={false} maxLength={4096}
              value={line} disabled={running}
              onChange={(event) => { setLine(event.target.value); if (asked) void deny(asked.id); }}
              onKeyDown={(event) => { if (event.key === "Enter") { event.preventDefault(); void review(); } }} />
            <button type="button" className="btn" disabled={running || !line.trim()} onClick={() => void review()}>Review</button>
          </div>
          {asked && (
            <div className="ask">
              <pre><code>{asked.line}</code></pre>
              <p>It can change files in this folder and in temporary folders. It cannot use the internet. It can read other files on this computer. A checkpoint is saved first.</p>
              <div className="actions">
                {running
                  ? <button type="button" className="btn" onClick={() => void invoke("cancel_task", { id: asked.id })}>Stop</button>
                  : <>
                    <button type="button" className="btn" onClick={() => void deny(asked.id)}>Don't run</button>
                    <button type="button" className="btn primary" onClick={() => void run(asked.id)}>Run</button>
                  </>}
              </div>
            </div>
          )}
          <p className="quiet" role="status">{running ? "Running…" : outcome}</p>
          {error && <p className="error" role="alert">{error}</p>}
          {output && <pre className="output" tabIndex={0} aria-label="Command output">{output}</pre>}
          <ul className="points">
            {earlier.filter((past) => past.argv && PAST[past.status]).map((past) => (
              <li key={past.id}>
                <span><code>{past.argv?.[2]}</code><small>{PAST[past.status]} {new Date(past.created).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" })}</small></span>
                <button type="button" className="quiet-btn" disabled={running} onClick={() => setLine(past.argv?.[2] ?? "")}>Use again</button>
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
