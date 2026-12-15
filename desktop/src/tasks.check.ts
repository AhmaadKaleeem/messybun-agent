// Self-check: node --experimental-strip-types src/tasks.check.ts
import assert from "node:assert";
import { load, restore, trouble } from "./tasks.ts";

const task = { id: "1", provider: "codex", account: "default", prompt: "p", status: "running" };
assert.equal(restore(JSON.stringify([task]))[0].status, "interrupted");
assert.equal(restore(JSON.stringify([{ ...task, provider: "x" }, null, 3])).length, 0);
assert.equal(restore("not json").length, 0);
assert.equal(restore(null).length, 0);
const mixed = [
  { ...task, provider: "constructor" },
  { ...task, status: "toString" },
  { ...task, provider: { toString: null, valueOf: null } },
  task,
];
assert.deepEqual(restore(JSON.stringify(mixed)), [{ ...task, status: "interrupted" }]);

const key = "messy-bun.tasks.v1";
const values = new Map([[key, JSON.stringify([task])]]);
let canArchive = false;
Object.defineProperty(globalThis, "localStorage", {
  value: {
    getItem: (name: string) => values.get(name) ?? null,
    setItem: (name: string, raw: string) => {
      if (!canArchive) throw new DOMException("Storage capacity reached", "QuotaExceededError");
      values.set(name, raw);
    },
    removeItem: (name: string) => values.delete(name),
  },
});
const calls: string[] = [];
const invoke = async <T,>(command: string, args?: Record<string, unknown>) => {
  calls.push(command);
  if (command === "import_tasks") {
    assert.deepEqual(args?.tasks, [{ ...task, status: "interrupted" }]);
  }
  return [] as T;
};
await assert.rejects(load(async () => { throw new Error("database unavailable"); }), /database unavailable/);
assert(values.has(key));
await load(invoke);
assert(values.has(key));
canArchive = true;
await load(invoke);
await load(invoke);
assert.deepEqual(calls, ["import_tasks", "list_tasks", "import_tasks", "list_tasks", "list_tasks"]);
assert(!values.has(key));
assert.equal(values.get(`${key}.imported`), JSON.stringify([task]));

assert.equal(trouble("Codex executable was not found on PATH"), "missing");
assert.equal(trouble("Claude run timed out"), "timeout");
assert.equal(trouble("Could not open that project folder."), "folder");
assert.equal(trouble("Codex native subscription required"), "signedOut");
assert.equal(trouble("Codex API or endpoint override is set. Native subscription required."), "other");
assert.equal(trouble("Claude Code ended without a result.", "out"), "signedOut");
assert.equal(trouble("Codex turn did not complete successfully", "in"), "other");
console.log("tasks ok");
