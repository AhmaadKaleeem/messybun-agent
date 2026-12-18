import { useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Rule = { provider: "codex" | "claude"; action: string };
type Server = { name: string; state: string };
const NAME = { codex: "Codex", claude: "Claude Code" };

/** What a trusted folder may do without asking, and the servers Claude Code reaches from it. */
const needsSignIn = (server: Server) => server.state.startsWith("Needs");

/** Claude Code puts where a server comes from in front of its name. */
function described(server: Server) {
  if (server.name.startsWith("claude.ai ")) return { title: server.name.slice(10), from: "from claude.ai" };
  if (server.name.startsWith("plugin:")) return { title: server.name.split(":").pop()!, from: `from the ${server.name.split(":")[1]} plugin` };
  if (server.state.startsWith("Pending")) return { title: server.name, from: "from a file in this folder" };
  return { title: server.name, from: "added on this computer" };
}

type Item = { group: string; name: string; from: string };

/** What one provider loads here. It asks the provider only when the person opens it. */
function Loaded({ folder, provider, account }: { folder: string; provider: "claude" | "codex"; account: string }) {
  const [items, setItems] = useState<Item[]>();
  const [error, setError] = useState("");
  const [find, setFind] = useState("");
  const asked = useRef(false);
  function load() {
    if (asked.current) return;
    asked.current = true;
    setError("");
    void invoke<Item[]>("provider_setup", { path: folder, provider, account })
      .then(setItems)
      .catch((reason) => { asked.current = false; setError(String(reason)); });
  }
  const wanted = find.trim().toLowerCase();
  const shown = (items ?? []).filter((item) => `${item.name} ${item.from}`.toLowerCase().includes(wanted));
  const groups = [...new Set(shown.map((item) => item.group))];
  return (
    <details className="loaded" onToggle={(event) => { if (event.currentTarget.open) load(); }}>
      <summary>{NAME[provider]}</summary>
      {!items && !error && <p className="quiet">Asking {NAME[provider]}.</p>}
      {error && <p className="error" role="alert">{error}</p>}
      {items && <input aria-label={`Find in ${NAME[provider]}`} placeholder="Find by name" value={find} onChange={(event) => setFind(event.target.value)} />}
      {items && groups.length === 0 && <p className="quiet">{wanted ? "No name matches." : "Nothing is loaded."}</p>}
      {groups.map((group) => {
        const rows = shown.filter((item) => item.group === group);
        return (
          <details key={group}>
            <summary>{group}<span>{rows.length}</span></summary>
            <ul className="servers">
              {rows.map((item, index) => (
                <li key={`${item.name} ${index}`}><span>{item.name}<small>{item.from}</small></span></li>
              ))}
            </ul>
          </details>
        );
      })}
    </details>
  );
}

type Person = { provider: "codex" | "claude"; name: string; label: string };

export function Setup({ folder, name, accounts, trusted, people, off, onOff }: {
  folder: string; name: string; accounts: { claude: string; codex: string };
  trusted: boolean; people: Person[]; off: string[]; onOff: () => unknown;
}) {
  const account = accounts.claude;
  const [rules, setRules] = useState<Rule[]>([]);
  const [servers, setServers] = useState<Server[]>();
  const [error, setError] = useState("");
  const [adding, setAdding] = useState({ name: "", url: "" });
  const [busy, setBusy] = useState(false);
  const dialog = useRef<HTMLDialogElement>(null);
  const load = () => invoke<Rule[]>("list_rules", { path: folder }).then(setRules);

  function check() {
    setError("");
    setServers(undefined);
    void invoke<Server[]>("claude_servers", { path: folder, account })
      .then(setServers)
      .catch((reason) => { setServers([]); setError(String(reason)); });
  }
  function open() {
    dialog.current?.showModal();
    // A folder that is not trusted runs nothing of its own, so only the account switches show there.
    if (!trusted) return;
    check();
    void load().catch((reason) => setError(String(reason)));
  }
  const toggle = (person: Person, on: boolean) => void invoke("set_account_off", { provider: person.provider, account: person.name, project: folder, off: !on })
    .then(onOff).catch((reason) => setError(String(reason)));
  async function add() {
    setBusy(true);
    setError("");
    try {
      await invoke("claude_server_add", { path: folder, account, ...adding });
      setAdding({ name: "", url: "" });
      check();
    } catch (reason) {
      setError(String(reason));
    }
    setBusy(false);
  }
  const signIn = (server: string) => void invoke("claude_server_sign_in", { path: folder, account, name: server })
    .catch((reason) => setError(String(reason)));
  // What needs the person comes first.
  const sorted = [...(servers ?? [])].sort((a, b) => Number(needsSignIn(b)) - Number(needsSignIn(a)) || a.name.localeCompare(b.name));

  return (
    <>
      <button type="button" className="quiet-btn" onClick={open}>Setup</button>
      <dialog ref={dialog} className="instructions" aria-labelledby="setup-title"
        onKeyDown={(event) => { if (event.key === "Escape") event.stopPropagation(); }}>
        <div className="body">
          <h2 id="setup-title">Setup for {name}</h2>
          <h3>Accounts in this folder</h3>
          <ul className="servers">
            {people.map((person) => {
              const key = `${person.provider}/${person.name}`;
              const on = !off.includes(key);
              return (
                <li key={key}>
                  <label><input type="checkbox" checked={on} onChange={(event) => toggle(person, event.target.checked)} />
                    {NAME[person.provider]}, {person.label}</label>
                  <span className={on ? "state" : "state wait"}>{on ? "On" : "Off in this folder"}</span>
                </li>
              );
            })}
          </ul>
          <p className="quiet">An account that is off does not answer in this folder. Its chats stay, and another account can carry them on.</p>
          {trusted && <>
          <h3>Always allowed</h3>
          {rules.length === 0 && <p className="quiet">Nothing yet. Every action asks.</p>}
          {rules.map((rule) => (
            <div key={rule.provider + rule.action} className="rule">
              <p>{NAME[rule.provider]}</p>
              <pre tabIndex={0}>{rule.action}</pre>
              <button type="button" className="quiet-btn" onClick={() => void invoke("remove_rule", { path: folder, provider: rule.provider, action: rule.action })
                .then(load).catch((reason) => setError(String(reason)))}>Remove</button>
            </div>
          ))}
          <div className="head">
            <h3>Claude Code servers</h3>
            <button type="button" className="quiet-btn" disabled={!servers} onClick={check}>Check again</button>
          </div>
          {!servers && <p className="quiet">Checking each server. This can take a minute.</p>}
          {servers?.length === 0 && !error && <p className="quiet">No MCP servers are set up.</p>}
          <ul className="servers">
            {sorted.map((server) => {
              const { title, from } = described(server);
              return (
                <li key={server.name}>
                  <span>{title}<small>{from}</small></span>
                  {needsSignIn(server)
                    ? <button type="button" className="btn" aria-label={`Sign in to ${title}`} onClick={() => signIn(server.name)}>Sign in</button>
                    : <span className={server.state === "Connected" ? "state" : "state wait"}>{server.state.startsWith("Pending") ? "Loads in this folder" : server.state}</span>}
                </li>
              );
            })}
          </ul>
          {servers?.some(needsSignIn) && <p className="quiet">Sign in opens a terminal and your browser. Press Check again when it closes.</p>}
          <h3>Add a web server</h3>
          <div className="add">
            <input aria-label="Server name" placeholder="Name" value={adding.name} onChange={(event) => setAdding({ ...adding, name: event.target.value })} />
            <input aria-label="Server address" placeholder="https address" value={adding.url} onChange={(event) => setAdding({ ...adding, url: event.target.value })} />
            <button type="button" className="btn" disabled={busy || !adding.name || !adding.url} onClick={() => void add()}>Add</button>
          </div>
          <p className="quiet">It is added for this folder. For claude.ai connectors, add them in your claude.ai settings. For a server that runs on this computer, or to remove one, use claude mcp in a terminal.</p>
          <h3>Loaded in this folder</h3>
          <Loaded folder={folder} provider="claude" account={accounts.claude} />
          <Loaded folder={folder} provider="codex" account={accounts.codex} />
          </>}
          {error && <p className="error" role="alert">{error}</p>}
          <div className="actions">
            <button type="button" className="btn" onClick={() => dialog.current?.close()}>Close</button>
          </div>
        </div>
      </dialog>
    </>
  );
}
