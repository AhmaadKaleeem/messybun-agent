// Self-check: node --experimental-strip-types src/tasks.check.ts
import assert from "node:assert";
import { restore, trouble } from "./tasks.ts";

const task = { id: "1", provider: "codex", account: "default", prompt: "p", status: "running" };
assert.equal(restore(JSON.stringify([task]))[0].status, "interrupted");
assert.equal(restore(JSON.stringify([{ ...task, provider: "x" }, null, 3])).length, 0);
assert.equal(restore("not json").length, 0);
assert.equal(restore(null).length, 0);
assert.equal(trouble("Codex executable was not found on PATH"), "missing");
assert.equal(trouble("Claude run timed out"), "timeout");
assert.equal(trouble("Could not open that project folder."), "folder");
assert.equal(trouble("Codex native subscription required"), "signedOut");
assert.equal(trouble("Codex API or endpoint override is set. Native subscription required."), "other");
assert.equal(trouble("Claude Code ended without a result.", "out"), "signedOut");
assert.equal(trouble("Codex turn did not complete successfully", "in"), "other");
console.log("tasks ok");
