import { invoke } from "@tauri-apps/api/core";
import { useSyncExternalStore } from "react";

export type Provider = "claude" | "codex";
export type Who = { provider: Provider; name: string; label: string };
export type Connector = { id: string; name: string; about: string; state: string; url: string; kind: "connector" | "server" };
export const NAME: Record<Provider, string> = { claude: "Claude Code", codex: "Codex" };

type Entry = { items?: Connector[]; error?: string; loading: boolean };

// One list per account, kept for the whole run. The app fills it at start, so the screen opens with the lists in place.
const entries = new Map<string, Entry>();
const listeners = new Set<() => void>();
let version = 0;
const key = (provider: Provider, account: string) => `${provider}/${account}`;

function put(id: string, entry: Entry) {
  entries.set(id, entry);
  version += 1;
  listeners.forEach((tell) => tell());
}

export function loadConnectors(provider: Provider, account: string, again = false): Promise<void> {
  const id = key(provider, account);
  const now = entries.get(id);
  if (now?.loading || (now?.items && !again)) return Promise.resolve();
  put(id, { items: now?.items, loading: true });
  return invoke<Connector[]>("connectors", { provider, account })
    .then((items) => put(id, { items, loading: false }))
    .catch((reason) => put(id, { items: now?.items, error: String(reason), loading: false }));
}

/** The two providers load side by side. Inside one provider the accounts go one after another, so five accounts do not start five CLI processes at once. A slow provider does not hold the other back. */
export async function preloadConnectors(all: { provider: Provider; name: string }[]) {
  await Promise.all((["claude", "codex"] as const).map(async (provider) => {
    for (const one of all.filter((a) => a.provider === provider)) await loadConnectors(provider, one.name);
  }));
}

export function changeConnectors(provider: Provider, account: string, edit: (items: Connector[]) => Connector[]) {
  const now = entries.get(key(provider, account));
  if (now?.items) put(key(provider, account), { ...now, items: edit(now.items) });
}

export function useConnectors() {
  useSyncExternalStore((tell) => { listeners.add(tell); return () => { listeners.delete(tell); }; }, () => version);
  return (provider: Provider, account: string): Entry | undefined => entries.get(key(provider, account));
}
