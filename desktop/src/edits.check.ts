// Self-check: node --experimental-strip-types src/edits.check.ts
import assert from "node:assert";
import { diff, parse, visible } from "./edits.ts";

const block = (old: string, next: string) => `\`\`\`messybun-edit a.js\n<<<<<<< BEFORE\n${old}=======\n${next}>>>>>>> AFTER\n\`\`\``;
const answer = parse(`Here.\n${block("x\n", "y\n")}\nDone.`);
assert.deepEqual(answer.edits, [{ file: "a.js", old: "x", new: "y" }]);
assert.ok(!answer.text.includes("<<<<") && answer.text.includes("Done."));
assert.deepEqual(parse(block("", "new file\n")).edits, [{ file: "a.js", old: "", new: "new file\n" }]);
assert.deepEqual(parse(block("gone\n", "")).edits, [{ file: "a.js", old: "gone\n", new: "" }]);
assert.deepEqual(parse("So:\n```messybun-edit a.js\n<<<<<<< BEF"), { text: "So:\n", edits: [], writing: true });
assert.deepEqual(diff("a\nb\nc", "a\nB\nc").map((line) => line.kind), ["same", "del", "add", "same"]);
assert.equal(parse(block("Title\n", "Title\n=======\nnew\n")).edits.length, 0);
assert.equal(diff("a", "a\n").filter((line) => line.kind === "add").length, 1);
assert.equal(visible("a\u202Eb"), "a[U+202E]b");
console.log("edits ok");
