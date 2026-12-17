export type Project = { path: string; instructions: string; trusted: number };
import { parse, type Edit } from "./edits";
import { type Account, type Decision, type Provider, type Task } from "./tasks";

export type Model = { id: string; name: string; efforts: string[] };
export type Limit = { label: string; used: number; resets: string | number | null };
export type Overview = { plan: string | null; models: Model[]; limits: Limit[] };
export type Review = { turn: Task; index: number; edit: Edit; decision?: Decision };

// Shown until the CLI reports its own list, or if it cannot: the aliases and effort levels its --help documents.
export const CLAUDE_EFFORTS = ["low", "medium", "high", "xhigh", "max"];
export const CLAUDE_MODELS: Model[] = ["opus", "sonnet", "haiku", "fable"].map((id) => ({
  id, name: id[0].toUpperCase() + id.slice(1), efforts: CLAUDE_EFFORTS,
}));
export const EFFORT_NAME: Record<string, string> = { minimal: "Minimal", low: "Low", medium: "Medium", high: "High", xhigh: "Extra high", max: "Maximum", ultra: "Ultra", persistent: "Persistent" };
export const EXAMPLES = ["Explain what this folder is about", "Find mistakes and fix them", "Summarise the documents here"];
export const PACKAGE: Record<Provider, string> = { claude: "Claude Code from Anthropic", codex: "Codex from OpenAI" };
export const INSTALL_URL: Record<Provider, string> = { claude: "https://code.claude.com/docs", codex: "https://developers.openai.com/codex/cli" };
/** What one account may do. Empty lists mean no limit. A higher priority comes first. */
export type Rule = { priority: number; group: string; projects: string[]; models: string[] };
export const NO_RULE: Rule = { priority: 0, group: "", projects: [], models: [] };
export type AccountState = "checking" | "in" | "out" | "apikey" | "unknown" | "error" | "missing";
export type Accounts = Record<string, { state: AccountState; message?: string }>;
export const STATE_TEXT: Record<AccountState, string> = {
  checking: "Checking…", in: "Signed in", out: "Not signed in", apikey: "Signed in. You pay for each use",
  unknown: "Could not tell. Try signing in again.", error: "Could not check just now.", missing: "Not installed on this computer",
};
export const FALLBACK_ACCOUNTS: Account[] = [
  { provider: "codex", name: "default", home: null },
  { provider: "claude", name: "default", home: null },
];

export const accountKey = (a: { provider: Provider; name?: string; account?: string }) => `${a.provider}/${a.name ?? a.account}`;
/** Lines the app itself adds after a turn that could change files. */
export const CHANGED = /^(Changed|Added|Removed) /;
export const folderName = (path: string) => path.replace(/[\\/]+$/, "").split(/[\\/]/).pop() || path;
export const stored = (key: string, fallback: string) => localStorage.getItem(key) ?? fallback;
export const reviews = (turn: Task): Review[] =>
  turn.status === "completed"
    ? parse(turn.output).edits.map((edit, index) => ({ turn, index, edit, decision: turn.decisions?.[index] }))
    : [];

/** `code`, **bold** and *emphasis* inside a line. Everything stays a React text node. */
