/** Changes an agent proposes as text. Nothing is written until the user keeps one. */
export type Edit = { file: string; old: string; new: string };

export const EDIT_RULES = `You cannot write files. To propose a change, put each one in its own block, exactly like this:

\`\`\`messybun-edit path/inside/the/folder.txt
<<<<<<< BEFORE
the exact lines to replace, copied from the file
=======
the new lines
>>>>>>> AFTER
\`\`\`

The BEFORE text must appear only once in the file. Leave it empty to create a new file. The user decides whether each change is made. Explain the change in plain words outside the block.
Write like a person talking. Short plain sentences. No dashes, and no colons in your sentences.`;

/** Sent in a folder the person trusts, where actions can be asked for. */
export const TRUSTED_RULES = `You can use your tools in this folder, including your skills, plugins and connected servers. The person may be asked before an action runs. If they deny it, do not look for another way. Say in plain words what you changed and why.`;

/** Sent instead of EDIT_RULES when the person lets the provider change files itself. */
export const DIRECT_RULES = `You can read and change files in this folder. Make the changes yourself with your file tools, then say in plain words what you changed and why. You cannot run programs. Some files are protected and will be refused. Say so when that happens and do not look for another way.
Write like a person talking. Short plain sentences. No dashes, and no colons in your sentences.`;

const BLOCK = /^```messybun-edit[ \t]+(.+?)[ \t]*\n<{7} BEFORE\n([\s\S]*?)^={7}\n([\s\S]*?)^>{7} AFTER\n```[ \t]*$/gm;
const MARKER = /^(<{7}|={7}|>{7})/m;

/** Characters that are invisible or reorder text, shown as their code so nothing hides in a change. */
export const visible = (text: string) =>
  text.replace(/[\u0000-\u0008\u000B-\u001F\u007F-\u009F\u200B-\u200F\u2028\u2029\u202A-\u202E\u2060-\u2069\uFEFF]/g,
    (c) => `[U+${c.charCodeAt(0).toString(16).toUpperCase().padStart(4, "0")}]`);

/** Splits an answer into its readable text and its proposed changes. */
export function parse(output: string, finished = true): { text: string; edits: Edit[]; writing: boolean } {
  const edits: Edit[] = [];
  let text = output.replace(/\r\n/g, "\n").replace(BLOCK, (_, file: string, before: string, after: string) => {
    // A marker inside the content means the split is a guess, so offer nothing.
    if (MARKER.test(before) || MARKER.test(after)) return `*A change to ${file} could not be read safely. Ask for it again.*`;
    // The newline before each marker is not part of the line when both sides have text.
    const both = before !== "" && after !== "";
    edits.push({ file, old: both ? before.replace(/\n$/, "") : before, new: both ? after.replace(/\n$/, "") : after });
    return finished ? `*Change to ${file} is in the review panel.*` : `*A change to ${file} was not offered because this answer did not finish.*`;
  });
  const open = text.indexOf("```messybun-edit");
  if (open >= 0) text = text.slice(0, open);
  return { text, edits, writing: open >= 0 };
}

export type Line = { kind: "same" | "add" | "del"; text: string };

// shortcut: trims only the shared start and end, use a real diff if changes get long.
export function diff(before: string, after: string): Line[] {
  // A trailing newline is only noise when the other side is empty; otherwise it is a real blank line.
  const split = (side: string, other: string) => (side ? (other ? side : side.replace(/\n$/, "")).split("\n") : []);
  const a = split(before, after);
  const b = split(after, before);
  let start = 0;
  while (start < a.length && start < b.length && a[start] === b[start]) start++;
  let end = 0;
  while (end < a.length - start && end < b.length - start && a[a.length - 1 - end] === b[b.length - 1 - end]) end++;
  const lines = (list: string[], kind: Line["kind"]) => list.map((text) => ({ kind, text }));
  return [
    ...lines(a.slice(0, start), "same"),
    ...lines(a.slice(start, a.length - end), "del"),
    ...lines(b.slice(start, b.length - end), "add"),
    ...lines(a.slice(a.length - end), "same"),
  ];
}
