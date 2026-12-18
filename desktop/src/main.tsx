import { Channel, invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type KeyboardEvent as ReactKeyboardEvent, type MouseEvent as ReactMouseEvent } from "react";
import { createRoot } from "react-dom/client";
import { Connectors } from "./connectors";
import { Plugins } from "./plugins";
import { preloadConnectors } from "./connector-store";
import { ContextMeter, LIMIT_KEY } from "./context";
import { Setup } from "./setup";
import { DIRECT_RULES, EDIT_RULES, TRUSTED_RULES, noteText, parse, visible, type Note } from "./edits";
import { accountLabel, chatOf, load, PROVIDER_NAME, STATUS_TEXT, trouble, type Account, type Decision, type Provider, type Task } from "./tasks";
import { History } from "./history";
import { Commits } from "./commits";
import { Commands } from "./commands";
import { ChangesPanel } from "./changes";
import { useSignIn } from "./signin";
import { Project, Rule, AccountState, Accounts, CHANGED, CLAUDE_EFFORTS, CLAUDE_MODELS, EFFORT_NAME, EXAMPLES, FALLBACK_ACCOUNTS, INSTALL_URL, Model, Overview, Review, accountKey, folderName, reviews, stored } from "./shared";
import { CopyButton, Icon, LimitBar, Markdown, Progress, Select, Waiting, WindowControls } from "./ui";
import { AccountsView, Draft } from "./accounts";
import { Ask, AskCard, ChangeCard, Instructions, POLICY_NOTE, RemoveFolder, TrustFolder } from "./cards";
import "./workspace.css";

function Workspace() {
  const [tasks, setTasks] = useState<Task[]>([]); // newest first
  const [chat, setChat] = useState<string | null>(null);
  const [view, setView] = useState<"chat" | "accounts">("chat");
  useEffect(() => {
    const saved = Number(localStorage.getItem(LIMIT_KEY));
    if (saved) void invoke("set_autocompact", { tokens: saved }).catch(() => {});
  }, []);
  const [accounts, setAccounts] = useState<Account[]>(FALLBACK_ACCOUNTS);
  const [rules, setRules] = useState<Record<string, Rule>>({});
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
  // Review comments waiting for the next question. They survive a restart.
  const [notes, setNotes] = useState<Note[]>(() => { try { return JSON.parse(stored("messy-bun.review-notes", "[]")) as Note[]; } catch { return []; } });
  useEffect(() => localStorage.setItem("messy-bun.review-notes", JSON.stringify(notes)), [notes]);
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
  const people = accounts.map((a) => ({ provider: a.provider, name: a.name, label: nameOf(a.provider, a.name) }));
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
  // Accounts the person turned off in this folder, as "service/name" keys.
  const [off, setOff] = useState<string[]>([]);
  const refreshOff = () => invoke<{ provider: Provider; account: string }[]>("accounts_off", { project: folder })
    .then((list) => setOff(list.map(accountKey))).catch(() => setOff([]));
  useEffect(() => { void refreshOff(); }, [folder]);
  const stateOf = (a: Account) => states[accountKey(a)]?.state;
  const unusable = (a: Account) => stateOf(a) === "missing" || stateOf(a) === "out";
  // Unchosen: move off an account that cannot answer to the first signed-in one.
  const ready = (a: Account) => stateOf(a) === "in" || stateOf(a) === "apikey";
  const chosen = accounts.find((a) => accountKey(a) === target)
    ?? (unusable(accounts[0]) ? accounts.find((a) => stateOf(a) === "in" || stateOf(a) === "apikey") : undefined)
    ?? accounts[0];
  // An account turned off in this folder never locks the chat: another one answers, the same service first.
  const isOff = (a: Account) => off.includes(accountKey(a));
  const usable = (a: Account) => !isOff(a) && !unusable(a);
  const account = isOff(chosen)
    ? accounts.find((a) => a.provider === chosen.provider && usable(a)) ?? accounts.find(usable) ?? chosen
    : chosen;
  const scope = `${folder.trim()}|${accountKey(account)}`;
  const level = projects.find((p) => p.path === folder)?.trusted ?? 0;
  const trusted = level > 0;
  const edits = !trusted && account.provider === "claude" && editsFor === scope;
  const accountProblem = isOff(account)
    ? "Every account is turned off in this folder. Turn one on in Setup."
    : unusable(account)
    ?`${PROVIDER_NAME[account.provider]} is not ${stateOf(account) === "missing" ? "installed" : "signed in"}. Choose another account or see Accounts.` : "";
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
      const [list, saved] = await Promise.all([
        invoke<Account[]>("list_accounts"),
        invoke<(Rule & { provider: Provider; account: string })[]>("account_rules"),
      ]);
      const known = Object.fromEntries(saved.map((r) => [accountKey({ provider: r.provider, account: r.account }), r]));
      setRules(known);
      // Higher priority first, inside each service.
      const sorted = (provider: Provider) => list.filter((a) => a.provider === provider).sort((a, b) => (known[accountKey(b)]?.priority ?? 0) - (known[accountKey(a)]?.priority ?? 0));
      setAccounts([...sorted("codex"), ...sorted("claude")]);
      setAccountsError("");
    } catch {
      setAccountsError("Open Messy Bun as a desktop app to use your accounts.");
    }
  }

  useEffect(() => { void refreshAccounts(); }, []);
  useEffect(() => { void preloadConnectors(accounts); }, [accounts]);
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
      // Ask at once, so the person never has to find the setting later.
      if (!(projects.find((p) => p.path === picked)?.trusted)) setTrusting({ path: picked, level: 1 });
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
    // Comments on earlier changes in this chat go with the question.
    const sent = notes.filter((n) => n.chat === (chat ?? id));
    const turn: Task = {
      id, chat: chat ?? id, provider: account.provider, account: account.name, model, effort,
      project: where, prompt: question, output: "", session: "", error: "", status: "running", started: Date.now(),
      steps: sent.length ? [`Sent ${sent.length} ${sent.length === 1 ? "review comment" : "review comments"} with this question`] : undefined,
    };
    if (sent.length) setNotes((list) => list.filter((n) => !sent.includes(n)));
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
    const onSaved = new Channel<Pick<Task, "restore" | "restoreEnd">>();
    onSaved.onmessage = (saved) => patch(id, () => saved);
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
        prompt: `${trust ? TRUSTED_RULES : edits ? DIRECT_RULES : EDIT_RULES}\n\n${sent.length ? `The person commented on changes you made.\n${sent.map(noteText).join("\n")}\n\n` : ""}Question: ${question}`,
        edits,
        onOutput, onStep, onPlan, onAsk, onSaved,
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
      run: r.turn.id, index: r.index, project: r.turn.project, file: r.edit.file, change: { old: r.edit.old, new: r.edit.new, op: r.edit.op, to: r.edit.to },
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
          <Commits folder={folder} name={folderName(folder)} writing={running && (edits || trusted)} />
          <Commands key={folder} folder={folder} name={folderName(folder)} />
          <Setup key={`setup ${folder}`} folder={folder} name={folderName(folder)} trusted={trusted}
            people={people} off={off} onOff={refreshOff}
            accounts={{ claude: account.provider === "claude" ? account.name : "default", codex: account.provider === "codex" ? account.name : "default" }} />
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
        <Plugins all={people} current={{ provider: account.provider, name: account.name, label: nameOf(account.provider, account.name) }}
          folder={folder && trusted ? folder : undefined} />
        <Connectors all={people} />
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
          <AccountsView accounts={accounts} rules={rules} folders={projects.map((p) => p.path)} onRules={refreshAccounts} states={states} overviews={overviews} draft={draft} setDraft={setDraft} onClose={closeAccounts}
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
                        {turn.restore && <ChangesPanel turn={turn} notes={notes} onNotes={setNotes} onEnd={(restoreEnd) => patch(turn.id, () => ({ restoreEnd }))} />}
                        {!turn.restore && turn.status !== "running" && turn.steps?.some((line) => CHANGED.test(line)) && (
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
              {notes.some((n) => n.chat === chat) && (
                <p className="waiting-notes" role="status">
                  {notes.filter((n) => n.chat === chat).length} review {notes.filter((n) => n.chat === chat).length === 1 ? "comment goes" : "comments go"} with your next question.
                </p>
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
                    {accounts.map((a) => <option key={accountKey(a)} value={accountKey(a)} disabled={isOff(a)}>{PROVIDER_NAME[a.provider]}, {nameOf(a.provider, a.name)}{isOff(a) ? ", off in this folder" : ""}</option>)}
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
                  {!starting && chat && <ContextMeter provider={account.provider} account={account.name} folder={folder} chat={chat} busy={running} />}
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
