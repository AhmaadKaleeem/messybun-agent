import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Usage = { used: number; max: number; percent: number; categories: { name: string; tokens: number; kind: string }[] };
const k = (n: number) => (n >= 1000 ? `${(n / 1000).toFixed(1)}K` : String(n));

/** How full this chat's context is, from Claude Code's own count, with its own Compact. */
export function ContextMeter({ account, folder, chat, busy }: { account: string; folder: string; chat: string; busy: boolean }) {
  const [usage, setUsage] = useState<Usage | null>(null);
  const [error, setError] = useState("");
  const [working, setWorking] = useState(false);
  const dialog = useRef<HTMLDialogElement>(null);

  function load() {
    setError("");
    void invoke<Usage | null>("context_usage", { account, path: folder, chat })
      .then(setUsage)
      .catch((reason) => setError(String(reason)));
  }
  // Counted again when a turn ends, because the chat grew.
  useEffect(() => {
    setUsage(null);
    if (!busy) load();
  }, [chat, folder, account, busy]); // eslint-disable-line react-hooks/exhaustive-deps

  async function compact() {
    setWorking(true);
    setError("");
    try {
      await invoke("compact_chat", { account, path: folder, chat });
      load();
    } catch (reason) {
      setError(String(reason));
    }
    setWorking(false);
  }

  if (!usage && !error) return null;
  return (
    <>
      <button type="button" className="quiet-btn ctx" aria-label="Context used" onClick={() => dialog.current?.showModal()}>
        {usage ? `${usage.percent}% context` : "Context"}
      </button>
      <dialog ref={dialog} className="instructions" aria-labelledby="ctx-title">
        <div className="body">
          <h2 id="ctx-title">Context</h2>
          {error && <p className="error" role="alert">{error}</p>}
          {usage && (
            <>
              <p>{usage.percent}% used<span className="quiet"> · {k(usage.used)} of {k(usage.max)}</span></p>
              <progress max={usage.max} value={usage.used} aria-label="Context used" />
              <ul className="servers">
                {usage.categories.map((c) => (
                  <li key={c.name}><span>{c.name}</span><span className="state">{k(c.tokens)}</span></li>
                ))}
              </ul>
              <p className="quiet">Compact summarizes older messages. It uses your account once.</p>
            </>
          )}
          <div className="actions">
            <button type="button" className="btn" onClick={() => dialog.current?.close()}>Close</button>
            <button type="button" className="btn primary" disabled={busy || working || !usage} onClick={() => void compact()}>{working ? "Compacting" : "Compact"}</button>
          </div>
        </div>
      </dialog>
    </>
  );
}
