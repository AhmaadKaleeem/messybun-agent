/** Changes an agent proposes as text. Nothing is written until the user keeps one. */
export type Edit = { file: string; old: string; new: string; op?: "delete" | "rename"; to?: string };

export const EDIT_RULES = `You cannot write files. To propose a change, put each one in its own block, exactly like this:

\`\`\`messybun-edit path/inside/the/folder.txt
<<<<<<< BEFORE
the exact lines to replace, copied from the file
=======
the new lines
>>>>>>> AFTER
\`\`\`

The BEFORE text must appear only once in the file. Leave it empty to create a new file.
To delete a file, use a block with the path and nothing inside:

\`\`\`messybun-delete path/inside/the/folder.txt
\`\`\`

To rename or move a file, put the new path alone on the line inside the block:

\`\`\`messybun-rename old/path.txt
new/path.txt
\`\`\`

 The user decides whether each change is made. Explain the change in plain words outside the block.
Write like a person talking. Short plain sentences. No dashes, and no colons in your sentences.`;

/** Sent in a folder the person trusts, where actions can be asked for. */
export const TRUSTED_RULES = `You can use your tools in this folder, including your skills, plugins and connected servers. The person may be asked before an action runs. If they deny it, do not look for another way. Say in plain words what you changed and why.`;

/** Sent instead of EDIT_RULES when the person lets the provider change files itself. */
export const DIRECT_RULES = `You can read and change files in this folder. Make the changes yourself with your file tools, then say in plain words what you changed and why. You cannot run programs. Some files are protected and will be refused. Say so when that happens and do not look for another way.
Write like a person talking. Short plain sentences. No dashes, and no colons in your sentences.`;

const BLOCK = new RegExp(
  [
    String.raw`^\`\`\`messybun-edit[ \t]+(.+?)[ \t]*\n<{7} BEFORE\n([\s\S]*?)^={7}\n([\s\S]*?)^>{7} AFTER\n\`\`\`[ \t]*$`,
    String.raw`^\`\`\`messybun-delete[ \t]+(.+?)[ \t]*\n\`\`\`[ \t]*$`,
    String.raw`^\`\`\`messybun-rename[ \t]+(.+?)[ \t]*\n(.+?)[ \t]*\n\`\`\`[ \t]*$`,
  ].join("|"),
  "gm",
);
const MARKER = /^(<{7}|={7}|>{7})/m;

/** Characters that are invisible or reorder text, shown as their code so nothing hides in a change. */
export const visible = (text: string) =>
  text.replace(/[\u0000-\u0008\u000B-\u001F\u007F-\u009F\u200B-\u200F\u2028\u2029\u202A-\u202E\u2060-\u2069\uFEFF]/g,
    (c) => `[U+${c.charCodeAt(0).toString(16).toUpperCase().padStart(4, "0")}]`);

/** Splits an answer into its readable text and its proposed changes. */
export function parse(output: string, finished = true): { text: string; edits: Edit[]; writing: boolean } {
  const edits: Edit[] = [];
  let text = output.replace(/\r\n/g, "\n").replace(BLOCK, (_, file: string, before: string, after: string, gone: string, from: string, to: string) => {
    const label = (name: string) => finished ? `*Change to ${name} is in the review panel.*` : `*A change to ${name} was not offered because this answer did not finish.*`;
    if (gone) { edits.push({ file: gone, old: "", new: "", op: "delete" }); return label(gone); }
    if (from) { edits.push({ file: from, old: "", new: "", op: "rename", to }); return label(from); }
    // A marker inside the content means the split is a guess, so offer nothing.
    if (MARKER.test(before) || MARKER.test(after)) return `*A change to ${file} could not be read safely. Ask for it again.*`;
    // The newline before each marker is not part of the line when both sides have text.
    const both = before !== "" && after !== "";
    edits.push({ file, old: both ? before.replace(/\n$/, "") : before, new: both ? after.replace(/\n$/, "") : after });
    return finished ? `*Change to ${file} is in the review panel.*` : `*A change to ${file} was not offered because this answer did not finish.*`;
  });
  const open = Math.min(...["```messybun-edit", "```messybun-delete", "```messybun-rename"].map((fence) => { const at = text.indexOf(fence); return at < 0 ? Infinity : at; }));
  if (open < Infinity) text = text.slice(0, open);
  return { text, edits, writing: open < Infinity };
}

export type Line = { kind: "same" | "add" | "del"; text: string };
/** An unchanged stretch folded away. */
export type Row = Line | { skipped: number };

const MAX_CHANGES = 1000;

/** Shortest list of added and removed lines (Myers), or null when there are more than MAX_CHANGES of them. */
function shortest(a: string[], b: string[]): Line[] | null {
  const n = a.length, m = b.length, off = n + m + 1;
  const v = new Int32Array(2 * off + 1);
  const trace: Int32Array[] = [];
  for (let d = 0; d <= Math.min(n + m, MAX_CHANGES); d++) {
    trace.push(v.slice(off - d, off + d + 1));
    for (let k = -d; k <= d; k += 2) {
      let x = k === -d || (k !== d && v[off + k - 1] < v[off + k + 1]) ? v[off + k + 1] : v[off + k - 1] + 1;
      let y = x - k;
      while (x < n && y < m && a[x] === b[y]) { x++; y++; }
      v[off + k] = x;
      if (x >= n && y >= m) return walkBack(a, b, trace, d);
    }
  }
  return null;
}

function walkBack(a: string[], b: string[], trace: Int32Array[], last: number): Line[] {
  const out: Line[] = [];
  let x = a.length, y = b.length;
  for (let d = last; d > 0; d--) {
    const v = trace[d], k = x - y;
    const from = k === -d || (k !== d && v[k - 1 + d] < v[k + 1 + d]) ? k + 1 : k - 1;
    const px = v[from + d], py = px - from;
    while (x > px && y > py) { out.push({ kind: "same", text: a[x - 1] }); x--; y--; }
    if (x === px) out.push({ kind: "add", text: b[py] });
    else out.push({ kind: "del", text: a[px] });
    x = px; y = py;
  }
  while (x > 0 && y > 0) { out.push({ kind: "same", text: a[x - 1] }); x--; y--; }
  return out.reverse();
}

/** Removed lines come before the added lines that replace them. */
function removalsFirst(lines: Line[]): Line[] {
  const out: Line[] = [];
  for (let i = 0; i < lines.length;) {
    if (lines[i].kind === "same") { out.push(lines[i++]); continue; }
    let end = i;
    while (end < lines.length && lines[end].kind !== "same") end++;
    const run = lines.slice(i, end);
    out.push(...run.filter((l) => l.kind === "del"), ...run.filter((l) => l.kind === "add"));
    i = end;
  }
  return out;
}

export function diff(before: string, after: string): Line[] {
  // The newline that ends both files is not a line of its own.
  if (/\n$/.test(before) && /\n$/.test(after)) { before = before.replace(/\r?\n$/, ""); after = after.replace(/\r?\n$/, ""); }
  // A trailing newline is only noise when the other side is empty; otherwise it is a real blank line.
  const split = (side: string, other: string) => (side ? (other ? side : side.replace(/\r?\n$/, "")).split(/\r?\n/) : []);
  const a = split(before, after);
  const b = split(after, before);
  let start = 0;
  while (start < a.length && start < b.length && a[start] === b[start]) start++;
  let end = 0;
  while (end < a.length - start && end < b.length - start && a[a.length - 1 - end] === b[b.length - 1 - end]) end++;
  const lines = (list: string[], kind: Line["kind"]) => list.map((text) => ({ kind, text }));
  const middleA = a.slice(start, a.length - end), middleB = b.slice(start, b.length - end);
  // shortcut: past MAX_CHANGES edits the middle shows as one removed block and one added block.
  const middle = shortest(middleA, middleB) ?? [...lines(middleA, "del"), ...lines(middleB, "add")];
  return [...lines(a.slice(0, start), "same"), ...removalsFirst(middle), ...lines(a.slice(a.length - end), "same")];
}

/** Folds each unchanged stretch longer than twice `context` lines, keeping `context` lines beside each change. */
export function hunks(lines: Line[], context = 3): Row[] {
  const near = lines.map((line) => line.kind !== "same");
  const keep = lines.map((_, i) => near.slice(Math.max(0, i - context), i + context + 1).some(Boolean));
  const rows: Row[] = [];
  let hidden = 0;
  lines.forEach((line, i) => {
    if (keep[i]) {
      if (hidden) rows.push({ skipped: hidden });
      hidden = 0;
      rows.push(line);
    } else hidden++;
  });
  // A file with no change at all has nothing to keep, so it folds into one row.
  if (hidden) rows.push({ skipped: hidden });
  return rows;
}

/** A comment the person wrote on one line of a change. It goes to the agent with the next question. */
export type Note = { chat: string; file: string; line: number | null; quote: string; text: string };

/** The line as the agent will read it, with its place and what the person wrote. */
export const noteText = (note: Note) =>
  `- ${note.file}, ${note.line ? `line ${note.line}` : "a line you removed"} ("${note.quote}"): ${note.text}`;

/** Enough of the line to find it again, with nothing that could break out of the quotes. */
export const quoteOf = (text: string) => text.replace(/["\\\p{C}]/gu, " ").trim().slice(0, 80);
