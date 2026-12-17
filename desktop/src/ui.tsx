import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState, type ReactNode, type SelectHTMLAttributes } from "react";
import { type Task } from "./tasks";
import { blocks, linksAsText, type Block } from "./markdown";
import { Limit } from "./shared";

export const ICONS = {
  stop: <rect x="7" y="7" width="10" height="10" rx="1.5" />,
  down: <path d="m7 10 5 5 5-5" />,
  min: <path d="M5 12h14" />,
  max: <rect x="5.5" y="5.5" width="13" height="13" />,
  close: <path d="m6 6 12 12M18 6 6 18" />,
};

export function Icon({ name }: { name: keyof typeof ICONS }) {
  return (
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6"
      strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">{ICONS[name]}</svg>
  );
}

/** Our own title bar, so the window looks like one piece. */
export function WindowControls() {
  return (
    <span className="controls">
      <button type="button" aria-label="Minimise" onClick={() => void getCurrentWindow().minimize()}><Icon name="min" /></button>
      <button type="button" aria-label="Maximise" onClick={() => void getCurrentWindow().toggleMaximize()}><Icon name="max" /></button>
      <button type="button" aria-label="Close" className="close" onClick={() => void getCurrentWindow().close()}><Icon name="close" /></button>
    </span>
  );
}

/** The native list and keyboard behaviour, with our own closed control. */
export function Select({ className = "", ...props }: SelectHTMLAttributes<HTMLSelectElement>) {
  return <span className={`select ${className}`}><select {...props} /><Icon name="down" /></span>;
}

/** The bar is the browser's own gauge, so it is read out and turns colour near the end by itself. */
export function LimitBar({ label, used, resets }: Limit) {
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
export function inline(text: string) {
  return text.split(/(`[^`\n]+`)/).flatMap((part, p) => part.startsWith("`")
    ? [<code key={p}>{part.slice(1, -1)}</code>]
    : linksAsText(part).split(/(\*\*[^*\n]+\*\*|(?<!\*)\*[^*\n]+\*(?!\*))/).map((bit, i) =>
      bit.startsWith("**") ? <strong key={`${p}-${i}`}>{bit.slice(2, -2)}</strong>
        : bit.startsWith("*") && bit.length > 2 ? <em key={`${p}-${i}`}>{bit.slice(1, -1)}</em> : bit));
}

export function CopyButton({ text, label = "Copy" }: { text: string; label?: string }) {
  const [said, setSaid] = useState(label);
  const copy = () => navigator.clipboard.writeText(text).then(() => "Copied", () => "Could not copy")
    .then((result) => { setSaid(result); window.setTimeout(() => setSaid(label), 2000); });
  return <button type="button" className="quiet-btn" onClick={() => void copy()} aria-live="polite">{said}</button>;
}

/** Enough Markdown that a reader never sees raw symbols. */
export function Markdown({ text }: { text: string }) {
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

export const NOTE = "» "; // the same mark the core puts on a provider's own words
export const PLAN_STATE = { pending: "waiting", inProgress: "working", completed: "done" };

/** The provider's task list, then what it did. The newest step is the one in progress. */
export function Progress({ running, steps = [], plan = [] }: { running: boolean; steps?: string[]; plan?: Task["plan"] }) {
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
export function Waiting({ since, label }: { since: number; label: string }) {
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

