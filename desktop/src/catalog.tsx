import { useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Provider = "claude" | "codex";
type Connector = { id: string; name: string; about: string; state: string; url: string; kind: "connector" | "server" };
type Found = { name: string; title: string; about: string; url: string };
type Plugin = { id: string; name: string; about: string; installed: boolean; enabled?: boolean; tokens?: number };
const NAME = { claude: "Claude Code", codex: "Codex" };
const SHOWN = 40;

/** Browse and install what each provider offers. The lists are the providers' own. */
type Who = { provider: Provider; name: string; label: string };

export function Catalog({ accounts, all, folder }: { accounts: Record<Provider, string>; all: Who[]; folder?: string }) {
  const [acct, setAcct] = useState(accounts);
  const [provider, setProvider] = useState<Provider>("claude");
  const [lists, setLists] = useState<Partial<Record<Provider, Plugin[]>>>({});
  const [apps, setApps] = useState<Partial<Record<Provider, Connector[]>>>({});
  const [tab, setTab] = useState<"plugins" | "connectors">("plugins");
  const [find, setFind] = useState("");
  const [words, setWords] = useState("");
  const [found, setFound] = useState<Found[] | null>(null);
  const [asked, setAsked] = useState("");
  const [busy, setBusy] = useState("");
  const [error, setError] = useState("");
  const dialog = useRef<HTMLDialogElement>(null);

  function load(next: Provider, account = acct[next]) {
    setProvider(next);
    setAcct((now) => ({ ...now, [next]: account }));
    setAsked("");
    setError("");
    void invoke<Plugin[]>("catalog", { provider: next, account })
      .then((items) => setLists((all) => ({ ...all, [next]: items })))
      .catch((reason) => setError(String(reason)));
    void invoke<Connector[]>("connectors", { provider: next, account })
      .then((items) => setApps((all) => ({ ...all, [next]: items })))
      .catch((reason) => setError(String(reason)));
  }
  const [copied, setCopied] = useState("");
  const providerPage = provider === "claude" ? "https://claude.ai/customize/connectors" : "https://chatgpt.com/apps";
  function open(url: string) {
    void invoke("open_connector", { url }).catch((reason) => setError(String(reason)));
  }
  async function search() {
    setBusy("search");
    setError("");
    try {
      setFound(await invoke<Found[]>("find_servers", { words }));
    } catch (reason) {
      setError(String(reason));
    }
    setBusy("");
  }
  async function addServer(one: Found) {
    setBusy(one.name);
    setAsked("");
    setError("");
    try {
      await invoke("server_add", { provider, account: acct[provider], name: one.name, url: one.url });
      load(provider);
    } catch (reason) {
      setError(String(reason));
    }
    setBusy("");
  }
  async function copyServer(app: Connector, to: { provider: Provider; name: string; label: string }) {
    setBusy(app.id);
    setError("");
    try {
      await invoke("server_add", { provider: to.provider, account: to.name, name: app.id, url: app.url });
      setCopied(`${app.id} to ${to.label}`);
    } catch (reason) {
      setError(String(reason));
    }
    setBusy("");
  }
  async function removeServer(app: Connector) {
    setBusy(app.id);
    setAsked("");
    setError("");
    try {
      await invoke("server_remove", { provider, account: acct[provider], name: app.id });
      setApps((now) => ({ ...now, [provider]: now[provider]?.filter((a) => a.id !== app.id) }));
    } catch (reason) {
      setError(String(reason));
    }
    setBusy("");
  }
  async function act(app: Connector, how: "sign-in" | "on" | "off") {
    setBusy(app.id);
    setError("");
    try {
      if (how === "sign-in") await invoke("connector_sign_in", { account: acct.claude, id: app.id, server: app.kind === "server" });
      else {
        await invoke("connector_enable", { account: acct.codex, id: app.id, enabled: how === "on" });
        setApps((now) => ({ ...now, codex: now.codex?.map((a) => (a.id === app.id ? { ...a, state: how === "on" ? "Connected" : "Turned off" } : a)) }));
      }
    } catch (reason) {
      setError(String(reason));
    }
    setBusy("");
  }
  const mine = all.filter((one) => one.provider === provider);
  const tokens = (n: number) => (n >= 1000 ? `${(n / 1000).toFixed(1)}k` : String(n));
  async function change(plugin: Plugin, action: "uninstall" | "disable" | "enable") {
    setAsked("");
    setBusy(plugin.id);
    setError("");
    try {
      await invoke("plugin_action", { provider, account: acct[provider], id: plugin.id, action });
      setLists((all) => ({ ...all, [provider]: all[provider]?.map((p) => (p.id !== plugin.id ? p
        : action === "uninstall" ? { ...p, installed: false, tokens: undefined } : { ...p, enabled: action === "enable" })) }));
    } catch (reason) {
      setError(String(reason));
    }
    setBusy("");
  }
  async function install(plugin: Plugin, onlyHere = false) {
    setAsked("");
    setBusy(plugin.id);
    setError("");
    try {
      await invoke("install_plugin", { provider, account: acct[provider], id: plugin.id, onlyIn: onlyHere ? folder : null });
      if (!onlyHere) setLists((all) => ({ ...all, [provider]: all[provider]?.map((p) => (p.id === plugin.id ? { ...p, installed: true } : p)) }));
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
          {tab === "plugins" && <p className="quiet">Plugins add skills, commands or servers.</p>}
          <div className="actions catalog-pick">
            {(["plugins", "connectors"] as const).map((one) => (
              <button key={one} type="button" className="btn" aria-pressed={tab === one} onClick={() => setTab(one)}>{one === "plugins" ? "Plugins" : "Connectors"}</button>
            ))}
          </div>
          {mine.length > 1 && (
            <div className="actions catalog-pick" role="group" aria-label="Account">
              {mine.map((one) => (
                <button key={one.name} type="button" className="btn" aria-pressed={acct[provider] === one.name} onClick={() => load(provider, one.name)}>{one.label}</button>
              ))}
            </div>
          )}
          {tab === "connectors" && (
            <>
              <div className="head">
                <p className="quiet">Per account.</p>
                <button type="button" className="btn" onClick={() => open(providerPage)}>{provider === "claude" ? "Open claude.ai" : "Open ChatGPT apps"}</button>
              </div>
              {error && <p className="error" role="alert">{error}</p>}
              {!apps[provider] && !error && <p className="quiet">Asking {NAME[provider]} for its connectors.</p>}
              {apps[provider]?.length === 0 && <p className="quiet">No connectors.</p>}
              {(["connector", "server"] as const).map((kind) => {
                const rows = (apps[provider] ?? []).filter((a) => a.kind === kind);
                return rows.length === 0 ? null : (
                  <div key={kind}>
                    <h3 className="group">{kind === "connector" ? "Connectors" : "Servers"}</h3>
                    <ul className="servers">
                      {rows.map((app) => (
                        <li key={app.id}>
                          <span>{app.name}{app.about && <small>{app.about}</small>}{asked === `remove ${app.id}` && <small>Removes it from {NAME[provider]}.</small>}</span>
                          <span className="pair">
                            <span className="state">{app.state}</span>
                            {provider === "claude" && app.state === "Needs sign in" && <button type="button" className="btn" disabled={busy === app.id} aria-label={`Sign in to ${app.name}`} onClick={() => void act(app, "sign-in")}>Sign in</button>}
                            {provider === "claude" && kind === "connector" && app.state === "Connected" && <button type="button" className="quiet-btn" aria-label={`Unlink ${app.name} on claude.ai`} onClick={() => open(providerPage)}>Unlink</button>}
                            {provider === "codex" && kind === "connector" && app.state === "Connected" && <button type="button" className="btn" disabled={busy === app.id} aria-label={`Turn off ${app.name}`} onClick={() => void act(app, "off")}>Turn off</button>}
                            {provider === "codex" && kind === "connector" && app.state === "Turned off" && <button type="button" className="btn" disabled={busy === app.id} aria-label={`Turn on ${app.name}`} onClick={() => void act(app, "on")}>Turn on</button>}
                            {kind === "connector" && app.state === "Not connected" && <button type="button" className="btn" aria-label={`Connect ${app.name}`} onClick={() => open(app.url || providerPage)}>Connect</button>}
                            {kind === "server" && app.url && all.filter((who) => !(who.provider === provider && who.name === acct[provider])).slice(0, 3).map((who) => (
                              <button key={`${who.provider}/${who.name}`} type="button" className="quiet-btn" disabled={busy === app.id} aria-label={`Add ${app.name} to ${who.label}`} onClick={() => void copyServer(app, who)}>
                                {copied === `${app.id} to ${who.label}` ? "Added" : `Add to ${who.label}`}
                              </button>
                            ))}
                            {kind === "server" && (asked === `remove ${app.id}` ? (
                              <>
                                <button type="button" className="quiet-btn" onClick={() => setAsked("")}>Cancel</button>
                                <button type="button" className="btn primary" onClick={() => void removeServer(app)}>Remove</button>
                              </>
                            ) : <button type="button" className="btn" disabled={busy === app.id} aria-label={`Remove ${app.name}`} onClick={() => setAsked(`remove ${app.id}`)}>Remove</button>)}
                          </span>
                        </li>
                      ))}
                    </ul>
                  </div>
                );
              })}
              <h3 className="group">Add a server</h3>
              <form className="head" onSubmit={(event) => { event.preventDefault(); if (words.trim()) void search(); }}>
                <input aria-label="Search the MCP registry" placeholder="Search the MCP registry" value={words} onChange={(event) => setWords(event.target.value)} />
                <button type="submit" className="btn" disabled={busy === "search" || !words.trim()}>{busy === "search" ? "Searching" : "Search"}</button>
              </form>
              {found && found.length === 0 && <p className="quiet">No web server matches.</p>}
              <ul className="servers">
                {found?.map((one) => (
                  <li key={one.name}>
                    <span>{one.title}<small>{asked === `add ${one.name}` ? "Anyone can publish here. Add only what you trust." : one.about || one.url}</small></span>
                    {asked === `add ${one.name}` ? (
                      <span className="pair">
                        <button type="button" className="quiet-btn" onClick={() => setAsked("")}>Cancel</button>
                        <button type="button" className="btn primary" onClick={() => void addServer(one)}>Add</button>
                      </span>
                    ) : <button type="button" className="btn" disabled={!!busy} aria-label={`Add ${one.title}`} onClick={() => setAsked(`add ${one.name}`)}>{busy === one.name ? "Adding" : "Add"}</button>}
                  </li>
                ))}
              </ul>
            </>
          )}
          {tab === "plugins" && <input aria-label="Find a plugin" placeholder="Find a plugin" value={find} onChange={(event) => setFind(event.target.value)} />}
          {tab === "plugins" && <>
          {error && <p className="error" role="alert">{error}</p>}
          {!items && !error && <p className="quiet">Asking {NAME[provider]} for its list.</p>}
          {items && matches.length === 0 && <p className="quiet">No plugin matches.</p>}
          <ul className="servers">
            {matches.slice(0, SHOWN).map((plugin) => (
              <li key={plugin.id}>
                <span>{plugin.name}<small>{
                  asked === `install ${plugin.id}` ? "Plugins can run code. Install only what you trust."
                  : asked === `remove ${plugin.id}` ? "Removes it and what it adds to the context."
                  : plugin.installed ? (plugin.enabled === false ? "Off. Adds nothing to the context." : plugin.tokens ? `Adds about ${tokens(plugin.tokens)} tokens to every chat` : "")
                  : plugin.about}</small></span>
                {plugin.installed ? (
                  asked === `remove ${plugin.id}` ? (
                    <span className="pair">
                      <button type="button" className="quiet-btn" onClick={() => setAsked("")}>Cancel</button>
                      <button type="button" className="btn primary" onClick={() => void change(plugin, "uninstall")}>Uninstall</button>
                    </span>
                  ) : (
                    <span className="pair">
                      {provider === "claude" && <button type="button" className="quiet-btn" disabled={!!busy} aria-label={`${plugin.enabled === false ? "Turn on" : "Turn off"} ${plugin.name}`}
                        onClick={() => void change(plugin, plugin.enabled === false ? "enable" : "disable")}>{busy === plugin.id ? "Working" : plugin.enabled === false ? "Turn on" : "Turn off"}</button>}
                      <button type="button" className="btn" disabled={!!busy} aria-label={`Uninstall ${plugin.name}`} onClick={() => setAsked(`remove ${plugin.id}`)}>Uninstall</button>
                    </span>
                  )
                ) : asked === `install ${plugin.id}` ? (
                  <span className="pair">
                    <button type="button" className="quiet-btn" onClick={() => setAsked("")}>Cancel</button>
                    {provider === "claude" && folder && <button type="button" className="btn" onClick={() => void install(plugin, true)}>This folder</button>}
                    <button type="button" className="btn primary" onClick={() => void install(plugin)}>{provider === "claude" && folder ? "All folders" : "Install now"}</button>
                  </span>
                ) : (
                  <button type="button" className="btn" disabled={!!busy} aria-label={`Install ${plugin.name}`} onClick={() => setAsked(`install ${plugin.id}`)}>
                    {busy === plugin.id ? "Installing" : "Install"}
                  </button>
                )}
              </li>
            ))}
          </ul>
          {matches.length > SHOWN && <p className="quiet">{matches.length - SHOWN} more. Type a name to find one.</p>}
          </>}
          <div className="actions">
            <button type="button" className="btn" onClick={() => dialog.current?.close()}>Close</button>
          </div>
        </div>
      </dialog>
    </>
  );
}
