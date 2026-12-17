import { useEffect, useRef, useState, type KeyboardEvent as ReactKeyboardEvent, type MouseEvent as ReactMouseEvent } from "react";
import { diff, visible } from "./edits";
import { load, PROVIDER_NAME, type Provider } from "./tasks";
import { Review, folderName } from "./shared";
import { Waiting } from "./ui";

export function Instructions({ folder, value, onSave }: { folder: string; value: string; onSave: (text: string) => Promise<void> }) {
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
export function RemoveFolder({ name, error, onHide, onDelete, onClose }: { name: string; error: string; onHide: () => void; onDelete: () => void; onClose: () => void }) {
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

export type Ask = { id: string; run: string; action: string; rememberable: boolean; reason: string | null; folder: string; provider: Provider };

/** A question a provider is waiting on. Nothing runs until it is answered. */
export function AskCard({ ask, onAnswer }: { ask: Ask; onAnswer: (allow: boolean, always: boolean) => void }) {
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

export const POLICY_NOTE: Record<number, string> = {
  1: "Your setup loads here. It asks before it changes anything.",
  2: "Your setup loads here. It changes and deletes files in this folder without asking. It asks for the rest.",
  3: "Full access. Nothing asks. It can change anything you can change on this computer.",
};

export function TrustFolder({ name, level, onTrust, onClose }: { name: string; level: number; onTrust: () => void; onClose: () => void }) {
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
            <p className="quiet">If you do not trust it, they only read and suggest. You decide each change.</p>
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

export function ChangeCard({ review, position, busy, error, onKeep, onReject, onUndo, onAskAgain }: {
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
  const extra = <>{!edit.old && !edit.op && <span className="quiet">new file</span>}{position && <span className="quiet">{position}</span>}</>;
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
          <header><b>{file}</b>{extra}{!edit.op && <span className="counts">{added} {added === 1 ? "line" : "lines"} added, {removed} removed</span>}</header>
          {edit.op === "delete" && <p>This file will be deleted. Undo brings it back.</p>}
          {edit.op === "rename" && <p>This file will be renamed to <b>{visible(edit.to ?? "")}</b>. Undo moves it back.</p>}
          {!edit.op && <pre className="diff">{lines.map((line, i) => (
            <span key={i} className={line.kind}><i>{line.kind === "add" ? "+" : line.kind === "del" ? "−" : " "}</i>{visible(line.text)}{"\n"}</span>
          ))}</pre>}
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

