import { useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { NAME, type Provider, type Who } from "./connector-store";

type Plugin = { id: string; name: string; about: string; installed: boolean; enabled?: boolean; tokens?: number };
const SHOWN = 40;
const tokens = (n: number) => (n >= 1000 ? `${(n / 1000).toFixed(1)}k` : String(n));
const leaf = (path: string) => path.replace(/[\\/]+$/, "").split(/[\\/]/).pop() ?? path;

/** Plugins live in folders and cost context in every chat there. Connectors are a separate screen. */
export function Plugins({ all, current, folder }: { all: Who[]; current: Who; folder?: string }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [who, setWho] = useState<Who>(current);
  const [lists, setLists] = useState<Record<string, Plugin[]>>({});
  const [find, setFind] = useState("");
  const [asked, setAsked] = useState("");
  const [busy, setBusy] = useState("");
  const [error, setError] = useState("");
  const id = `${who.provider}/${who.name}`;
  const items = lists[id];
  const text = find.trim().toLowerCase();
  const matches = (items ?? []).filter((p) => `${p.name} ${p.about}`.toLowerCase().includes(text));
  const installed = matches.filter((p) => p.installed);
  const rest = matches.filter((p) => !p.installed);

  function load(next: Who) {
    const key = `${next.provider}/${next.name}`;
    setWho(next);
    setAsked("");
    setError("");
    void invoke<Plugin[]>("catalog", { provider: next.provider, account: next.name })
      .then((got) => setLists((now) => ({ ...now, [key]: got })))
      .catch((reason) => setError(String(reason)));
  }
  async function run(plugin: Plugin, job: () => Promise<void>, after: (p: Plugin) => Plugin) {
    setBusy(plugin.id);
    setAsked("");
    setError("");
    try {
      await job();
      setLists((now) => ({ ...now, [id]: now[id]?.map((p) => (p.id === plugin.id ? after(p) : p)) }));
    } catch (reason) {
      setError(String(reason));
    }
    setBusy("");
  }
  const change = (p: Plugin, action: "uninstall" | "disable" | "enable") => run(p,
    () => invoke("plugin_action", { provider: who.provider, account: who.name, id: p.id, action }),
    (x) => (action === "uninstall" ? { ...x, installed: false, tokens: undefined } : { ...x, enabled: action === "enable" }));
  const install = (p: Plugin, onlyHere: boolean) => run(p,
    () => invoke("install_plugin", { provider: who.provider, account: who.name, id: p.id, onlyIn: onlyHere ? folder : null }),
    (x) => (onlyHere ? x : { ...x, installed: true }));

  const row = (p: Plugin) => (
    <li key={p.id}>
      <span className="what">
        {p.name}
        <small>{
          asked === `install ${p.id}` ? "Plugins can run code. Install only what you trust."
          : asked === `remove ${p.id}` ? "Removes it and what it adds to the context."
          : p.installed ? (p.enabled === false ? "Off. Adds nothing to the context." : p.tokens ? `Adds about ${tokens(p.tokens)} tokens to every chat` : "")
          : p.about}</small>
      </span>
      {p.installed ? (
        asked === `remove ${p.id}` ? (
          <span className="pair">
            <button type="button" className="quiet-btn" onClick={() => setAsked("")}>Cancel</button>
            <button type="button" className="btn primary" onClick={() => void change(p, "uninstall")}>Uninstall</button>
          </span>
        ) : (
          <span className="pair">
            {who.provider === "claude" && <button type="button" className="quiet-btn" disabled={!!busy} aria-label={`${p.enabled === false ? "Turn on" : "Turn off"} ${p.name}`}
              onClick={() => void change(p, p.enabled === false ? "enable" : "disable")}>{busy === p.id ? "Working" : p.enabled === false ? "Turn on" : "Turn off"}</button>}
            <button type="button" className="btn" disabled={!!busy} aria-label={`Uninstall ${p.name}`} onClick={() => setAsked(`remove ${p.id}`)}>Uninstall</button>
          </span>
        )
      ) : asked === `install ${p.id}` ? (
        <span className="pair">
          <button type="button" className="quiet-btn" onClick={() => setAsked("")}>Cancel</button>
          {who.provider === "claude" && folder && <button type="button" className="btn" onClick={() => void install(p, true)}>Only {leaf(folder)}</button>}
          <button type="button" className="btn primary" onClick={() => void install(p, false)}>{who.provider === "claude" && folder ? "All folders" : "Install now"}</button>
        </span>
      ) : (
        <button type="button" className="btn" disabled={!!busy} aria-label={`Install ${p.name}`} onClick={() => setAsked(`install ${p.id}`)}>{busy === p.id ? "Installing" : "Install"}</button>
      )}
    </li>
  );

  return (
    <>
      <button type="button" className="item" onClick={() => { dialog.current?.showModal(); load(who); }}>Plugins</button>
      <dialog ref={dialog} className="instructions manage" aria-labelledby="plugins-title" onClick={(event) => { if (event.target === dialog.current) dialog.current?.close(); }} onKeyDown={(event) => { if (event.key === "Escape") event.stopPropagation(); }}>
        <div className="body">
          <button type="button" className="btn x" onClick={() => dialog.current?.close()}>Close</button>
          <h2 id="plugins-title">Plugins</h2>
          <p className="quiet">
            {folder ? <>Installed for all folders, or only for <b>{leaf(folder)}</b>. </> : "Installed for all folders. "}
            Each one adds to the context of every chat.
          </p>
          <div className="choices" role="group" aria-label="Account">
            {all.map((one) => (
              <button key={`${one.provider}/${one.name}`} type="button" aria-pressed={one.provider === who.provider && one.name === who.name} onClick={() => load(one)}>
                {NAME[one.provider as Provider]} <span className="muted">{one.label}</span>
              </button>
            ))}
          </div>
          <input aria-label="Find a plugin" placeholder="Find a plugin" value={find} onChange={(event) => setFind(event.target.value)} />
          {error && <p className="error" role="alert">{error}</p>}
          {!items && !error && <p className="quiet">Loading.</p>}
          {items && matches.length === 0 && <p className="quiet">No plugin matches.</p>}
          {installed.length > 0 && <section><h3>Installed <span className="muted">{installed.length}</span></h3><ul className="servers">{installed.map(row)}</ul></section>}
          {rest.length > 0 && <section><h3>Available</h3><ul className="servers">{rest.slice(0, SHOWN).map(row)}</ul>
            {rest.length > SHOWN && <p className="quiet">{rest.length - SHOWN} more. Type a name to find one.</p>}</section>}
                  </div>
      </dialog>
    </>
  );
}
