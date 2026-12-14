// Self-check: node --experimental-strip-types src/markdown.check.ts
import assert from "node:assert";
import { blocks, linksAsText } from "./markdown.ts";

// Numbered steps separated by blank lines keep counting; a code block in between keeps the written number.
assert.deepEqual(blocks("1. a\n\n2. b"), [{ kind: "list", ordered: true, start: 1, items: ["a", "b"] }]);
const split = blocks("1. a\n```\nx\n```\n2. b");
assert.equal(split.length, 3);
assert.deepEqual(split[2], { kind: "list", ordered: true, start: 2, items: ["b"] });
assert.deepEqual(blocks("| a | b |\n|---|---|\n| 1 | 2 |\nafter"), [
  { kind: "table", rows: [["a", "b"], ["1", "2"]] }, { kind: "text", text: "after" },
]);
assert.deepEqual(blocks("> said\n> more"), [{ kind: "quote", blocks: [{ kind: "text", text: "said\nmore" }] }]);
assert.deepEqual(blocks("Here:\n*Change to a.js: check it.*\nDone").map((b) => b.kind), ["text", "note", "text"]);
assert.equal(linksAsText("see [the docs](https://x.dev/a)"), "see the docs (https://x.dev/a)");
assert.deepEqual(blocks("1. a\n   ```js\n   if (x)\n     y();\n   ```\n2. b"), [
  { kind: "list", ordered: true, start: 1, items: ["a"] },
  { kind: "code", text: "if (x)\n  y();" },
  { kind: "list", ordered: true, start: 2, items: ["b"] },
]);
assert.deepEqual(blocks("a\n---\n* * *\n___\nb"), [{ kind: "text", text: "a" }, { kind: "text", text: "b" }]);
console.log("markdown ok");
