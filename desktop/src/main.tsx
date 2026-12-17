import { Channel, invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useCallback, useEffect, useRef, useState, type FormEvent, type KeyboardEvent as ReactKeyboardEvent, type MouseEvent as ReactMouseEvent, type ReactNode, type SelectHTMLAttributes } from "react";
import { createRoot } from "react-dom/client";
import { Catalog } from "./catalog";
import { ContextMeter, LIMIT_KEY } from "./context";
import { Setup } from "./setup";
import { diff, DIRECT_RULES, EDIT_RULES, TRUSTED_RULES, parse, visible, type Edit } from "./edits";
import {
  accountLabel, chatOf, load, PROVIDER_NAME, STATUS_TEXT, trouble,
  type Account, type Decision, type Provider, type Task,
} from "./tasks";
import { blocks, linksAsText, type Block } from "./markdown";
import "./workspace.css";
import { History } from "./history";
import { Commits } from "./commits";
import { Commands } from "./commands";
import { useSignIn } from "./signin";

type Project = { path: string; instructions: string; trusted: number };
type Model = { id: string; name: string; efforts: string[] };
type Limit = { label: string; used: number; resets: string | number | null };
type Overview = { plan: string | null; models: Model[]; limits: Limit[] };
type Review = { turn: Task; index: number; edit: Edit; decision?: Decision };

// Shown until the CLI reports its own list, or if it cannot: the aliases and effort levels its --help documents.
const CLAUDE_EFFORTS = ["low", "medium", "high", "xhigh", "max"];
const CLAUDE_MODELS: Model[] = ["opus", "sonnet", "haiku", "fable"].map((id) => ({
  id, name: id[0].toUpperCase() + id.slice(1), efforts: CLAUDE_EFFORTS,
}));
const EFFORT_NAME: Record<string, string> = { minimal: "Minimal", low: "Low", medium: "Medium", high: "High", xhigh: "Extra high", max: "Maximum", ultra: "Ultra", persistent: "Persistent" };
const EXAMPLES = ["Explain what this folder is about", "Find mistakes and fix them", "Summarise the documents here"];
const PACKAGE: Record<Provider, string> = { claude: "Claude Code from Anthropic", codex: "Codex from OpenAI" };
const INSTALL_URL: Record<Provider, string> = { claude: "https://code.claude.com/docs", codex: "https://developers.openai.com/codex/cli" };
type AccountState = "checking" | "in" | "out" | "apikey" | "unknown" | "error" | "missing";
type Accounts = Record<string, { state: AccountState; message?: string }>;
const STATE_TEXT: Record<AccountState, string> = {
  checking: "Checking…", in: "Signed in", out: "Not signed in", apikey: "Signed in. You pay for each use",
  unknown: "Could not tell. Try signing in again.", error: "Could not check just now.", missing: "Not installed on this computer",
};
const FALLBACK_ACCOUNTS: Account[] = [
  { provider: "codex", name: "default", home: null },
  { provider: "claude", name: "default", home: null },
];

const ICONS = {
  stop: <rect x="7" y="7" width="10" height="10" rx="1.5" />,
  down: <path d="m7 10 5 5 5-5" />,
  min: <path d="M5 12h14" />,
  max: <rect x="5.5" y="5.5" width="13" height="13" />,
  close: <path d="m6 6 12 12M18 6 6 18" />,
};

function Icon({ name }: { name: keyof typeof ICONS }) {
  return (
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6"
      strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">{ICONS[name]}</svg>
  );
}

/** Our own title bar, so the window looks like one piece. */
function WindowControls() {
  return (
    <span className="controls">
      <button type="button" aria-label="Minimise" onClick={() => void getCurrentWindow().minimize()}><Icon name="min" /></button>
      <button type="button" aria-label="Maximise" onClick={() => void getCurrentWindow().toggleMaximize()}><Icon name="max" /></button>
      <button type="button" aria-label="Close" className="close" onClick={() => void getCurrentWindow().close()}><Icon name="close" /></button>
    </span>
  );
}

/** The native list and keyboard behaviour, with our own closed control. */
function Select({ className = "", ...props }: SelectHTMLAttributes<HTMLSelectElement>) {
  return <span className={`select ${className}`}><select {...props} /><Icon name="down" /></span>;
}

/** The bar is the browser's own gauge, so it is read out and turns colour near the end by itself. */
function LimitBar({ label, used, resets }: Limit) {
  const when = resets && new Date(resets).toLocaleString(undefined, { day: "numeric", month: "short", hour: "numeric", minute: "2-digit" });
  const percent = Math.round(used);
  return (
    <div className="limit">
      <span>{label} limit</span><span>{percent}% used</span>
      <meter min={0} max={100} low={75} high={90} optimum={0} value={percent} aria-label={`${label} limit`} />
      {when && <small>Resets {when}</small>}
    </div>
  );
}
const accountKey = (a: { provider: Provider; name?: string; account?: string }) => `${a.provider}/${a.name ?? a.account}`;
/** Lines the app itself adds after a turn that could change files. */
const CHANGED = /^(Changed|Added|Removed) /;
const folderName = (path: string) => path.replace(/[\\/]+$/, "").split(/[\\/]/).pop() || path;
const stored = (key: string, fallback: string) => localStorage.getItem(key) ?? fallback;
const reviews = (turn: Task): Review[] =>
  turn.status === "completed"
    ? parse(turn.output).edits.map((edit, index) => ({ turn, index, edit, decision: turn.decisions?.[index] }))
    : [];

/** `code`, **bold** and *emphasis* inside a line. Everything stays a React text node. */
function inline(text: string) {
  return text.split(/(`[^`\n]+`)/).flatMap((part, p) => part.startsWith("`")
    ? [<code key={p}>{part.slice(1, -1)}</code>]
    : linksAsText(part).split(/(\*\*[^*\n]+\*\*|(?<!\*)\*[^*\n]+\*(?!\*))/).map((bit, i) =>
      bit.startsWith("**") ? <strong key={`${p}-${i}`}>{bit.slice(2, -2)}</strong>
        : bit.startsWith("*") && bit.length > 2 ? <em key={`${p}-${i}`}>{bit.slice(1, -1)}</em> : bit));
}

function CopyButton({ text, label = "Copy" }: { text: string; label?: string }) {
  const [said, setSaid] = useState(label);
  const copy = () => navigator.clipboard.writeText(text).then(() => "Copied", () => "Could not copy")
    .then((result) => { setSaid(result); window.setTimeout(() => setSaid(label), 2000); });
  return <button type="button" className="quiet-btn" onClick={() => void copy()} aria-live="polite">{said}</button>;
}

/** Enough Markdown that a reader never sees raw symbols. */
function Markdown({ text }: { text: string }) {
  const render = (list: Block[]): ReactNode => list.map((block, key) => {
    switch (block.kind) {
      case "code": return <div key={key} className="code"><CopyButton text={block.text} /><pre tabIndex={0}><code>{block.text}</code></pre></div>;
      case "list": {
        const List = block.ordered ? "ol" : "ul";
        return <List key={key} start={block.ordered ? block.start : undefined}>{block.items.map((item, i) => <li key={i}>{inline(item)}</li>)}</List>;
      }
      case "table": {
        const [head, ...body] = block.rows;
        return (
          <div key={key} className="table" tabIndex={0}><table>
            <thead><tr>{head.map((cell, i) => <th key={i}>{inline(cell)}</th>)}</tr></thead>
            <tbody>{body.map((row, r) => <tr key={r}>{row.map((cell, i) => <td key={i}>{inline(cell)}</td>)}</tr>)}</tbody>
          </table></div>
        );
      }
      case "quote": return <blockquote key={key}>{render(block.blocks)}</blockquote>;
      case "heading": return <h2 key={key}>{inline(block.text)}</h2>;
      case "note": return <p key={key} className="aside-note">{block.text}</p>;
      default: return <p key={key}>{inline(block.text)}</p>;
    }
  });
  return <>{render(blocks(text))}</>;
}

const NOTE = "» "; // the same mark the core puts on a provider's own words
const PLAN_STATE = { pending: "waiting", inProgress: "working", completed: "done" };

/** The provider's task list, then what it did. The newest step is the one in progress. */
function Progress({ running, steps = [], plan = [] }: { running: boolean; steps?: string[]; plan?: Task["plan"] }) {
  const list = (lines: string[], live = running) => (
    <ol>
      {lines.map((line, i) => {
        if (line.startsWith(NOTE)) return <li key={i} className="note-line"><Markdown text={line.slice(NOTE.length)} /></li>;
        const state = live && i === lines.length - 1 ? "working" : "done";
        return <li key={i} className={state}>{line}<span className="sr-only">, {state}</span></li>;
      })}
    </ol>
  );
  const done = steps.filter((line) => !line.startsWith(NOTE)).length;
  return (
    <>
      {plan.length > 0 && (
        <ol className="plan" aria-label="Plan">
          {plan.map((item, i) => (
            <li key={i} className={running || item.status === "completed" ? PLAN_STATE[item.status] : "waiting"}>
              {item.step}<span className="sr-only">, {PLAN_STATE[item.status]}</span>
            </li>
          ))}
        </ol>
      )}
      {steps.length > 0 && (running
        ? <div className="steps">
            {steps.length > 5 && <details><summary>{steps.length - 5} earlier steps</summary>{list(steps.slice(0, -5), false)}</details>}
            {list(steps.slice(-5))}
          </div>
        : <details className="steps"><summary>{done} {done === 1 ? "step" : "steps"}{done < steps.length ? " and notes" : ""}</summary>{list(steps)}</details>)}
    </>
  );
}

/** Elapsed time, so a slow answer never looks frozen. */
function Waiting({ since, label }: { since: number; label: string }) {
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    const timer = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(timer);
  }, []);
  const seconds = Math.max(0, Math.floor((now - since) / 1000));
  return (
    <div className="running">
      <p>{label} <span>{Math.floor(seconds / 60)}:{String(seconds % 60).padStart(2, "0")}</span></p>
      <span className="progress" aria-hidden="true" />
    </div>
  );
}

type Draft = { provider: Provider; name: string };

function AccountsView({ accounts, states, overviews, draft, setDraft, nameOf, onRename, onCheck, onSignIn, onAdded, onRemoved, onClose }: {
  accounts: Account[]; states: Accounts; overviews: Record<string, Overview | null>; draft: Draft; setDraft: (draft: Draft) => void;
  nameOf: (provider: Provider, account: string) => string; onRename: (key: string, name: string) => void;
  onCheck: (account: Account) => void; onSignIn: (account: Account) => void; onAdded: (key: string) => Promise<void>; onRemoved: (key: string) => Promise<void>; onClose: () => void;
}) {
  const [error, setError] = useState("");
  const [renaming, setRenaming] = useState({ key: "", name: "" });
  const { provider, name } = draft;
  const [removing, setRemoving] = useState("");
  const [install, setInstall] = useState({ key: "", step: "" });
  async function startInstall(account: Account) {
    setInstall({ key: accountKey(account), step: "running" });
    setError("");
    try {
      await invoke("install_tool", { provider: account.provider });
      check(account);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setInstall({ key: "", step: "" });
    }
  }
  async function remove(account: Account) {
    try {
      await invoke("remove_account", { provider: account.provider, account: account.name });
      setError("");
      await onRemoved(accountKey(account));
    } catch (reason) {
      setError(String(reason));
    }
    setRemoving("");
  }
  const [versions, setVersions] = useState<Partial<Record<Provider, string>>>({});
  const readVersion = useCallback((provider: Provider) => {
    void invoke<string>("runtime_version", { provider })
      .then((version) => setVersions((known) => ({ ...known, [provider]: version })))
      .catch(() => setVersions((known) => ({ ...known, [provider]: undefined })));
  }, []);
  useEffect(() => {
    readVersion("codex");
    readVersion("claude");
  }, [readVersion]);
  function check(account: Account) {
    onCheck(account);
    readVersion(account.provider);
  }
  const rename = (event: FormEvent) => {
    event.preventDefault();
    onRename(renaming.key, renaming.name.trim());
    setRenaming({ key: "", name: "" });
  };

  async function add(event: FormEvent) {
    event.preventDefault();
    try {
      await invoke("add_account", { provider, name: name.trim() });
      setDraft({ provider, name: "" });
      setError("");
      await onAdded(`${provider}/${name.trim()}`);
    } catch (reason) {
      setError(String(reason));
    }
  }

  return (
    <div className="page">
      <div className="head"><h1 tabIndex={-1}>Accounts</h1><button type="button" className="btn" onClick={onClose}>Back to chat</button></div>
      <p className="quiet">Sign in with your own Codex or Claude account. You type your password on their page, and Messy Bun never sees it.</p>
      <ul className="rows">
        {accounts.map((account) => {
          const key = accountKey(account);
          const state = states[key]?.state ?? "checking";
          const missing = state === "missing";
          return (
            <li key={key} data-row={key}>
              {renaming.key === key ? (
                <form className="who-name rename" onSubmit={rename}>
                  <b>{PROVIDER_NAME[account.provider]}</b>
                  <input autoFocus aria-label="New name for this account" value={renaming.name} maxLength={32}
                    onChange={(event) => setRenaming({ key, name: event.target.value })}
                    onKeyDown={(event) => { if (event.key === "Escape") { event.stopPropagation(); setRenaming({ key: "", name: "" }); } }} />
                  <button type="submit" className="btn">Save name</button>
                </form>
              ) : (
                <span className="who-name"><b>{PROVIDER_NAME[account.provider]}</b><small>{nameOf(account.provider, account.name)}</small></span>
              )}
              {renaming.key !== key && <button type="button" className="quiet-btn" onClick={() => setRenaming({ key, name: nameOf(account.provider, account.name) })}>Rename</button>}
              <button type="button" className="quiet-btn" onClick={() => check(account)}>{missing ? "Check again" : "Check sign in"}</button>
              {missing && install.key !== key && <button type="button" className="btn" disabled={install.step === "running"} onClick={() => setInstall({ key, step: "ask" })}>Install</button>}
              {missing && install.key === key && install.step === "ask" && (
                <p className="confirm-remove" role="alert">
                  <span className="ask">This downloads {PACKAGE[account.provider]} with winget, the Windows installer. A window opens so you can watch it.</span>
                  <button type="button" className="btn primary" onClick={() => void startInstall(account)}>Install now</button>
                  <button type="button" className="quiet-btn" onClick={() => setInstall({ key: "", step: "" })}>Not now</button>
                </p>
              )}
              {install.key === key && install.step === "running" && (
                <p className="confirm-remove" role="status">Installing {PROVIDER_NAME[account.provider]}. Follow the instructions in the Windows installer.</p>
              )}
              {!missing && <button type="button" className="btn" onClick={() => onSignIn(account)}>{state === "in" ? "Sign in again" : "Sign in"}</button>}
              {account.name !== "default" && removing !== key && <button type="button" className="quiet-btn" onClick={() => setRemoving(key)}>Remove</button>}
              {removing === key && (
                <p className="confirm-remove" role="alert">
                  This deletes the sign in and the history {PROVIDER_NAME[account.provider]} kept for this account. Your chats here stay.
                  <button type="button" className="btn danger" onClick={() => void remove(account)}>Remove account</button>
                  <button type="button" className="quiet-btn" onClick={() => setRemoving("")}>Keep it</button>
                </p>
              )}
              <p className="quiet" role="status">
                {states[key]?.message ?? STATE_TEXT[state]}
                {!missing && versions[account.provider] && <span className="version">Version {versions[account.provider]!.match(/\d+(\.\d+)+/)?.[0] ?? versions[account.provider]}</span>}
                {missing && <>. Get it at <span className="url">{INSTALL_URL[account.provider]}</span> <CopyButton text={INSTALL_URL[account.provider]} label="Copy address" /></>}
              </p>
              {state === "in" && (
                <ul className="limits">
                  {overviews[accountKey(account)] === undefined ? <li>Checking limits…</li>
                    : !overviews[accountKey(account)]?.limits.length ? <li>Usage limits are not available right now</li>
                    : <>
                      {overviews[accountKey(account)]!.plan && <li className="plan">{overviews[accountKey(account)]!.plan} plan</li>}
                      {overviews[accountKey(account)]!.limits.map((limit, index) => <li key={index}><LimitBar {...limit} /></li>)}
                    </>}
                </ul>
              )}
            </li>
          );
        })}
      </ul>
      <h2>Add another account</h2>
      <form className="add-account" onSubmit={add}>
        <label>Service
          <Select value={provider} onChange={(event) => setDraft({ name, provider: event.target.value as Provider })}>
            <option value="codex">Codex</option>
            <option value="claude">Claude Code</option>
          </Select>
        </label>
        <label>Name for this account
          <input placeholder="For example Work" value={name} maxLength={32} aria-describedby="name-rule"
            pattern="[A-Za-z0-9_\-]+" title="Letters and numbers, without spaces" onChange={(event) => setDraft({ provider, name: event.target.value })} />
        </label>
        <button type="submit" className={name.trim() ? "btn primary" : "btn"} disabled={!name.trim()}>Add account</button>
      </form>
      <p className="quiet hint" id="name-rule">Use letters and numbers, without spaces.</p>
      {error && <p className="error" role="alert">{error}</p>}
    </div>
  );
}

/** Notes the person wants sent with every question about one folder. */
function Instructions({ folder, value, onSave }: { folder: string; value: string; onSave: (text: string) => Promise<void> }) {
  const [draft, setDraft] = useState(value);
  const [error, setError] = useState("");
  const dialog = useRef<HTMLDialogElement>(null);
  // Not a <form>: this sits inside the composer's form, and forms cannot nest.
  async function submit() {
    try {
      await onSave(draft);
      dialog.current?.close();
    } catch (reason) {
      setError(String(reason));
    }
  }
  return (
    <>
      <button type="button" className="quiet-btn" onClick={() => { setDraft(value); setError(""); dialog.current?.showModal(); }}>
        {value ? "Instructions added" : "Instructions"}
      </button>
      <dialog ref={dialog} className="instructions" aria-labelledby="instructions-title"
        onKeyDown={(event) => { if (event.key === "Escape") event.stopPropagation(); }}>
        <div className="body">
          <h2 id="instructions-title">Instructions for {folderName(folder)}</h2>
          <textarea aria-labelledby="instructions-title" rows={8} maxLength={8000} value={draft}
            placeholder="For example, keep answers short" onChange={(event) => setDraft(event.target.value)} />
          <p className="quiet">Sent with every question about this folder.</p>
          {error && <p className="error" role="alert">{error}</p>}
          <div className="actions">
            <button type="button" className="btn" onClick={() => dialog.current?.close()}>Cancel</button>
            <button type="button" className="btn primary" onClick={() => void submit()}>Save</button>
          </div>
        </div>
      </dialog>
    </>
  );
}

/** Asks what to do with a folder in the left list. Files on disk are never touched. */
function RemoveFolder({ name, error, onHide, onDelete, onClose }: { name: string; error: string; onHide: () => void; onDelete: () => void; onClose: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => { dialog.current?.showModal(); }, []);
  return (
    <dialog ref={dialog} className="instructions" aria-labelledby="remove-title" onClose={onClose}
      onKeyDown={(event) => { if (event.key === "Escape") event.stopPropagation(); }}>
      <div className="body">
        <h2 id="remove-title">Remove {name}?</h2>
        <p>Your files are never touched.</p>
        <p><b>Remove from list</b> hides it. Its chats, instructions and version history stay saved, and come back when you add the folder again.</p>
        <p><b>Delete saved data</b> erases its chats, instructions, notes and version history from Messy Bun. This cannot be undone.</p>
        {error && <p className="error" role="alert">{error}</p>}
        <div className="actions">
          <button type="button" className="btn" autoFocus onClick={onClose}>Keep it</button>
          <button type="button" className="btn" onClick={onHide}>Remove from list</button>
          <button type="button" className="btn danger" onClick={onDelete}>Delete saved data</button>
        </div>
      </div>
    </dialog>
  );
}

type Ask = { id: string; run: string; action: string; rememberable: boolean; reason: string | null; folder: string; provider: Provider };

/** A question a provider is waiting on. Nothing runs until it is answered. */
function AskCard({ ask, onAnswer }: { ask: Ask; onAnswer: (allow: boolean, always: boolean) => void }) {
  return (
    <div className="ask" role="alertdialog" aria-label={`${PROVIDER_NAME[ask.provider]} asks to act`}>
      <p>{PROVIDER_NAME[ask.provider]} asks to do this in {folderName(ask.folder)}</p>
      {ask.reason && <p className="said">{ask.reason}</p>}
      <pre tabIndex={0}>{ask.action}</pre>
      <div className="actions">
        <button type="button" className="btn" onClick={() => onAnswer(false, false)}>Deny</button>
        {ask.rememberable && <button type="button" className="btn" title="Only this exact text in this folder" onClick={() => onAnswer(true, true)}>Always allow this</button>}
        <button type="button" className="btn primary" onClick={() => onAnswer(true, false)}>Allow once</button>
      </div>
    </div>
  );
}

const POLICY_NOTE: Record<number, string> = {
  1: "Your setup loads here. It asks before it changes anything.",
  2: "Your setup loads here. It changes and deletes files in this folder without asking. It asks for the rest.",
  3: "Full access. Nothing asks. It can change anything you can change on this computer.",
};

function TrustFolder({ name, level, onTrust, onClose }: { name: string; level: number; onTrust: () => void; onClose: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => dialog.current?.showModal(), []);
  const full = level === 3;
  return (
    <dialog ref={dialog} className="instructions" aria-labelledby="trust-title" onClose={onClose}>
      <div className="body">
        <h2 id="trust-title">{full ? `Give full access from ${name}?` : `Do you trust ${name}?`}</h2>
        <p>Claude Code and Codex will load your own setup here, with your skills, plugins, servers, hooks and the files in this folder that configure them.</p>
        {full ? (
          <p className="error">They run any command and change or delete any file on this computer without asking. A hostile file or web page can steer them. The checkpoint covers this folder only.</p>
        ) : (
          <>
            <p>{level === 2 ? "They change and delete files in this folder without asking. They ask for the rest." : "They ask before an action your own rules do not already allow."} Your hooks and allowed tools run without asking.</p>
            <p className="quiet">An action you allow can change anything you can change on this computer. Trust only folders you know.</p>
          </>
        )}
        <div className="actions">
          <button type="button" className="btn" autoFocus onClick={() => dialog.current?.close()}>Cancel</button>
          <button type="button" className={full ? "btn danger" : "btn primary"} onClick={() => { onTrust(); dialog.current?.close(); }}>{full ? "Give full access" : "Trust this folder"}</button>
        </div>
      </div>
    </dialog>
  );
}

function ChangeCard({ review, position, busy, error, onKeep, onReject, onUndo, onAskAgain }: {
  review: Review; position: string; busy: string; error: string;
  onKeep: (event: ReactMouseEvent) => void; onReject: (event: ReactMouseEvent) => void;
  onUndo: (event: ReactMouseEvent) => void; onAskAgain: () => void;
}) {
  const { edit, decision } = review;
  const lines = diff(edit.old, edit.new);
  const count = (kind: string) => lines.filter((line) => line.kind === kind).length;
  const file = visible(edit.file);
  const key = `${review.turn.id}:${review.index}`;
  const doing = (action: string) => busy === `${key}:${action}`;
  const toFile = <span className="sr-only"> to {file}</span>;
  // A held Enter must not press a second decision.
  const noRepeat = (event: ReactKeyboardEvent) => { if (event.key === "Enter" && event.repeat) event.preventDefault(); };
  const failed = error && (
    <>
      <p className="error" role="alert">{error}</p>
      <button type="button" className="quiet-btn ask" onClick={onAskAgain}>Ask again</button>
    </>
  );
  const extra = <>{!edit.old && <span className="quiet">new file</span>}{position && <span className="quiet">{position}</span>}</>;
  const added = count("add"), removed = count("del");
  return (
    <article className={decision ? "change done" : "change"} data-key={key} tabIndex={-1} aria-label={`Change to ${file}`}>
      {decision ? (
        <>
          <header>
            <span className="state">{decision.kept ? <>The change to <b>{file}</b> is saved.</> : <><b>{file}</b> was not changed.</>}</span>
            {extra}
            <button type="button" className="link back" disabled={!!busy} onKeyDown={noRepeat} onClick={onUndo}>
              {doing("undo") ? "Undoing…" : decision.kept ? "Undo" : "Look again"}{toFile}
            </button>
          </header>
          {failed && <div className="decide">{failed}</div>}
        </>
      ) : (
        <>
          <header><b>{file}</b>{extra}<span className="counts">{added} {added === 1 ? "line" : "lines"} added, {removed} removed</span></header>
          <pre className="diff">{lines.map((line, i) => (
            <span key={i} className={line.kind}><i>{line.kind === "add" ? "+" : line.kind === "del" ? "−" : " "}</i>{visible(line.text)}{"\n"}</span>
          ))}</pre>
          <div className="decide">
            <p className="wait">Waiting for you</p>
            <button type="button" className="btn primary keep" disabled={!!busy} onKeyDown={noRepeat} onClick={onKeep}>
              {doing("keep") ? "Saving…" : <>Keep this change{toFile}</>}
            </button>
            <button type="button" className="btn" disabled={!!busy} onKeyDown={noRepeat} onClick={onReject}>Don't change{toFile}</button>
            {failed || <p>Your file only changes if you press Keep.</p>}
          </div>
        </>
      )}
    </article>
  );
}

function Workspace() {
  const [tasks, setTasks] = useState<Task[]>([]); // newest first
  const [chat, setChat] = useState<string | null>(null);
  const [view, setView] = useState<"chat" | "accounts">("chat");
  useEffect(() => {
    const saved = Number(localStorage.getItem(LIMIT_KEY));
    if (saved) void invoke("set_autocompact", { tokens: saved }).catch(() => {});
  }, []);
  const [accounts, setAccounts] = useState<Account[]>(FALLBACK_ACCOUNTS);
  const [accountsError, setAccountsError] = useState("");
  const [codexModels, setCodexModels] = useState<Record<string, Model[]>>({});
  // "" until the person picks one. The old key was written without being asked, so its default does not count.
  const [target, setTarget] = useState(() => stored("messy-bun.chosen-account", stored("messy-bun.account", "").replace(/^codex\/default$/, "")));
  const [model, setModel] = useState("");
  const [effort, setEffort] = useState("");
  // The folder and account the person let change files. Never remembered after closing.
  const [editsFor, setEditsFor] = useState("");
  const [project, setProject] = useState(() => stored("messy-bun.project", ""));
  const [asks, setAsks] = useState<Ask[]>([]);
  const [trusting, setTrusting] = useState({ path: "", level: 0 });
  const [prompt, setPrompt] = useState("");
  const [search, setSearch] = useState("");
  const [projects, setProjects] = useState<Project[]>([]);
  // Folders taken off the list. Their chats and notes stay saved until deleted.
  const [hidden, setHidden] = useState<string[]>(() => { try { return JSON.parse(stored("messy-bun.hidden-folders", "[]")) as string[]; } catch { return []; } });
  useEffect(() => localStorage.setItem("messy-bun.hidden-folders", JSON.stringify(hidden)), [hidden]);
  const [removing, setRemoving] = useState({ path: "", error: "" });
  const [saved, setSaved] = useState(true);
  const [notice, setNotice] = useState("");
  const [busy, setBusy] = useState("");
  const [deleting, setDeleting] = useState("");
  const [changeErrors, setChangeErrors] = useState<Record<string, string>>({});
  const promptRef = useRef<HTMLTextAreaElement>(null);
  const searchRef = useRef<HTMLInputElement>(null);
  const threadRef = useRef<HTMLDivElement>(null);
  const pinned = useRef(true);
  const appRef = useRef<HTMLDivElement>(null);
  const boxRef = useRef<HTMLFormElement>(null);
  const sentAt = useRef(0);
  const decidedAt = useRef(0);
  const decidedSpot = useRef({ x: -99, y: -99 });
  const wasRunning = useRef(false);
  const checking = useRef(new Set<string>());
  const [away, setAway] = useState(false);
  const [states, setStates] = useState<Accounts>({});
  const [draft, setDraft] = useState<Draft>({ provider: "codex", name: "" });
  // Names the person gave their accounts. The profile folder keeps its own name.
  const [names, setNames] = useState<Record<string, string>>(() => {
    try { return JSON.parse(stored("messy-bun.account-names", "{}")) as Record<string, string>; } catch { return {}; }
  });
  useEffect(() => localStorage.setItem("messy-bun.account-names", JSON.stringify(names)), [names]);
  const nameOf = (provider: Provider, account: string) => names[`${provider}/${account}`] || accountLabel(account);
  // null means the CLI could not say.
  const [overviews, setOverviews] = useState<Record<string, Overview | null>>({});
  const asking = useRef(new Set<string>());
  function loadOverview(provider: Provider, name: string) {
    const key = accountKey({ provider, name });
    if (asking.current.has(key)) return;
    asking.current.add(key);
    void invoke<Overview>(provider === "claude" ? "claude_overview" : "codex_usage", { account: name })
      .catch(() => null)
      .then((seen) => { asking.current.delete(key); setOverviews((known) => ({ ...known, [key]: seen ?? null })); });
  }
  const [stopping, setStopping] = useState("");
  const [announce, setAnnounce] = useState("");
  const [focusOn, setFocusOn] = useState(""); // a selector to focus after the next render

  const turns = tasks.filter((task) => chatOf(task) === chat).reverse();
  const latest = turns[turns.length - 1];
  const running = latest?.status === "running";
  const folder = turns[0]?.project ?? project;
  const stateOf = (a: Account) => states[accountKey(a)]?.state;
  const unusable = (a: Account) => stateOf(a) === "missing" || stateOf(a) === "out";
  // Unchosen: move off an account that cannot answer to the first signed-in one.
  const ready = (a: Account) => stateOf(a) === "in" || stateOf(a) === "apikey";
  const account = accounts.find((a) => accountKey(a) === target)
    ?? (unusable(accounts[0]) ? accounts.find((a) => stateOf(a) === "in" || stateOf(a) === "apikey") : undefined)
    ?? accounts[0];
  const scope = `${folder.trim()}|${accountKey(account)}`;
  const level = projects.find((p) => p.path === folder)?.trusted ?? 0;
  const trusted = level > 0;
  const edits = !trusted && account.provider === "claude" && editsFor === scope;
  const accountProblem = unusable(account)
    ? `${PROVIDER_NAME[account.provider]} is not ${stateOf(account) === "missing" ? "installed" : "signed in"}. Choose another account or see Accounts.` : "";
  const claudeModels = overviews[accountKey(account)]?.models;
  const models = account.provider === "claude" ? (claudeModels?.length ? claudeModels : CLAUDE_MODELS) : codexModels[account.name] ?? [];
  const efforts = models.find((m) => m.id === model)?.efforts ?? (account.provider === "claude" ? CLAUDE_EFFORTS : []);

  // Every change in the chat, in the order proposed: a decided card never moves from under the pointer.
  const all = turns.flatMap(reviews);
  const pending = all.filter((r) => !r.decision).length;
  const waiting = tasks.flatMap(reviews).filter((r) => !r.decision);

  const starting = view === "chat" && !turns.length;

  const patch = (id: string, change: (task: Task) => Partial<Task>) =>
    setTasks((list) => list.map((task) => (task.id === id ? { ...task, ...change(task) } : task)));

  async function refreshAccounts() {
    try {
      setAccounts(await invoke<Account[]>("list_accounts"));
      setAccountsError("");
    } catch {
      setAccountsError("Open Messy Bun as a desktop app to use your accounts.");
    }
  }

  useEffect(() => { void refreshAccounts(); }, []);
  const refreshProjects = () => invoke<Project[]>("list_projects").then(setProjects);
  useEffect(() => { void refreshProjects().catch(() => undefined); }, []);
  const unsaved = () => setSaved(false);
  useEffect(() => {
    void load(invoke)
      .then((earlier) => setTasks((list) => [...list, ...earlier.filter((old) => !list.some((task) => task.id === old.id))]))
      .catch(unsaved);
  }, []);
  useEffect(() => { if (target) localStorage.setItem("messy-bun.chosen-account", target); }, [target]);
  useEffect(() => localStorage.setItem("messy-bun.project", project), [project]);

  // Codex reports models per account; ask once per account, keep the default if it cannot answer.
  useEffect(() => {
    if (account.provider !== "codex" || codexModels[account.name]) return;
    void invoke<Model[]>("codex_models", { account: account.name })
      .then((list) => setCodexModels((known) => ({ ...known, [account.name]: list })))
      .catch(() => undefined);
  }, [account.provider, account.name, codexModels]);

  useEffect(() => {
    if (states[accountKey(account)]?.state === "in" && overviews[accountKey(account)] === undefined) {
      loadOverview(account.provider, account.name);
    }
  }, [account.provider, account.name, overviews, states]);

  async function checkAccount(a: Account) {
    const key = accountKey(a);
    if (checking.current.has(key)) return;
    checking.current.add(key);
    // Keep the last answer on screen while asking again.
    setStates((known) => (known[key] && !known[key].message ? known : { ...known, [key]: { state: "checking" } }));
    let state: AccountState;
    try {
      const result = await invoke<string>("account_status", { provider: a.provider, account: a.name });
      state = ({ "native subscription": "in", "signed in": "in", "signed out": "out", "API key": "apikey" } as Record<string, AccountState>)[result] ?? "unknown";
    } catch (reason) {
      state = trouble(String(reason)) === "missing" ? "missing" : "error";
    }
    checking.current.delete(key);
    setStates((known) => ({ ...known, [key]: { state } }));
    if (state === "in") loadOverview(a.provider, a.name);
  }
  const signing = useSignIn<Account>({
    name: (a) => (nameOf(a.provider, a.name) === "Main" ? PROVIDER_NAME[a.provider] : `${PROVIDER_NAME[a.provider]}, ${nameOf(a.provider, a.name)}`),
    copy: (url) => <CopyButton text={url} label="Copy link" />,
    onDone: (a) => void checkAccount(a),
  });
  const lookingAtAccounts = starting || view === "accounts" || !!accountProblem;
  useEffect(() => {
    if (!lookingAtAccounts) return;
    const checkAll = () => accounts.forEach((a) => void checkAccount(a));
    checkAll();
    window.addEventListener("focus", checkAll);
    return () => window.removeEventListener("focus", checkAll);
  }, [lookingAtAccounts, accounts]);

  // Below 700px the whole window scrolls, so "the latest" is the end of the chat just above the composer.
  const narrow = () => matchMedia("(max-width: 700px)").matches;
  const gap = () => threadRef.current!.getBoundingClientRect().bottom
    - (appRef.current!.getBoundingClientRect().bottom - (boxRef.current?.offsetHeight ?? 0));
  function toLatest() {
    const pane = threadRef.current;
    if (!pane) return;
    if (narrow()) appRef.current!.scrollTop += gap();
    else pane.scrollTop = pane.scrollHeight;
  }
  function onScroll() {
    const pane = threadRef.current;
    if (!pane) return;
    pinned.current = narrow() ? gap() < 80 : pane.scrollHeight - pane.scrollTop - pane.clientHeight < 80;
    // Never float a button over a change that is being decided.
    const bottom = boxRef.current?.getBoundingClientRect().top ?? innerHeight;
    const reading = [...pane.querySelectorAll(".change:not(.done)")].some((card) => {
      const box = card.getBoundingClientRect();
      return box.top < bottom && box.bottom > 0;
    });
    setAway(!pinned.current && !reading);
  }
  // Follow the stream only while the reader is already at the bottom.
  useEffect(() => {
    if (turns.length && pinned.current) toLatest();
  }, [latest?.output, latest?.status, chat, view]);

  // Stop turns back into Send when the run ends; do not leave the keyboard on nothing.
  useEffect(() => {
    if (wasRunning.current && !running && document.activeElement === document.body) promptRef.current?.focus({ preventScroll: true });
    wasRunning.current = running;
  }, [running]);

  useEffect(() => {
    if (!focusOn) return;
    const target = document.querySelector<HTMLElement>(focusOn);
    target?.focus({ preventScroll: true });
    target?.scrollIntoView({ block: "nearest" });
    setFocusOn("");
  }, [focusOn]);

  // A chat belongs to one folder, so another folder starts a new chat.
  function switchFolder(path: string) {
    const leaving = chat && path !== folder;
    if (leaving) newChat();
    setProject(path);
    setHidden((list) => list.filter((p) => p !== path));
    void invoke("open_project", { path }).then(refreshProjects).catch(() => undefined);
    setNotice(leaving ? `Started a new chat for ${folderName(path)}. Your earlier chat is in the list.` : "");
  }
  const recent = [...new Set([folder, ...projects.map((p) => p.path)].filter((path) => path.trim() && (path === folder || !hidden.includes(path))))].slice(0, 8);
  // The full path only when two folders share a name.
  const folderLabel = (path: string) => (recent.filter((p) => folderName(p) === folderName(path)).length > 1 ? path : folderName(path));

  async function chooseFolder() {
    try {
      const picked = await invoke<string | null>("pick_folder");
      if (!picked) return "";
      switchFolder(picked);
      return picked;
    } catch {
      setNotice("Choosing a folder only works in the desktop app.");
      return "";
    }
  }

  async function setTrust(path: string, level: number) {
    try {
      await invoke("open_project", { path });
      await invoke("trust_folder", { path, level });
      await refreshProjects();
    } catch (reason) {
      setNotice(String(reason));
    }
  }

  function answer(ask: Ask, allow: boolean, always: boolean) {
    setAsks((list) => list.filter((a) => a.id !== ask.id));
    void invoke("answer_approval", { id: ask.id, allow, always }).catch((reason) => setNotice(String(reason)));
  }

  async function send() {
    if (running) {
      setNotice("Still working. Press Stop to ask something else.");
      return;
    }
    const question = prompt.trim();
    let where = folder.trim();
    if (!question) {
      if (!where) return void chooseFolder();
      setNotice("Type your question first.");
      promptRef.current?.focus();
      return;
    }
    // No folder yet: choose it, then send without a second press.
    if (!where) where = await chooseFolder();
    if (!where) {
      setNotice((now) => now || "Choose a folder first, then press Send.");
      return;
    }
    setNotice("");
    setDeleting("");
    setPrompt("");
    // Not through focusOn: scrolling the sticky composer "into view" would stop the page following.
    promptRef.current?.focus({ preventScroll: true });
    const id = crypto.randomUUID();
    const turn: Task = {
      id, chat: chat ?? id, provider: account.provider, account: account.name, model, effort,
      project: where, prompt: question, output: "", session: "", error: "", status: "running", started: Date.now(),
    };
    setTasks((list) => [turn, ...list]);
    setChat(turn.chat!);
    pinned.current = true;
    setAway(false);
    sentAt.current = Date.now();
    setAnnounce(`Question sent to ${PROVIDER_NAME[turn.provider]}.`);
    let output = "";
    const onOutput = new Channel<string>();
    onOutput.onmessage = (delta) => {
      output += delta;
      patch(id, (t) => ({ output: t.output + delta }));
    };
    const onStep = new Channel<string>();
    onStep.onmessage = (line) => patch(id, (t) => ({ steps: [...(t.steps ?? []), line] }));
    const onPlan = new Channel<Task["plan"]>();
    onPlan.onmessage = (plan) => patch(id, () => ({ plan }));
    const onAsk = new Channel<Omit<Ask, "folder" | "provider">>();
    onAsk.onmessage = (ask) => {
      setAsks((list) => [...list, { ...ask, folder: turn.project, provider: turn.provider }]);
      setAnnounce(`${PROVIDER_NAME[turn.provider]} is asking to act.`);
    };
    // The saved setting decides, as it does in the app core.
    const trust = !!projects.find((p) => p.path === where)?.trusted;
    try {
      const session = await invoke<string>("run_task", {
        id, chat: turn.chat, question, provider: turn.provider, account: turn.account, model, effort, project: turn.project,
        prompt: `${trust ? TRUSTED_RULES : edits ? DIRECT_RULES : EDIT_RULES}\n\nQuestion: ${question}`,
        edits,
        onOutput, onStep, onPlan, onAsk,
      });
      patch(id, () => ({ session, status: "completed", ended: Date.now() }));
      const count = parse(output).edits.length;
      setAnnounce(count ? `Answer ready, ${count} ${count === 1 ? "change" : "changes"} to check.` : "Answer ready.");
    } catch (reason) {
      const cancelled = reason === "cancelled";
      patch(id, () => ({
        status: cancelled ? "cancelled" : "failed", error: cancelled ? "" : String(reason), ended: Date.now(),
      }));
      setAnnounce(cancelled ? "Stopped." : "That did not work. The reason is in the chat.");
      // The account check says whether this was a sign-in or install problem.
      if (!cancelled) void checkAccount({ provider: turn.provider, name: turn.account, home: null });
    }
    setAsks((list) => list.filter((a) => a.run !== id));
    // The run used some of the limit.
    loadOverview(turn.provider, turn.account);
    setNotice((now) => (now.startsWith("Still working") ? "" : now));
  }

  function stop() {
    // A double-click on Send must not land on Stop.
    if (Date.now() - sentAt.current < 500 || stopping === latest.id) return;
    setStopping(latest.id);
    void invoke("cancel_task", { id: latest.id });
  }

  // Put a question back in the composer without losing anything already typed.
  function reuse(text: string) {
    setPrompt((now) => (now.trim() ? `${now}\n${text}` : text));
    setFocusOn("#prompt");
  }

  const reviewKey = (r: Review) => `${r.turn.id}:${r.index}`;
  const decide = (r: Review, decision?: Decision, persist = true) => {
    decidedAt.current = Date.now();
    const decisions = { ...tasks.find((t) => t.id === r.turn.id)?.decisions };
    if (decision) decisions[r.index] = decision;
    else delete decisions[r.index];
    patch(r.turn.id, () => ({ decisions }));
    if (persist) void invoke("save_decisions", { id: r.turn.id, index: r.index, skipped: decision?.kept === false }).catch(unsaved);
  };
  // A repeat click must never decide about a file. Cards shrink once decided, so another card's button can
  // arrive under a pointer that has not moved: that spot stays dead for a few seconds.
  const tooSoon = (event: ReactMouseEvent) => {
    const since = Date.now() - decidedAt.current;
    const last = decidedSpot.current;
    const sameSpot = event.detail > 0 && Math.hypot(event.clientX - last.x, event.clientY - last.y) < 8;
    if (event.detail > 1 || since < 500 || (sameSpot && since < 3000)) return true;
    decidedSpot.current = event.detail > 0 ? { x: event.clientX, y: event.clientY } : { x: -99, y: -99 };
    return false;
  };

  const card = (key: string) => `[data-key="${key}"]`;
  // Focus lands on a card, never on a button, so pressing Enter again changes no file.
  function focusAfter(r: Review) {
    const at = all.findIndex((other) => reviewKey(other) === reviewKey(r));
    const next = [...all.slice(at + 1), ...all.slice(0, at)].find((other) => !other.decision);
    setFocusOn(card(reviewKey(next ?? r)));
  }

  async function change(r: Review, action: "keep" | "undo", run: () => Promise<Decision | undefined>) {
    setBusy(`${reviewKey(r)}:${action}`);
    setChangeErrors((errors) => ({ ...errors, [reviewKey(r)]: "" }));
    try {
      decide(r, await run(), false);
      setAnnounce(action === "keep" ? `Saved ${visible(r.edit.file)}.` : `Put ${visible(r.edit.file)} back.`);
      if (action === "keep") focusAfter(r);
      else setFocusOn(card(reviewKey(r)));
    } catch (reason) {
      setChangeErrors((errors) => ({ ...errors, [reviewKey(r)]: String(reason) }));
      setFocusOn(card(reviewKey(r)));
    } finally {
      setBusy("");
    }
  }
  const keep = (r: Review) => change(r, "keep", async () => {
    const { before, after, recorded } = await invoke<{ before: string | null; after: string; recorded: boolean }>("apply_change", {
      run: r.turn.id, index: r.index, project: r.turn.project, file: r.edit.file, old: r.edit.old, new: r.edit.new,
    });
    if (!recorded) unsaved();
    return { kept: true, before, after };
  });
  const undo = (r: Review) => {
    if (r.decision?.kept) {
      void change(r, "undo", async () => {
        const recorded = await invoke<boolean>("undo_change", { run: r.turn.id, index: r.index, project: r.turn.project, file: r.edit.file });
        if (!recorded) unsaved();
        return undefined;
      });
    } else {
      decide(r);
      setFocusOn(card(reviewKey(r)));
    }
  };
  const reject = (r: Review) => {
    decide(r, { kept: false });
    setChangeErrors((errors) => ({ ...errors, [reviewKey(r)]: "" }));
    setAnnounce(`${visible(r.edit.file)} was not changed.`);
    focusAfter(r);
  };

  function newChat() {
    setView("chat");
    setChat(null);
    setNotice("");
    setDeleting("");
    setFocusOn("#prompt");
  }
  function open(id: string) {
    setView("chat");
    setChat(id);
    setDeleting("");
    pinned.current = true;
    setAway(false);
  }
  function showChange(key: string) {
    pinned.current = false;
    setFocusOn(card(key));
  }
  function openWaiting() {
    // The first open change of this chat if it has one, else of the chat that does.
    const first = all.find((r) => !r.decision) ?? waiting[0];
    if (chatOf(first.turn) !== chat || view !== "chat") open(chatOf(first.turn));
    showChange(reviewKey(first));
  }
  function openAccounts(key = "") {
    setView("accounts");
    setDeleting("");
    setFocusOn(key ? `[data-row="${key}"] button:last-of-type` : ".page h1");
  }
  function closeAccounts() {
    setView("chat");
    setFocusOn("#prompt");
  }
  function cancelDelete() {
    setDeleting("");
    setFocusOn(".delete");
  }
  function deleteChat() {
    void invoke("delete_chat", { chat }).catch(unsaved);
    setTasks((list) => list.filter((task) => chatOf(task) !== chat));
    setChat(null);
    setDeleting("");
    setAnnounce("Chat deleted.");
    setFocusOn("#prompt");
  }

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        if (deleting) return cancelDelete();
        if (view === "accounts") closeAccounts();
        return;
      }
      if (!event.ctrlKey || event.altKey) return;
      const action = {
        n: newChat,
        k: () => searchRef.current?.focus(),
        p: () => void chooseFolder(),
        ",": () => openAccounts(),
      }[event.key.toLowerCase()];
      if (!action) return;
      event.preventDefault();
      action();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  // One plain sentence and one next step for each kind of failure.
  function failure(turn: Task) {
    const key = accountKey(turn);
    const state = states[key]?.state;
    const kind = trouble(turn.error, state);
    const name = PROVIDER_NAME[turn.provider];
    const absent = kind === "missing" && !(state === "in" || state === "out" || state === "apikey");
    const sentence = {
      missing: absent ? `${name} is not installed on this computer.` : `${name} is installed now.`,
      signedOut: `${name} is not signed in for this account.`,
      timeout: `${name} took too long to answer, so the request was stopped.`,
      folder: "Messy Bun could not open the folder for this chat.",
      other: "Something went wrong before the answer finished.",
    }[kind];
    return (
      <div className="error">
        {kind === "missing" && !absent ? <p className="quiet">{sentence}</p> : <p><b>{sentence}</b></p>}
        {absent && <p className="quiet">Get it at <span className="url">{INSTALL_URL[turn.provider]}</span> <CopyButton text={INSTALL_URL[turn.provider]} label="Copy address" /></p>}
        <div className="actions">
          {absent && (
            <button type="button" className="btn" onClick={() => void checkAccount({ provider: turn.provider, name: turn.account, home: null })}>
              {state === "checking" ? "Checking…" : "Check again"}
            </button>
          )}
          {kind === "signedOut" && <button type="button" className="btn" onClick={() => openAccounts(key)}>Sign in</button>}
          {kind === "folder" && <button type="button" className="btn" onClick={() => void chooseFolder()}>Choose folder</button>}
          <button type="button" className="btn" onClick={() => reuse(turn.prompt)}>Try again</button>
        </div>
        <details><summary>Technical details</summary><p>{turn.error}</p></details>
      </div>
    );
  }

  const onPromptKey = (event: ReactKeyboardEvent) => {
    if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
      event.preventDefault();
      void send();
    }
  };

  // Each saved folder is an environment with its own chats, newest activity first.
  const groups = new Map<string, { id: string; title: string; note: string }[]>();
  if (!search) for (const p of projects) if (!hidden.includes(p.path)) groups.set(p.path, []);
  const seen = new Set<string>();
  for (const task of tasks) {
    const id = chatOf(task);
    if (seen.has(id)) continue;
    seen.add(id);
    const own = tasks.filter((t) => chatOf(t) === id);
    const title = own[own.length - 1].prompt;
    if (!own.some((t) => `${t.prompt}\n${t.output}`.toLowerCase().includes(search.toLowerCase()))) continue;
    const note = task.status === "running" ? `${PROVIDER_NAME[task.provider]} is working`
      : waiting.some((r) => chatOf(r.turn) === id) ? "Waiting for your answer" : task.status === "completed" ? "" : STATUS_TEXT[task.status];
    if (hidden.includes(task.project)) continue;
    groups.set(task.project, [...(groups.get(task.project) ?? []), { id, title, note }]);
  }
  const leave = (path: string) => {
    if (path === folder) { if (chat) newChat(); setProject(""); }
    setRemoving({ path: "", error: "" });
  };
  async function deleteEnvironment(path: string) {
    try {
      await invoke("delete_project", { path });
      leave(path);
      setHidden((list) => list.filter((p) => p !== path));
      setTasks((list) => list.filter((task) => task.project !== path));
      await refreshProjects();
    } catch (reason) {
      setRemoving({ path, error: String(reason) });
    }
  }
  // A new chat inside one environment.
  function startIn(path: string) {
    newChat();
    setProject(path);
    setHidden((list) => list.filter((p) => p !== path));
    void invoke("open_project", { path }).then(refreshProjects).catch(() => undefined);
  }

  // Where the question is asked, like an environment picker.
  const folderPick = (
    <span className="where">
      <span className="join">{starting ? "In" : "in"}</span>
      <Select aria-label="Folder" title={folder || "Choose a folder (Ctrl+P)"} value={folder.trim() ? folder : ""}
        onChange={(event) => (event.target.value === "+" ? void chooseFolder() : switchFolder(event.target.value))}>
        {!folder.trim() && <option value="" hidden>Choose a folder</option>}
        {recent.map((path) => <option key={path} value={path}>{folderLabel(path)}</option>)}
        <option value="+">{recent.length ? "Open another folder…" : "Open a folder…"}</option>
      </Select>
      {folder.trim() && (
        <>
          <Instructions folder={folder} value={projects.find((p) => p.path === folder)?.instructions ?? ""}
            onSave={async (instructions) => {
              await invoke("set_instructions", { path: folder, instructions });
              await refreshProjects();
            }} />
          <History folder={folder} name={folderName(folder)} />
          <Commits folder={folder} name={folderName(folder)} />
          <Commands key={folder} folder={folder} name={folderName(folder)} />
          {trusted && <Setup key={`setup ${folder}`} folder={folder} name={folderName(folder)}
            accounts={{ claude: account.provider === "claude" ? account.name : "default", codex: account.provider === "codex" ? account.name : "default" }} />}
        </>
      )}
    </span>
  );

  return (
    <div className="app" ref={appRef} onScroll={onScroll}>
      <p className="sr-only" role="status">{announce}</p>
      <header className="bar" data-tauri-drag-region>
        <span className="brand" data-tauri-drag-region><img src="/mark.png" alt="" data-tauri-drag-region /><b data-tauri-drag-region>Messy Bun</b></span>
        {!saved && <span className="error">Your history could not be saved</span>}
        {waiting.length > 0 && (
          <button type="button" className="waiting" onClick={openWaiting}>
            {waiting.length} {waiting.length === 1 ? "change" : "changes"} waiting for you
          </button>
        )}
        <WindowControls />
      </header>

      <nav aria-label="Chats">
        <button type="button" className="item new" onClick={newChat}>New chat<kbd>Ctrl N</kbd></button>
        <button type="button" className="item" onClick={() => void chooseFolder()}>Add folder</button>
        <Catalog accounts={{ claude: account.provider === "claude" ? account.name : "default", codex: account.provider === "codex" ? account.name : "default" }}
          all={accounts.map((a) => ({ provider: a.provider, name: a.name, label: nameOf(a.provider, a.name) }))}
          folder={folder && trusted ? folder : undefined} />
        <label className="search">
          <input ref={searchRef} type="search" aria-label="Search chats (Ctrl+K)" placeholder="Search chats" value={search}
            onChange={(event) => setSearch(event.target.value)} />
          {!search && <kbd>Ctrl K</kbd>}
        </label>
        <div className="list">
          {[...groups].map(([path, rows]) => (
            <section key={path} className="env" aria-current={path === folder && view === "chat"}>
              <h2>
                <button type="button" className="env-name" title={path} onClick={() => startIn(path)}>{folderLabel(path)}</button>
                <button type="button" className="env-act" aria-label={`New chat in ${folderLabel(path)}`} title="New chat here" onClick={() => startIn(path)}>
                  <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3.5v9M3.5 8h9" /></svg>
                </button>
                <button type="button" className="env-act env-remove" aria-label={`Remove ${folderLabel(path)}`} title="Remove" onClick={() => setRemoving({ path, error: "" })}>
                  <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg>
                </button>
              </h2>
              {rows.map((row) => (
                <button key={row.id} type="button" className="item" aria-current={row.id === chat} onClick={() => open(row.id)}>
                  <span>{row.title}{row.note && <small>{row.note}</small>}</span>
                </button>
              ))}
            </section>
          ))}
          {!groups.size && <p className="quiet">{search ? "No chat matches." : "Your chats will be listed here."}</p>}
        </div>
        <section className="who-list" aria-label="Your accounts">
          <ul>
            {accounts.map((a) => (
              <li key={accountKey(a)}>
                <b>{PROVIDER_NAME[a.provider]}</b><span>{nameOf(a.provider, a.name)}</span>
                {/* Only the fullest window, so the sidebar stays short. */}
                {!!overviews[accountKey(a)]?.limits.length && (
                  <LimitBar {...overviews[accountKey(a)]!.limits.reduce((most, next) => (next.used > most.used ? next : most))} />
                )}
              </li>
            ))}
          </ul>
          <button type="button" className="link" aria-current={view === "accounts"} onClick={() => openAccounts()}>Rename or add accounts</button>
        </section>
      </nav>
      {removing.path && (
        <RemoveFolder name={folderName(removing.path)} error={removing.error}
          onHide={() => { setHidden((list) => [...list, removing.path]); leave(removing.path); }}
          onDelete={() => void deleteEnvironment(removing.path)}
          onClose={() => setRemoving({ path: "", error: "" })} />
      )}

      <main data-start={starting}>
        {view === "accounts" ? (
          <AccountsView accounts={accounts} states={states} overviews={overviews} draft={draft} setDraft={setDraft} onClose={closeAccounts}
            nameOf={nameOf} onRename={(key, name) => setNames((known) => ({ ...known, [key]: name }))}
            onCheck={(a) => void checkAccount(a)} onSignIn={signing.start}
            onAdded={async (key) => { await refreshAccounts(); openAccounts(key); }}
            onRemoved={async (key) => { setNames(({ [key]: _gone, ...rest }) => rest); await refreshAccounts(); }} />
        ) : (
          <>
            <div className="thread" ref={threadRef} onScroll={onScroll}
              // A decided card shrinks, so the second half of a double-click could land on bare page and drop the focus.
              onMouseDown={(event) => { if (Date.now() - decidedAt.current < 500) event.preventDefault(); }}>
              {!turns.length ? (
                <h1 className="sr-only">What would you like help with?</h1>
              ) : (
                <>
                  <div className="chat-head" onMouseDown={(event) => {
                    // A double-click on "Delete chat" must not take focus off "Keep chat".
                    if (deleting && !(event.target as Element).closest("button")) event.preventDefault();
                  }}>
                    {!running && (deleting === chat ? (
                      // Its own left-aligned lines, so a second click where "Delete chat" was hits nothing.
                      <div className="confirm" role="group" aria-labelledby="confirm-text">
                        <p id="confirm-text">Delete this chat? You won't be able to undo its changes after.</p>
                        <button type="button" className="btn" autoFocus onClick={cancelDelete}>Keep chat</button>
                        <button type="button" className="btn danger" onClick={deleteChat}>Delete</button>
                      </div>
                    ) : (
                      <button type="button" className="quiet-btn delete" onClick={() => setDeleting(chat!)}>Delete chat</button>
                    ))}
                  </div>
                  {turns.map((turn, at) => {
                    const answer = parse(turn.output, turn.status === "completed" || turn.status === "running");
                    const Question = at ? "h2" : "h1";
                    return (
                      <section key={turn.id} className="turn">
                        <Question className="you" data-long={turn.prompt.length > 160}>{turn.prompt}</Question>
                        <p className="who">
                          <b>{PROVIDER_NAME[turn.provider]}</b>
                          <span>{nameOf(turn.provider, turn.account)} account{turn.model && `, ${turn.model}`}{turn.started && `, ${new Date(turn.started).toLocaleString(undefined, { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" })}`}</span>
                        </p>
                        {turn.status !== "running" && turn.steps?.some((line) => CHANGED.test(line)) && (
                          <div className="changed">
                            <p>These files changed while it worked. Open History to compare or undo.</p>
                            <ul>{turn.steps.filter((line) => CHANGED.test(line)).map((line, i) => <li key={i}>{line}</li>)}</ul>
                          </div>
                        )}
                        <Progress running={turn.status === "running"} steps={turn.steps} plan={turn.plan} />
                        <div className="answer">
                          {/* The change itself sits under the answer, so the line pointing to it is dropped. */}
                          <Markdown text={answer.text.replace(/^\*Change to .+ is in the review panel\.\*$/gm, "")} />
                        </div>
                        {reviews(turn).map((r) => (
                          <ChangeCard key={reviewKey(r)} review={r} position={all.length > 1 ? `${all.findIndex((o) => reviewKey(o) === reviewKey(r)) + 1} of ${all.length}` : ""}
                            busy={busy} error={changeErrors[reviewKey(r)] ?? ""}
                            onKeep={(e) => { if (!tooSoon(e)) void keep(r); }} onReject={(e) => { if (!tooSoon(e)) reject(r); }} onUndo={(e) => { if (!tooSoon(e)) undo(r); }}
                            onAskAgain={() => reuse(`Please propose the change to ${r.edit.file} again. It could not be saved. ${changeErrors[reviewKey(r)]}`)} />
                        ))}
                        {turn.status === "running" && <Waiting since={turn.started ?? Date.now()}
                          label={answer.writing ? "Writing a change…" : answer.text ? `${PROVIDER_NAME[turn.provider]} is answering…` : `Waiting for ${PROVIDER_NAME[turn.provider]}…`} />}
                        {turn.status === "cancelled" && <p className="quiet">Stopped.</p>}
                        {turn.status === "interrupted" && <p className="quiet">The app was closed before this finished. It was not sent again.</p>}
                        {turn.status === "uncertain" && <p className="quiet">The app was closed before this finished, so it may have done part of the work. Check your files. It was not sent again.</p>}
                        {(turn.status === "interrupted" || turn.status === "uncertain") && (
                          <button type="button" className="quiet-btn" onClick={() => reuse(turn.prompt)}>Ask again</button>
                        )}
                        {turn.status === "planned" && <p className="quiet">This was never sent.</p>}
                        {turn.status === "failed" && failure(turn)}
                      </section>
                    );
                  })}
                </>
              )}
            </div>

            <form className="box" ref={boxRef} onSubmit={(event) => { event.preventDefault(); void send(); }}>
              {away && turns.length > 0 && (
                <button type="button" className="btn latest" onClick={() => { pinned.current = true; setAway(false); toLatest(); }}>
                  <Icon name="down" />Jump to latest
                </button>
              )}
              {asks.map((ask) => <AskCard key={ask.id} ask={ask} onAnswer={(allow, always) => answer(ask, allow, always)} />)}
              {starting && folderPick}
              <label className="sr-only" htmlFor="prompt">Your question</label>
              <textarea id="prompt" ref={promptRef} rows={starting ? 2 : 1} value={prompt} placeholder={turns.length ? "Ask another question" : "Ask about your files"}
                onChange={(event) => setPrompt(event.target.value)} onKeyDown={onPromptKey} />
              <div className="row">
                <div className="picks">
                  <Select aria-label="Who should answer" value={accountKey(account)}
                    onChange={(event) => { setTarget(event.target.value); setModel(""); setEffort(""); }}>
                    {accounts.map((a) => <option key={accountKey(a)} value={accountKey(a)}>{PROVIDER_NAME[a.provider]}, {nameOf(a.provider, a.name)}</option>)}
                  </Select>
                  {starting && <span className="join">will answer with</span>}
                  <Select aria-label="Model" value={model} onChange={(event) => { setModel(event.target.value); setEffort(""); }}>
                    <option value="">automatic model</option>
                    {models.map((m) => <option key={m.id} value={m.id}>{m.name}</option>)}
                  </Select>
                  {efforts.length > 0 && (
                    <>
                      {starting && <span className="join">and</span>}
                      <Select aria-label="How hard to think" value={effort} onChange={(event) => setEffort(event.target.value)}>
                        <option value="">automatic effort</option>
                        {efforts.map((e) => <option key={e} value={e}>{EFFORT_NAME[e] ?? e} effort</option>)}
                      </Select>
                    </>
                  )}
                  {folder.trim() && (
                    <Select aria-label="What it may do with your files" value={trusted ? String(level) : edits ? "direct" : ""} disabled={running}
                      onChange={(event) => {
                        const next = event.target.value;
                        const asked = Number(next) || 0;
                        // Trusting a folder, and turning off every question, are both confirmed.
                        if (asked && (!trusted || asked === 3)) return void setTrusting({ path: folder, level: asked });
                        if (asked) return void setTrust(folder, asked);
                        if (trusted) void setTrust(folder, 0);
                        setEditsFor(next ? scope : "");
                      }}>
                      <option value="">suggests changes</option>
                      {account.provider === "claude" && <option value="direct">changes files itself</option>}
                      <option value="1">asks for approval</option>
                      <option value="2">asks when needed</option>
                      <option value="3">never asks</option>
                    </Select>
                  )}
                  {!starting && folderPick}
                  {!starting && chat && trusted && account.provider === "claude" && <ContextMeter account={account.name} folder={folder} chat={chat} busy={running} />}
                </div>
                {running
                  ? <button key="stop" type="button" className="btn send" aria-disabled={stopping === latest.id} onClick={stop}><Icon name="stop" />{stopping === latest.id ? "Stopping…" : "Stop"}</button>
                  : <button key="send" type="submit" className={prompt.trim() ? "btn primary send" : "btn send"}>Send</button>}
              </div>
              <p className="note" role="status">{notice || accountsError || accountProblem
                || (edits ? "Claude Code will change files here without asking. A checkpoint is saved first. Files your Git ignores are not in it."
                  : trusted ? POLICY_NOTE[level] : "")}</p>
            </form>
            {starting && (
              <div className="start">
                {accountProblem && (
                  <ul className="fix">
                    <li>
                      <button type="button" className="btn" onClick={() => (stateOf(account) === "out" ? signing.start(account) : openAccounts(accountKey(account)))}>
                        {stateOf(account) === "out" ? "Sign in" : "How to install"}
                      </button>
                    </li>
                  </ul>
                )}
                <div className="could">
                  <p>You could ask</p>
                  <div className="examples">
                    {EXAMPLES.map((example) => (
                      <button key={example} type="button" onClick={() => { setPrompt(example); promptRef.current?.focus(); }}>{example}</button>
                    ))}
                  </div>
                </div>
                {!edits && !trusted && <p className="safe">Nothing in your files changes until you say yes.</p>}
              </div>
            )}
          </>
        )}
      </main>

      {trusting.path && <TrustFolder name={folderName(trusting.path)} level={trusting.level}
        onTrust={() => void setTrust(trusting.path, trusting.level)} onClose={() => setTrusting({ path: "", level: 0 })} />}
      {signing.dialog}
    </div>
  );
}

createRoot(document.getElementById("root")!).render(<Workspace />);
