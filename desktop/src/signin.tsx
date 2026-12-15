import { type ReactNode, useCallback, useRef, useState } from "react";
import { Channel, invoke } from "@tauri-apps/api/core";

type Account = { provider: "codex" | "claude"; name: string };

/** Sign in without leaving the app: the password is typed on the provider's page, in the browser. */
export function useSignIn<A extends Account>({ name, copy, onDone }: {
  name: (account: A) => string; copy: (url: string) => ReactNode; onDone: (account: A) => void;
}) {
  const [now, setNow] = useState<{ account: A; url: string; error: string }>();
  // Only the latest attempt may change the window.
  const attempt = useRef(0);
  const show = useCallback((dialog: HTMLDialogElement | null) => { if (dialog && !dialog.open) dialog.showModal(); }, []);

  function start(account: A) {
    const mine = ++attempt.current;
    const current = () => mine === attempt.current;
    const page = new Channel<string>();
    page.onmessage = (url) => { if (current()) setNow({ account, url, error: "" }); };
    setNow({ account, url: "", error: "" });
    invoke("sign_in", { provider: account.provider, account: account.name, page })
      .then(() => {
        onDone(account);
        if (current()) setNow(undefined);
      })
      .catch((reason) => { if (current()) setNow({ account, url: "", error: String(reason) }); });
  }
  function cancel() {
    attempt.current++;
    void invoke("cancel_task", { id: "sign-in" });
    if (now) onDone(now.account);
    setNow(undefined);
  }

  const dialog = now && (
    <dialog ref={show} className="instructions signin" aria-labelledby="signin-title" onCancel={(event) => { event.preventDefault(); cancel(); }}>
      <div className="body">
        <h2 id="signin-title">Sign in to {name(now.account)}</h2>
        {now.error ? <p className="error" role="alert">{now.error}</p> : (
          <p role="status">{now.url || now.account.provider === "claude" ? "Finish signing in on the page in your browser. This closes by itself." : "Getting the sign in page…"}</p>
        )}
        <p className="quiet">You type your password on their page. Messy Bun never sees it.</p>
        {now.account.provider === "claude" && (
          <>
            {now.account.name === "default" && (
              <p className="quiet">Page did not open? Open a terminal, type <code>claude auth login</code> and press Enter.</p>
            )}
            <p className="quiet">Using an API key or a work account? Set it up in Claude Code and Messy Bun will use it.</p>
          </>
        )}
        {now.url && (
          <div className="again">
            <button type="button" className="btn" onClick={() => void invoke("open_sign_in", { url: now.url })}>Open the page again</button>
            {copy(now.url)}
          </div>
        )}
        <div className="actions">
          <button type="button" className="btn" onClick={cancel}>Cancel</button>
          {now.error && <button type="button" className="btn primary" onClick={() => start(now.account)}>Try again</button>}
        </div>
      </div>
    </dialog>
  );
  return { start, dialog };
}
