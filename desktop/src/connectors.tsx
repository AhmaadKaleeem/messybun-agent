import { useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { changeConnectors, loadConnectors, NAME, useConnectors, type Connector, type Provider, type Who } from "./connector-store";

type Found = { name: string; title: string; about: string; url: string };
const SHOWN = 30;
const PAGE: Record<Provider, string> = { claude: "https://claude.ai/customize/connectors", codex: "https://chatgpt.com/apps" };

const who = (one: Who) => <><b>{NAME[one.provider]}</b> <span className="muted">{one.label}</span></>;

/** Connectors belong to an account. Pick the account first, then see what it has. */
export function Connectors({ all }: { all: Who[] }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const lists = useConnectors();
  const [open, setOpen] = useState<Who | null>(null);
  const [find, setFind] = useState("");
  const [words, setWords] = useState("");
  const [found, setFound] = useState<Found[] | null>(null);
  const [asked, setAsked] = useState("");
  const [busy, setBusy] = useState("");
  const [done, setDone] = useState("");
  const [error, setError] = useState("");

  const entry = open ? lists(open.provider, open.name) : undefined;
  const items = entry?.items ?? [];
  const others = open ? all.filter((one) => one.provider === open.provider && one.name !== open.name) : [];
  const elsewhere = (app: Connector) => others.filter((one) => lists(one.provider, one.name)?.items?.some((a) => a.id === app.id && a.state === "Connected"));
  const text = find.trim().toLowerCase();
  const shown = items.filter((a) => `${a.name} ${a.about}`.toLowerCase().includes(text));
  const here = shown.filter((a) => a.kind === "connector" && a.state !== "Not connected");
  const free = shown.filter((a) => a.kind === "connector" && a.state === "Not connected");
  const servers = shown.filter((a) => a.kind === "server");

  function pick(one: Who | null) {
    setOpen(one);
    setFind("");
    setFound(null);
    setAsked("");
    setError("");
    if (one) void loadConnectors(one.provider, one.name);
  }
  const link = (url: string) => void invoke("open_connector", { url }).catch((reason) => setError(String(reason)));
  async function run(id: string, job: () => Promise<void>) {
    setBusy(id);
    setAsked("");
    setError("");
    try { await job(); } catch (reason) { setError(String(reason)); }
    setBusy("");
  }
  const signIn = (app: Connector) => run(app.id, () => invoke("connector_sign_in", { account: open!.name, id: app.id, server: app.kind === "server" }));
  const turn = (app: Connector, on: boolean) => run(app.id, async () => {
    await invoke("connector_enable", { account: open!.name, id: app.id, enabled: on });
    changeConnectors(open!.provider, open!.name, (rows) => rows.map((a) => (a.id === app.id ? { ...a, state: on ? "Connected" : "Turned off" } : a)));
  });
  const removeServer = (app: Connector) => run(app.id, async () => {
    await invoke("server_remove", { provider: open!.provider, account: open!.name, name: app.id });
    changeConnectors(open!.provider, open!.name, (rows) => rows.filter((a) => a.id !== app.id));
  });
  const copy = (app: Connector, to: Who) => run(app.id, async () => {
    await invoke("server_add", { provider: to.provider, account: to.name, name: app.id, url: app.url });
    setDone(`${app.id} ${to.name}`);
    void loadConnectors(to.provider, to.name, true);
  });
  const search = () => run("search", async () => setFound(await invoke<Found[]>("find_servers", { words })));
  const addFound = (one: Found) => run(one.name, async () => {
    await invoke("server_add", { provider: open!.provider, account: open!.name, name: one.name, url: one.url });
    await loadConnectors(open!.provider, open!.name, true);
  });

  const row = (app: Connector) => {
    const claude = open!.provider === "claude";
    const also = elsewhere(app);
    const sharing = app.kind === "server" && app.url ? others.slice(0, 3) : [];
    return (
      <li key={app.id}>
        <span className="what">
          {app.name}
          {app.about && <small>{app.about}</small>}
          {also.length > 0 && <small className="mutual">{app.state === "Not connected" ? "Connected in" : "Also in"} {also.map((o) => o.label).join(", ")}</small>}
          {asked === `remove ${app.id}` && <small>Removes it from {NAME[open!.provider]}.</small>}
        </span>
        <span className="pair">
          {app.state !== "Not connected" && <span className="state">{app.state}</span>}
          {claude && app.state === "Needs sign in" && <button type="button" className="btn" disabled={busy === app.id} aria-label={`Sign in to ${app.name}`} onClick={() => void signIn(app)}>Sign in</button>}
          {claude && app.kind === "connector" && app.state === "Connected" && <button type="button" className="quiet-btn" aria-label={`Unlink ${app.name} on claude.ai`} onClick={() => link(PAGE.claude)}>Unlink</button>}
          {!claude && app.kind === "connector" && app.state === "Connected" && <button type="button" className="btn" disabled={busy === app.id} aria-label={`Turn off ${app.name}`} onClick={() => void turn(app, false)}>Turn off</button>}
          {!claude && app.kind === "connector" && app.state === "Turned off" && <button type="button" className="btn" disabled={busy === app.id} aria-label={`Turn on ${app.name}`} onClick={() => void turn(app, true)}>Turn on</button>}
          {app.kind === "connector" && app.state === "Not connected" && <button type="button" className="btn" aria-label={`Connect ${app.name}`} onClick={() => link(app.url || PAGE[open!.provider])}>Connect</button>}
          {sharing.map((o) => (
            <button key={o.name} type="button" className="quiet-btn" disabled={busy === app.id} aria-label={`Add ${app.name} to ${o.label}`} onClick={() => void copy(app, o)}>
              {done === `${app.id} ${o.name}` ? "Added" : `Add to ${o.label}`}
            </button>
          ))}
          {app.kind === "server" && (asked === `remove ${app.id}` ? (
            <>
              <button type="button" className="quiet-btn" onClick={() => setAsked("")}>Cancel</button>
              <button type="button" className="btn primary" onClick={() => void removeServer(app)}>Remove</button>
            </>
          ) : <button type="button" className="btn" disabled={busy === app.id} aria-label={`Remove ${app.name}`} onClick={() => setAsked(`remove ${app.id}`)}>Remove</button>)}
        </span>
      </li>
    );
  };
  const section = (title: string, rows: Connector[], cap = rows.length) => rows.length === 0 ? null : (
    <section>
      <h3>{title} <span className="muted">{rows.length}</span></h3>
      <ul className="servers">{rows.slice(0, cap).map(row)}</ul>
      {rows.length > cap && <p className="quiet">{rows.length - cap} more. Type a name to find one.</p>}
    </section>
  );

  return (
    <>
      <button type="button" className="item" onClick={() => { pick(null); dialog.current?.showModal(); }}>Connectors</button>
      <dialog ref={dialog} className="instructions manage" aria-labelledby="connectors-title" onClick={(event) => { if (event.target === dialog.current) dialog.current?.close(); }} onKeyDown={(event) => { if (event.key === "Escape") event.stopPropagation(); }}>
        <div className="body">
          <button type="button" className="btn x" onClick={() => dialog.current?.close()}>Close</button>
          {!open ? (
            <>
              <h2 id="connectors-title">Connectors</h2>
              <p className="quiet">Each account keeps its own. Pick one to see them.</p>
              <ul className="servers accounts">
                {all.map((one) => {
                  const now = lists(one.provider, one.name);
                  const count = now?.items?.filter((a) => a.state === "Connected").length;
                  return (
                    <li key={`${one.provider}/${one.name}`}>
                      <button type="button" className="pick" onClick={() => pick(one)}>{who(one)}</button>
                      <span className="state">{now?.items ? `${count} connected` : now?.error ? "Could not load" : "Loading"}</span>
                    </li>
                  );
                })}
              </ul>
            </>
          ) : (
            <>
              <div className="head">
                <button type="button" className="quiet-btn back" onClick={() => pick(null)}>All accounts</button>
                <button type="button" className="btn" onClick={() => link(PAGE[open.provider])}>{open.provider === "claude" ? "Open Claude" : "Open ChatGPT"}</button>
              </div>
              <h2 id="connectors-title">{who(open)}</h2>
              <p className="quiet">{open.provider === "claude" ? "Open Claude and add your connector there. It shows up here for your work." : "Open ChatGPT and add your app there. It shows up here for your work."}</p>
              <input aria-label="Find a connector" placeholder="Find a connector" value={find} onChange={(event) => setFind(event.target.value)} />
              {(error || entry?.error) && <p className="error" role="alert">{error || entry?.error}</p>}
              {!entry?.items && !entry?.error && <p className="quiet">Loading.</p>}
              {section("On this account", here)}
              {section("Servers", servers)}
              {section("Available", free, SHOWN)}
              <section>
                <h3>Add a server</h3>
                <form className="head" onSubmit={(event) => { event.preventDefault(); if (words.trim()) void search(); }}>
                  <input aria-label="Search the MCP registry" placeholder="Search the MCP registry" value={words} onChange={(event) => setWords(event.target.value)} />
                  <button type="submit" className="btn" disabled={busy === "search" || !words.trim()}>{busy === "search" ? "Searching" : "Search"}</button>
                </form>
                {found && found.length === 0 && <p className="quiet">No web server matches.</p>}
                <ul className="servers">
                  {found?.map((one) => (
                    <li key={one.name}>
                      <span className="what">{one.title}<small>{asked === `add ${one.name}` ? "Anyone can publish here. Add only what you trust." : one.about || one.url}</small></span>
                      {asked === `add ${one.name}` ? (
                        <span className="pair">
                          <button type="button" className="quiet-btn" onClick={() => setAsked("")}>Cancel</button>
                          <button type="button" className="btn primary" onClick={() => void addFound(one)}>Add</button>
                        </span>
                      ) : <button type="button" className="btn" disabled={!!busy} aria-label={`Add ${one.title}`} onClick={() => setAsked(`add ${one.name}`)}>{busy === one.name ? "Adding" : "Add"}</button>}
                    </li>
                  ))}
                </ul>
              </section>
            </>
          )}
                  </div>
      </dialog>
    </>
  );
}
