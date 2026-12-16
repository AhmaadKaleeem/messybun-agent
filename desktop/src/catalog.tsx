import { useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Provider = "claude" | "codex";
type Plugin = { id: string; name: string; about: string; installed: boolean };
const NAME = { claude: "Claude Code", codex: "Codex" };
const SHOWN = 40;

/** Browse and install what each provider offers. The lists are the providers' own. */
export function Catalog({ accounts }: { accounts: Record<Provider, string> }) {
  const [provider, setProvider] = useState<Provider>("claude");
  const [lists, setLists] = useState<Partial<Record<Provider, Plugin[]>>>({});
  const [find, setFind] = useState("");
  const [asked, setAsked] = useState("");
  const [busy, setBusy] = useState("");
  const [error, setError] = useState("");
  const dialog = useRef<HTMLDialogElement>(null);

  function load(next: Provider) {
    setProvider(next);
    setAsked("");
    setError("");
    void invoke<Plugin[]>("catalog", { provider: next, account: accounts[next] })
      .then((items) => setLists((all) => ({ ...all, [next]: items })))
      .catch((reason) => setError(String(reason)));
  }
  async function install(plugin: Plugin) {
    setAsked("");
    setBusy(plugin.id);
    setError("");
    try {
      await invoke("install_plugin", { provider, account: accounts[provider], id: plugin.id });
      setLists((all) => ({ ...all, [provider]: all[provider]?.map((p) => (p.id === plugin.id ? { ...p, installed: true } : p)) }));
    } catch (reason) {
      setError(String(reason));
    }
    setBusy("");
  }

  const items = lists[provider];
  const wanted = find.trim().toLowerCase();
  const matches = (items ?? []).filter((item) => `${item.name} ${item.about}`.toLowerCase().includes(wanted));

  return (
    <>
      <button type="button" className="item" onClick={() => { dialog.current?.showModal(); load(provider); }}>Plugins</button>
      <dialog ref={dialog} className="instructions" aria-labelledby="catalog-title"
        onKeyDown={(event) => { if (event.key === "Escape") event.stopPropagation(); }}>
        <div className="body">
          <h2 id="catalog-title">Plugins</h2>
          <div className="actions catalog-pick">
            {(["claude", "codex"] as const).map((one) => (
              <button key={one} type="button" className="btn" aria-pressed={provider === one} onClick={() => load(one)}>{NAME[one]}</button>
            ))}
          </div>
          <p className="quiet">A plugin adds skills, commands or servers. It applies to every folder.</p>
          <div className="head">
            <p>Gmail, Drive and other services are connectors. Connect them on the provider page.</p>
            <button type="button" className="btn" onClick={() => void invoke("open_connectors", { provider }).catch((reason) => setError(String(reason)))}>Open connectors</button>
          </div>
          <input aria-label="Find a plugin" placeholder="Find a plugin" value={find} onChange={(event) => setFind(event.target.value)} />
          {error && <p className="error" role="alert">{error}</p>}
          {!items && !error && <p className="quiet">Asking {NAME[provider]} for its list.</p>}
          {items && matches.length === 0 && <p className="quiet">No plugin matches.</p>}
          <ul className="servers">
            {matches.slice(0, SHOWN).map((plugin) => (
              <li key={plugin.id}>
                <span>{plugin.name}<small>{asked === plugin.id ? "It can run code on your computer. Install only what you trust." : plugin.about || plugin.id}</small></span>
                {plugin.installed ? <span className="state">Installed</span>
                  : asked === plugin.id ? (
                    <span className="pair">
                      <button type="button" className="quiet-btn" onClick={() => setAsked("")}>Cancel</button>
                      <button type="button" className="btn primary" onClick={() => void install(plugin)}>Install now</button>
                    </span>
                  ) : (
                    <button type="button" className="btn" disabled={!!busy} aria-label={`Install ${plugin.name}`} onClick={() => setAsked(plugin.id)}>
                      {busy === plugin.id ? "Installing" : "Install"}
                    </button>
                  )}
              </li>
            ))}
          </ul>
          {matches.length > SHOWN && <p className="quiet">{matches.length - SHOWN} more. Type a name to find one.</p>}
          <div className="actions">
            <button type="button" className="btn" onClick={() => dialog.current?.close()}>Close</button>
          </div>
        </div>
      </dialog>
    </>
  );
}
