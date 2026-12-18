import type { ReactNode } from "react";
import type { Done } from "./commits-logic";

/** What every part of the Commits view shares with the dialog. */
export type Kit = {
  /** A command is running. */
  busy: boolean;
  /** Write commands are refused, because a run is changing files here. */
  locked: boolean;
  /** The key of the open confirm row, or "". */
  ask: string;
  setAsk: (key: string) => void;
  /** Runs one write command, reloads the view and shows the note. */
  act: (command: string, args: Record<string, unknown>, note: (done: Done) => string) => Promise<void>;
  /** The See button for a file with no commit, and its difference when open. */
  see: (path: string) => ReactNode;
};

export const when = (time: number) => new Date(time * 1000).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });
export const count = (n: number) => `${n} ${n === 1 ? "file" : "files"}`;

export function Difference({ text }: { text: string }) {
  if (!text) return <p className="quiet">Nothing to show for this file.</p>;
  // The lines before the first hunk are Git's own header. A new file has none.
  const all = text.split("\n");
  const first = all.findIndex((line) => line.startsWith("@@"));
  return (
    <pre className="diff">
      {all.slice(first + 1).map((line, at) => (
        <span key={at} className={line[0] === "+" ? "add" : line[0] === "-" ? "del" : undefined}>
          <i>{line.startsWith("@@") ? "" : line[0]}</i>{line.startsWith("@@") ? "…" : line.slice(1)}
        </span>
      ))}
    </pre>
  );
}

/** The confirm row: the effect and the way back, then the action and Not now. */
export function Confirm({ kit, say, action, onYes }: { kit: Kit; say: string; action: string; onYes: () => void }) {
  return (
    <p className="confirm-remove" role="alert">
      <span className="ask">{say}</span>
      <button type="button" className="btn primary" disabled={kit.busy || kit.locked} onClick={onYes}>{action}</button>
      <button type="button" className="quiet-btn" autoFocus onClick={() => kit.setAsk("")}>Not now</button>
    </p>
  );
}

/** A button that opens a confirm row with this key. */
export function Asks({ kit, id, label, name }: { kit: Kit; id: string; label: string; name: string }) {
  return (
    <button type="button" className="quiet-btn" disabled={kit.busy || kit.locked} aria-label={name}
      onClick={() => kit.setAsk(id)}>{label}</button>
  );
}
