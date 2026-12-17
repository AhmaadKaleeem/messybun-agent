export type Provider = "codex" | "claude";
export type Status = "planned" | "running" | "completed" | "failed" | "cancelled" | "interrupted" | "uncertain";

export type Task = {
  id: string;
  provider: Provider;
  account: string;
  model: string; // "" means the runtime default
  effort: string;
  project: string;
  prompt: string;
  output: string;
  session: string;
  error: string;
  status: Status;
  started?: number;
  ended?: number;
  chat?: string; // tasks with the same chat are one conversation
  steps?: string[]; // files read, searches and commands, in order
  plan?: { step: string; status: "pending" | "inProgress" | "completed" }[]; // live only
  decisions?: Record<number, Decision>; // by position of the proposed change in the answer
  restore?: string; // the checkpoint taken before the agent could change files
  restoreEnd?: string; // the checkpoint taken when the run ended
};

export type Decision = { kept: false } | { kept: true; before: string | null; after: string };

export type Account = { provider: Provider; name: string; home: string | null };

export const PROVIDER_NAME: Record<Provider, string> = { codex: "Codex", claude: "Claude Code" };

export const STATUS_TEXT: Record<Status, string> = {
  planned: "Not sent",
  running: "Working",
  completed: "Done",
  failed: "Didn't work",
  cancelled: "Stopped",
  interrupted: "Stopped early",
  uncertain: "Not sure it finished",
};

const KEY = "messy-bun.tasks.v1";

/** A task that was running when the app closed is never re-sent; it loads as interrupted. */
export function restore(raw: string | null): Task[] {
  try {
    const saved: unknown = JSON.parse(raw ?? "[]");
    if (!Array.isArray(saved)) return [];
    return saved
      .filter((task): task is Task =>
        typeof task?.id === "string" && typeof task.prompt === "string"
        && typeof task.account === "string"
        && typeof task.provider === "string" && Object.hasOwn(PROVIDER_NAME, task.provider)
        && typeof task.status === "string" && Object.hasOwn(STATUS_TEXT, task.status))
      .map((task) => (task.status === "running" ? { ...task, status: "interrupted" } : task));
  } catch {
    return [];
  }
}

export const accountLabel = (name: string) => (name === "default" ? "Main" : name);

export const chatOf = (task: Task) => task.chat ?? task.id;

/** History lives in the core. Chats saved by earlier versions are moved there once. */
export async function load(invoke: <T>(command: string, args?: Record<string, unknown>) => Promise<T>): Promise<Task[]> {
  const old = localStorage.getItem(KEY);
  if (old) {
    await invoke("import_tasks", { tasks: restore(old) });
    try {
      localStorage.setItem(`${KEY}.imported`, old);
      localStorage.removeItem(KEY);
    } catch (error) {
      // Keep the source if the archive cannot fit. SQLite remembers the completed import.
      if (!(error instanceof DOMException && error.name === "QuotaExceededError")) throw error;
    }
  }
  return invoke<Task[]>("list_tasks");
}

/** Why a turn failed, from the core's message and what the account check last said. */
export type Trouble = "missing" | "signedOut" | "timeout" | "folder" | "other";
export function trouble(error: string, account?: string): Trouble {
  if (/executable was not found/i.test(error)) return "missing";
  if (/timed out/i.test(error)) return "timeout";
  if (/project folder/i.test(error)) return "folder";
  // "Override is set. Native subscription required." is not a sign-in problem.
  if (/override is set/i.test(error)) return "other";
  if (account === "out" || /subscription required|not logged in|\/login|unauthori[sz]ed|authentication|invalid api key/i.test(error)) return "signedOut";
  return "other";
}
