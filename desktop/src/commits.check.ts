// Self-check: node --experimental-strip-types src/commits.check.ts
import assert from "node:assert";
import { allows, BUSY, doneNote, isBusy, kindWords, needs, sortConflicts, worktreeFolder } from "./commits-logic.ts";

// The default worktree folder keeps the place's own slashes and makes the branch one folder name.
assert.equal(worktreeFolder("C:\\code\\app-worktrees", "feature"), "C:\\code\\app-worktrees\\feature");
assert.equal(worktreeFolder("C:\\code\\app-worktrees\\", "team/fix"), "C:\\code\\app-worktrees\\team-fix");
assert.equal(worktreeFolder("/home/a/app-worktrees", "x"), "/home/a/app-worktrees/x");
assert.equal(worktreeFolder("C:\\code\\app-worktrees", "  "), "");
assert.equal(worktreeFolder("", "x"), "");

assert.deepEqual(sortConflicts([{ path: "b", kind: "both changed" }, { path: "a", kind: "deleted by us" }]).map((c) => c.path), ["a", "b"]);
assert.equal(kindWords("deleted by them"), "They deleted it and you changed it");
assert.equal(kindWords("something new"), "something new");

assert.ok(isBusy(BUSY));
assert.ok(!isBusy("There is no branch named x."));
assert.equal(doneNote("Deleted tag v1.", { action: 4, checkpoint: null }), "Deleted tag v1. Undo is in Recent actions.");
assert.equal(doneNote("The merge stopped.", { action: null, checkpoint: "c" }), "The merge stopped.");
assert.equal(needs(1), "1 file needs a decision.");
assert.equal(needs(3), "3 files need a decision.");

assert.deepEqual(allows("other"), { commit: false, branches: false, everything: false, decide: false, recent: false });
assert.equal(allows("detached").branches, true);
assert.equal(allows("detached").everything, false);
assert.equal(allows("empty").commit, true);
assert.equal(allows("reverting").decide, true);

// No interface text from the logic has a colon or a dash.
for (const text of [BUSY, kindWords("both added"), kindWords("added by us"), needs(2), doneNote("x.", { action: 1, checkpoint: null })]) {
  assert.ok(!/[:\u2013\u2014]| - /.test(text), text);
}
console.log("ok");
