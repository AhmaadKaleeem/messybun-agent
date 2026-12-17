import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState, type FormEvent } from "react";
import { PROVIDER_NAME, type Account, type Provider } from "./tasks";
import { Accounts, INSTALL_URL, NO_RULE, Overview, PACKAGE, Rule, STATE_TEXT, accountKey, folderName } from "./shared";
import { CopyButton, LimitBar, Select } from "./ui";

export type Draft = { provider: Provider; name: string };

export function AccountsView({ accounts, rules, folders, onRules, states, overviews, draft, setDraft, nameOf, onRename, onCheck, onSignIn, onAdded, onRemoved, onClose }: {
  accounts: Account[]; rules: Record<string, Rule>; folders: string[]; onRules: () => Promise<void>; states: Accounts; overviews: Record<string, Overview | null>; draft: Draft; setDraft: (draft: Draft) => void;
  nameOf: (provider: Provider, account: string) => string; onRename: (key: string, name: string) => void;
  onCheck: (account: Account) => void; onSignIn: (account: Account) => void; onAdded: (key: string) => Promise<void>; onRemoved: (key: string) => Promise<void>; onClose: () => void;
}) {
  const [error, setError] = useState("");
  const [renaming, setRenaming] = useState({ key: "", name: "" });
  const { provider, name } = draft;
  const [removing, setRemoving] = useState("");
  const [limits, setLimits] = useState<{ key: string; rule: Rule; models: string } | null>(null);
  async function saveLimits(account: Account) {
    if (!limits) return;
    try {
      const models = limits.models.split(",").map((m) => m.trim()).filter(Boolean);
      await invoke("set_account_rules", { provider: account.provider, account: account.name, priority: limits.rule.priority, group: limits.rule.group.trim(), projects: limits.rule.projects, models });
      setError("");
      setLimits(null);
      await onRules();
    } catch (reason) {
      setError(String(reason));
    }
  }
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
              {limits?.key !== key && <button type="button" className="quiet-btn" onClick={() => setLimits({ key, rule: rules[key] ?? NO_RULE, models: (rules[key] ?? NO_RULE).models.join(", ") })}>Order and limits</button>}
              {account.name !== "default" && removing !== key && <button type="button" className="quiet-btn" onClick={() => setRemoving(key)}>Remove</button>}
              {removing === key && (
                <p className="confirm-remove" role="alert">
                  This deletes the sign in and the history {PROVIDER_NAME[account.provider]} kept for this account. Your chats here stay.
                  <button type="button" className="btn danger" onClick={() => void remove(account)}>Remove account</button>
                  <button type="button" className="quiet-btn" onClick={() => setRemoving("")}>Keep it</button>
                </p>
              )}
              {limits?.key === key && (
                <form className="limits-form" onSubmit={(event) => { event.preventDefault(); void saveLimits(account); }}>
                  <label>Order
                    <input type="number" min={-1000} max={1000} value={limits.rule.priority} aria-describedby={`order-${key}`}
                      onChange={(event) => setLimits({ ...limits, rule: { ...limits.rule, priority: Number(event.target.value) || 0 } })} />
                  </label>
                  <label>Group
                    <input value={limits.rule.group} maxLength={32} placeholder="For example Team"
                      onChange={(event) => setLimits({ ...limits, rule: { ...limits.rule, group: event.target.value } })} />
                  </label>
                  <fieldset>
                    <legend>Only these folders. Leave all unticked for any folder.</legend>
                    {folders.map((path) => (
                      <label key={path} className="tick">
                        <input type="checkbox" checked={limits.rule.projects.includes(path)}
                          onChange={(event) => setLimits({ ...limits, rule: { ...limits.rule, projects: event.target.checked ? [...limits.rule.projects, path] : limits.rule.projects.filter((p) => p !== path) } })} />
                        {folderName(path)}
                      </label>
                    ))}
                  </fieldset>
                  <label>Only these models, separated by commas. Leave empty for any model.
                    <input value={limits.models} onChange={(event) => setLimits({ ...limits, models: event.target.value })} />
                  </label>
                  <p className="quiet" id={`order-${key}`}>A higher order number comes first in the lists.</p>
                  <button type="submit" className="btn primary">Save limits</button>
                  <button type="button" className="quiet-btn" onClick={() => setLimits(null)}>Cancel</button>
                </form>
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
