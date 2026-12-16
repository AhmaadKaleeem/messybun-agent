import { useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Rule = { provider: "codex" | "claude"; action: string };
type Server = { name: string; state: string };
const NAME = { codex: "Codex", claude: "Claude Code" };

/** What a trusted folder may do without asking, and the servers Claude Code reaches from it. */
export function Setup({ folder, name, account }: { folder: string; name: string; account: string }) {
  const [rules, setRules] = useState<Rule[]>([]);
  const [servers, setServers] = useState<Server[]>();
  const [error, setError] = useState("");
  const dialog = useRef<HTMLDialogElement>(null);
  const load = () => invoke<Rule[]>("list_rules", { path: folder }).then(setRules);

  function open() {
    setError("");
    setServers(undefined);
    dialog.current?.showModal();
    void load().catch((reason) => setError(String(reason)));
    void invoke<Server[]>("claude_servers", { path: folder, account })
      .then(setServers)
      .catch((reason) => { setServers([]); setError(String(reason)); });
  }

  return (
    <>
      <button type="button" className="quiet-btn" onClick={open}>Setup</button>
      <dialog ref={dialog} className="instructions" aria-labelledby="setup-title"
        onKeyDown={(event) => { if (event.key === "Escape") event.stopPropagation(); }}>
        <div className="body">
          <h2 id="setup-title">Setup for {name}</h2>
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
          <h3>Claude Code servers</h3>
          {!servers && <p className="quiet">Checking each server…</p>}
          {servers?.length === 0 && !error && <p className="quiet">No MCP servers are set up.</p>}
          <ul className="servers">
            {servers?.map((server) => <li key={server.name}><span>{server.name}</span><span>{server.state}</span></li>)}
          </ul>
          {servers?.some((server) => server.state.startsWith("Pending")) && <p className="quiet">A server that waits for approval still loads in this folder. Its tools ask first.</p>}
          {error && <p className="error" role="alert">{error}</p>}
          <div className="actions">
            <button type="button" className="btn" onClick={() => dialog.current?.close()}>Close</button>
          </div>
        </div>
      </dialog>
    </>
  );
}
