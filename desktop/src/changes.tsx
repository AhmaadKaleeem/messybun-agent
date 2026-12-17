import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { diff, hunks, quoteOf, visible, type Note } from "./edits";
import type { Task } from "./tasks";

type Changed = { path: string; from: string | null; change: "added" | "removed" | "changed" | "renamed"; before: string | null; after: string | null; text: boolean };
type Overview = { files: Changed[]; more: number };

const KIND = { added: "Added", removed: "Removed", changed: "Changed", renamed: "Renamed" };
const plural = (n: number, one: string) => `${n} ${one}${n === 1 ? "" : "s"}`;

/** The files an agent changed on its own, with the lines that changed, an undo for each and a place for comments. */
export function ChangesPanel({ turn, notes, onNotes, onEnd }: { turn: Task; notes: Note[]; onNotes: (next: Note[]) => void; onEnd: (id: string) => void }) {
  const [overview, setOverview] = useState<Overview>();
  const [error, setError] = useState("");
  const [said, setSaid] = useState("");
  const [busy, setBusy] = useState("");
  const [writing, setWriting] = useState("");
  const [draft, setDraft] = useState("");
  const chat = turn.chat ?? turn.id;

  async function load(until = turn.restoreEnd) {
    try {
      setOverview(await invoke<Overview>("review_changes", { project: turn.project, id: turn.restore, until }));
      setError("");
    } catch (reason) {
      setError(String(reason));
    }
  }
  useEffect(() => { if (turn.restore && turn.status !== "running") void load(); }, [turn.restore, turn.restoreEnd, turn.status]);

  async function undo(file: Changed) {
    setBusy(file.path);
    setSaid("");
    try {
      // Both sides of a rename go back together.
      const files = [file.path, ...(file.from ? [file.from] : [])];
      const done = await invoke<{ skipped: { path: string; reason: string }[] }>("restore_checkpoint", { project: turn.project, id: turn.restore, files });
      setSaid(done.skipped.length
        ? done.skipped.map((s) => `${visible(s.path)} was not undone. ${s.reason}.`).join(" ")
        : `The change to ${visible(file.path)} is undone.`);
      // The review now compares with the folder as it is after the undo.
      const end = await invoke<string | null>("end_review", { project: turn.project, run: turn.id });
      if (end) onEnd(end);
      await load(end ?? turn.restoreEnd);
    } catch (reason) {
      setError(String(reason));
    }
    setBusy("");
  }

  if (!turn.restore || turn.status === "running") return null;
  if (error) return <p className="error" role="alert">{error}</p>;
  if (!overview) return null;
  if (!overview.files.length) return said ? <p className="quiet" role="status">{said}</p> : null;

  return (
    <section className="changed review" aria-label="Files changed while it worked">
      <p>These changes are already in your folder. Undo any you do not want. A checkpoint is saved before each undo.</p>
      {said && <p className="quiet" role="status">{said}</p>}
      {overview.files.map((file) => {
        const name = visible(file.path);
        const lines = file.text ? diff(file.before ?? "", file.after ?? "") : [];
        const added = lines.filter((l) => l.kind === "add").length, removed = lines.filter((l) => l.kind === "del").length;
        let at = 0;
        return (
          <article className="change" key={file.path} aria-label={`Change to ${name}`}>
            <header>
              <b>{name}</b>
              <span className="quiet">{file.change === "renamed" ? `Renamed from ${visible(file.from ?? "")}` : KIND[file.change]}</span>
              {file.text && <span className="counts">{plural(added, "line")} added, {removed} removed</span>}
            </header>
            {file.text && !added && !removed ? (
              <p className="quiet">{file.change === "renamed" ? "The content is the same. Only the name changed." : "The text is the same. Only line endings or file settings changed."}</p>
            ) : file.text ? (
              <div className="diff">
                {hunks(lines).map((row, i) => {
                  if ("skipped" in row) { at += row.skipped; return <span key={i} className="fold">{plural(row.skipped, "unchanged line")}</span>; }
                  if (row.kind !== "del") at++;
                  const line = row.kind === "del" ? null : at;
                  const id = `${file.path}:${i}`;
                  const mine = notes.filter((n) => n.chat === chat && n.file === file.path && n.line === line && n.quote === quoteOf(row.text));
                  const place = line ? `line ${line}` : "a removed line";
                  return (
                    <div key={i}>
                      <span className={row.kind}>
                        {row.kind === "same"
                          ? <i> </i>
                          : <button type="button" className="mark" aria-label={`Comment on ${place} of ${name}`} onClick={() => { setWriting(id); setDraft(""); }}>{row.kind === "add" ? "+" : "−"}</button>}
                        {visible(row.text)}
                      </span>
                      {mine.map((note, j) => (
                        <p className="note" key={j}>
                          <b>Your comment</b> {note.text}
                          <button type="button" className="link" onClick={() => onNotes(notes.filter((n) => n !== note))}>Remove comment<span className="sr-only"> on {place} of {name}</span></button>
                        </p>
                      ))}
                      {writing === id && (
                        <form className="note-form" onSubmit={(event) => {
                          event.preventDefault();
                          if (!draft.trim()) return;
                          onNotes([...notes, { chat, file: file.path, line, quote: quoteOf(row.text), text: draft.trim() }]);
                          setWriting("");
                        }}>
                          <label>Comment on {place}
                            <textarea rows={2} maxLength={500} autoFocus value={draft} onChange={(event) => setDraft(event.target.value)} />
                          </label>
                          <button type="submit" className="btn primary" disabled={!draft.trim()}>Add comment</button>
                          <button type="button" className="quiet-btn" onClick={() => setWriting("")}>Cancel</button>
                        </form>
                      )}
                    </div>
                  );
                })}
              </div>
            ) : (
              <p className="quiet">This file is not text, or it is too large to show here. Open History to compare it.</p>
            )}
            <div className="decide">
              <button type="button" className="btn" disabled={!!busy} onClick={() => void undo(file)}>
                {busy === file.path ? "Undoing…" : <>Undo<span className="sr-only"> change to {name}</span></>}
              </button>
            </div>
          </article>
        );
      })}
      {overview.more > 0 && <p className="quiet">{plural(overview.more, "more file")} changed. Open History to see them.</p>}
    </section>
  );
}
