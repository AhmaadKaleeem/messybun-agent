import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Part = { name: string; tokens: number; kind: string };
type Own = { used: number; max: number; percent: number; categories: Part[] } | null;
type Usage = { provider: Own; messy: { recorded: number; handoff: number; summarized: boolean } };
export const LIMIT_KEY = "messy-bun.autocompact";
const LIMITS = [["0", "Automatic"], ["150000", "150K"], ["200000", "200K"], ["300000", "300K"], ["500000", "500K"]] as const;
const NAME = { claude: "Claude Code", codex: "Codex" } as const;
const k = (n: number) => (n >= 1000 ? `${(n / 1000).toFixed(1)}K` : String(n));

/** How full this chat's context is: the provider's own count and Messy Bun's, each with its own Compact. */
export function ContextMeter({ provider, account, folder, chat, busy }: { provider: "claude" | "codex"; account: string; folder: string; chat: string; busy: boolean }) {
  const [usage, setUsage] = useState<Usage | null>(null);
  const [error, setError] = useState("");
  const [working, setWorking] = useState("");
  const [limit, setLimit] = useState(() => localStorage.getItem(LIMIT_KEY) ?? "0");
  const dialog = useRef<HTMLDialogElement>(null);

  function load() {
    setError("");
    void invoke<Usage>("context_usage", { provider, account, path: folder, chat })
      .then(setUsage)
      .catch((reason) => setError(String(reason)));
  }
  // Counted again when a turn ends, because the chat grew.
  useEffect(() => {
    setUsage(null);
    if (!busy) load();
  }, [chat, folder, account, provider, busy]); // eslint-disable-line react-hooks/exhaustive-deps

  async function choose(value: string) {
    setError("");
    try {
      await invoke("set_autocompact", { tokens: Number(value) });
      localStorage.setItem(LIMIT_KEY, value);
      setLimit(value);
      load();
    } catch (reason) {
      setError(String(reason));
    }
  }
  async function run(command: "compact_chat" | "summarize_chat") {
    setWorking(command);
    setError("");
    try {
      await invoke(command, { provider, account, path: folder, chat });
      load();
    } catch (reason) {
      setError(String(reason));
    }
    setWorking("");
  }

  if (!usage && !error) return null;
  const own = usage?.provider;
  const messy = usage?.messy;
  const label = own ? `${own.percent}% context` : messy ? `${k(messy.handoff)} handoff` : "Context";
  return (
    <>
      <button type="button" className="quiet-btn ctx" aria-label="Context used" onClick={() => dialog.current?.showModal()}>{label}</button>
      <dialog ref={dialog} className="instructions" aria-labelledby="ctx-title">
        <div className="body">
          <h2 id="ctx-title">Context</h2>
          {error && <p className="error" role="alert">{error}</p>}
          <h3 className="group">{NAME[provider]}</h3>
          {own ? (
            <>
              <p>{own.percent}% used<span className="quiet"> · {k(own.used)} of {k(own.max)}</span></p>
              {own.categories.length > 0 && (
                <>
                  <div className="ctx-bar" role="img" aria-label={`${own.percent}% of the context is used`}>
                    {own.categories.filter((c) => c.kind === "used").map((c, i) => (
                      <span key={c.name} title={`${c.name} ${k(c.tokens)}`} style={{ width: `${(c.tokens / own.max) * 100}%`, opacity: 1 - i * 0.1 }} />
                    ))}
                  </div>
                  <ul className="servers">
                    {own.categories.map((c) => (
                      <li key={c.name}><span>{c.name}</span><span className="state">{k(c.tokens)} · {((c.tokens / own.max) * 100).toFixed(1)}%</span></li>
                    ))}
                  </ul>
                </>
              )}
              {provider === "claude" && (
                <label className="ctx-limit">Auto-compact at
                  <select value={limit} onChange={(event) => void choose(event.target.value)}>
                    {LIMITS.map(([value, name]) => <option key={value} value={value}>{name}</option>)}
                  </select>
                </label>
              )}
              <button type="button" className="btn" disabled={busy || working !== ""} onClick={() => void run("compact_chat")}>{working === "compact_chat" ? "Compacting" : `Compact in ${NAME[provider]}`}</button>
              <p className="quiet">{NAME[provider]} summarizes its older messages. It uses your account once.</p>
            </>
          ) : (
            <p className="quiet">{provider === "claude" ? "Shown for a trusted folder after the first reply." : "Shown after the next reply. Codex reports its count while it works."}</p>
          )}
          <h3 className="group">Messy Bun</h3>
          {messy && (
            <>
              <p>{k(messy.recorded)} recorded<span className="quiet"> · {k(messy.handoff)} sent when a provider cannot resume</span></p>
              <button type="button" className="btn" disabled={busy || working !== "" || messy.recorded === 0} onClick={() => void run("summarize_chat")}>{working === "summarize_chat" ? "Summarizing" : messy.summarized ? "Summarize again" : "Summarize chat"}</button>
              <p className="quiet">Messy Bun counts about 4 characters per token. The summary replaces older turns in that handoff. Your history stays whole. It uses {NAME[provider]} once.</p>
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
