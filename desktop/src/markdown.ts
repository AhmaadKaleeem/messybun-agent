/** Splits answer text into blocks. Data only: the view renders every piece as a React text node. */
export type Block =
  | { kind: "code"; text: string }
  | { kind: "list"; ordered: boolean; start: number; items: string[] }
  | { kind: "table"; rows: string[][] }
  | { kind: "quote"; blocks: Block[] }
  | { kind: "heading" | "note" | "text"; text: string };

// "---", "***", "___": decoration, dropped. Checked before lists, since "* * *" looks like an item.
const RULE = /^\s*([-*_])(\s*\1){2,}\s*$/;
const ITEM = /^\s*([-*]|(\d+)\.)\s+(.*)$/;
const DIVIDER = /^\s*\|?(\s*:?-+:?\s*\|)+\s*(:?-+:?)?\s*$/;
const cells = (line: string) => line.trim().replace(/^\||\|$/g, "").split("|").map((cell) => cell.trim());

export function blocks(source: string): Block[] {
  const out: Block[] = [];
  const lines = source.split("\n");
  let paragraph: string[] = [];
  const flush = () => {
    if (paragraph.length) out.push({ kind: "text", text: paragraph.join("\n") });
    paragraph = [];
  };
  let blank = false;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (!line.trim()) {
      flush();
      blank = true;
      continue;
    }
    const afterBlank = blank;
    blank = false;
    if (RULE.test(line)) {
      flush();
      continue;
    }
    const item = line.match(ITEM);
    const fence = line.match(/^(\s*)```/);
    const heading = line.match(/^#{1,6}\s+(.*)/);
    // A whole line in *asterisks* is the app's own remark about a change.
    const note = line.match(/^\*([^*]+)\*$/);
    if (fence) {
      flush();
      const body: string[] = [];
      // Fences inside a list step are indented; take that indent off the code.
      const indent = new RegExp(`^\\s{0,${fence[1].length}}`);
      while (++i < lines.length && !/^\s*```/.test(lines[i])) body.push(lines[i].replace(indent, ""));
      out.push({ kind: "code", text: body.join("\n") });
    } else if (item) {
      flush();
      const ordered = item[2] !== undefined;
      const last = out[out.length - 1];
      // Items separated by blank lines are still one list.
      if (last?.kind === "list" && last.ordered === ordered) last.items.push(item[3]);
      else out.push({ kind: "list", ordered, start: Number(item[2] ?? 1), items: [item[3]] });
    } else if (/^\s+/.test(line) && !paragraph.length && out[out.length - 1]?.kind === "list") {
      const list = out[out.length - 1] as Extract<Block, { kind: "list" }>;
      list.items[list.items.length - 1] += `${afterBlank ? "\n\n" : "\n"}${line.trim()}`;
    } else if (line.includes("|") && DIVIDER.test(lines[i + 1] ?? "")) {
      flush();
      const rows = [cells(line)];
      for (i += 2; i < lines.length && lines[i].includes("|"); i++) rows.push(cells(lines[i]));
      i--;
      out.push({ kind: "table", rows });
    } else if (line.startsWith(">")) {
      flush();
      const quoted = [line];
      while (lines[i + 1]?.startsWith(">")) quoted.push(lines[++i]);
      out.push({ kind: "quote", blocks: blocks(quoted.map((q) => q.replace(/^>\s?/, "")).join("\n")) });
    } else if (heading) {
      flush();
      out.push({ kind: "heading", text: heading[1] });
    } else if (note) {
      flush();
      out.push({ kind: "note", text: note[1] });
    } else {
      paragraph.push(line);
    }
  }
  flush();
  return out;
}

/** A link is shown as its words and its address, never as something to click. */
export const linksAsText = (text: string) => text.replace(/!?\[([^\]\n]*)\]\(([^)\s]+)\)/g, "$1 ($2)");
