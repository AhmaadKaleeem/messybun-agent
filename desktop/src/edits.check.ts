// Self-check: node --experimental-strip-types src/edits.check.ts
import assert from "node:assert";
import { diff, hunks, noteText, parse, quoteOf, visible } from "./edits.ts";

const block = (old: string, next: string) => `\`\`\`messybun-edit a.js\n<<<<<<< BEFORE\n${old}=======\n${next}>>>>>>> AFTER\n\`\`\``;
const answer = parse(`Here.\n${block("x\n", "y\n")}\nDone.`);
assert.deepEqual(answer.edits, [{ file: "a.js", old: "x", new: "y" }]);
assert.ok(!answer.text.includes("<<<<") && answer.text.includes("Done."));
assert.deepEqual(parse(block("", "new file\n")).edits, [{ file: "a.js", old: "", new: "new file\n" }]);
assert.deepEqual(parse(block("gone\n", "")).edits, [{ file: "a.js", old: "gone\n", new: "" }]);
assert.deepEqual(parse("So:\n```messybun-edit a.js\n<<<<<<< BEF"), { text: "So:\n", edits: [], writing: true });
assert.deepEqual(diff("a\nb\nc", "a\nB\nc").map((line) => line.kind), ["same", "del", "add", "same"]);
// A delete and a rename come out in the order the agent wrote them, with the text changes.
const mixed = parse("A\n```messybun-delete old.txt\n```\nB\n" + block("x\n", "y\n") + "\n```messybun-rename a/b.txt\nc/d.txt\n```\nC");
assert.deepEqual(mixed.edits, [
  { file: "old.txt", old: "", new: "", op: "delete" },
  { file: "a.js", old: "x", new: "y" },
  { file: "a/b.txt", old: "", new: "", op: "rename", to: "c/d.txt" },
]);
assert.equal(parse("Go\n```messybun-delete a.txt\n").writing, true);
assert.equal(parse("Go\n```messybun-delete a.txt\n").text, "Go\n");
assert.equal(parse("```messybun-delete a.txt\nnot empty\n```").edits.length, 0);
assert.equal(parse(block("Title\n", "Title\n=======\nnew\n")).edits.length, 0);
assert.equal(diff("a", "a\n").filter((line) => line.kind === "add").length, 1);
assert.equal(visible("a\u202Eb"), "a[U+202E]b");

// Two edits far apart show as two small changes, not one block from the first to the last.
const ten = Array.from({ length: 10 }, (_, i) => String(i + 1));
const edited = ten.map((line) => (line === "2" ? "two" : line === "9" ? "nine" : line));
const lines = diff(ten.join("\n"), edited.join("\n"));
const count = (kind: string) => lines.filter((line) => line.kind === kind).length;
assert.deepEqual([count("same"), count("del"), count("add")], [8, 2, 2]);
assert.deepEqual(lines.filter((line) => line.kind === "del").map((line) => line.text), ["2", "9"]);
assert.deepEqual(lines.filter((line) => line.kind === "add").map((line) => line.text), ["two", "nine"]);
// A line moved from the end to the start is one removal and one addition.
assert.deepEqual(diff("a\nb\nc", "c\na\nb").map((line) => line.kind + line.text), ["addc", "samea", "sameb", "delc"]);
// A file with nothing in common still gives every line once.
assert.deepEqual(diff("a\nb", "x\ny").map((line) => line.kind), ["del", "del", "add", "add"]);
// Unchanged stretches fold away, keeping a line of context on each side.
assert.deepEqual(hunks(lines, 1).map((row) => ("skipped" in row ? row.skipped : row.kind)), ["same", "del", "add", "same", 4, "same", "del", "add", "same"]);
// Windows line endings are not part of a line.
assert.deepEqual(diff("a\r\nb\r\n", "a\r\nB\r\n").map((line) => line.kind + line.text), ["samea", "delb", "addB"]);
// Two files that both end with a newline do not show an empty last line.
assert.deepEqual(diff("a\nb\n", "a\nB\n").map((line) => line.kind), ["same", "del", "add"]);
// A change in a very large file still finishes, and is shown whole.
const big = Array.from({ length: 6000 }, (_, i) => `line ${i}`);
assert.equal(diff(big.join("\n"), big.map((line, i) => (i % 2 ? `${line}!` : line)).join("\n")).length > 0, true);
// A comment reaches the agent with its place, the line and the words.
assert.equal(noteText({ chat: "c", file: "a.txt", line: 4, quote: "let x", text: "Why?" }), '- a.txt, line 4 ("let x"): Why?');
assert.equal(noteText({ chat: "c", file: "a.txt", line: null, quote: "old", text: "Keep it" }), '- a.txt, a line you removed ("old"): Keep it');
assert.equal(quoteOf('say "hi"\\ there\u0007'), "say  hi   there");
assert.equal(quoteOf("x".repeat(200)).length, 80);
console.log("edits ok");
