# M17 Git and GitHub integration

**The owner approved the recommended answer to every open question on 2026-12-18. The local slice is built and checked. Remotes, push, pull and GitHub are a later slice.**

## Status of the local slice (2026-12-18)
Integration-tested and checked in the built app.
- 38 tests in `tests/git.rs` and 2 in `tests/git_runs.rs` run real Git in temp folders. They cover every row of the undo table except the two inverses that restore a checkpoint (Apply a save, Stop merging). The built app proved those two.
- Security review found 8 issues. All are fixed. They were a delete with a different letter case, a UNC folder for a worktree, Undo of a save that conflicts, removal of a worktree with ignored files, an old restore Undo, missing agent guards on commit, init and put back, an old Keep mine Undo, and a stale save number at drop.
- Code review found 6 more issues that are fixed. They were a save that conflicts and blocks every later action, Undo of a revert that hides a conflict, Redo of a worktree with a new branch, a Git output over 8 MB that stalled the lock, leaving a detached HEAD without a hidden ref, and a stash that saved nothing.
- Built app, check identifier `local.messybun.check`: a merge with a conflict, Keep mine or Take theirs with its confirm row, Finish disabled until every file had a decision, then Finish. Switch, Stop merging, Undo of a finished merge, Apply a save with a conflict and its Undo, and a refused delete of a branch with a different letter case.
- Differences from this spec. A merge or revert that stops on a conflict returns Ok with the conflict list. A save that conflicts leaves conflict markers in the files and clears the index. Undo of Keep mine or Take theirs on a deleted file uses `update-index --unresolve`. The folder rule for worktrees is set through `Repo::keep_out`.
- Layout and keyboard, seen in the built app at 375 px wide: nothing overflows the dialog, and Tab stays inside the dialog and cycles. Text fields show focus with a blue border, not an outline.
- Closed after the first record. The merge commit now reads `Merge branch '<name>'`. Finish on a revert that changes nothing says so and leaves Stop reverting. The UNC path rule and the newest-action rule for restore Undo each have a unit test.
- Not done. No test calls the Tauri commands end to end. The write refusal is proved at store level and by reading the code.

Release: MVP 1. [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md) gives the status.

## Built slice: offline commits that the person starts
The Commits view of an opened project does these things.
- Shows what changed.
- Commits the files that the person ticks.
- Lists earlier commits.
- Shows the difference in one file.
- Puts one file back to its state in a commit.

A folder that Git does not track yet can start with `git init`. No provider can reach any of this. Nothing contacts a remote.

## Rules
These rules apply to the built slice and to every new action. No new action weakens them.
- The installed `git` does the work. The app gives it a list of arguments and uses no shell.
- Only the ticked files are committed. Other staged and unstaged work stays as it was. This holds when the commit is refused.
- The hooks of the project run, as in any Git program. The view says so when there are hooks.
- The app saves a checkpoint before it puts a file back. If a checkpoint cannot cover a file, the app leaves that file alone.
- The app refuses a folder inside a larger repository. This stops a commit of anything outside the opened folder.
- Inherited `GIT_DIR` and similar settings stop the action.

## Next slice: the full local workflow
### Scope in
1. Branches. List, create, switch, and delete a merged branch. The app refuses a switch that would lose work.
2. Going back. Undo the last commit, go back to an earlier commit, and revert one commit. Each one saves a hidden ref first.
3. Saves aside (Git stash). Save staged and unstaged work, list, apply and drop.
4. Merge and conflict review. Merge a branch, show the conflicting files, take ours, take theirs, abort, and finish.
5. Tags. List, create and delete.
6. Worktrees. List, add and remove. MVP 2 uses them for parallel agents.
7. The current state. The view shows the branch, or that there is no branch, and a merge or revert in progress.
8. Every action in this list can itself be undone. The undo table below gives the inverse of each one.

### Scope out
- Ahead and behind counts. They need a remote.
- Rebase, cherry pick, interactive history edits and `git clean`.
- Force delete of a branch that is not merged (question 3).
- Removal of a worktree with changes in it. The app never passes `--force`.
- Switching to a commit with no branch.
- Commit provenance by task and agent. That is MVP 2.

### Boundary with the remote slice
A later slice adds remotes, push, pull and GitHub pull requests. Each remote call needs an approval. A force push needs a separate confirmation. Credentials stay with the Git credential manager. This slice contacts no remote. No command in this slice names a remote, and no command fetches.

## PRD lines this slice satisfies
| Source | Line |
|---|---|
| [releases.md](../prd/releases.md) | Local Git, full offline local workflow. The optional publishing half is the later slice |
| [releases.md](../prd/releases.md) | The rest of local Git (M17), such as branches, stash, merge |
| [v0.1.0-plan.md](../prd/v0.1.0-plan.md) M17 | Branches, undo and go back and revert, stash, merge and conflict review, tags and worktrees, use in the built app |
| [group-3-workspace.md](../register/group-3-workspace.md) M17 | Offline first. Going back locally. Every action saves a checkpoint first |
| [PRD.md](../PRD.md) | A checkpoint or a worktree is not a security boundary |

## Reuse
| Piece | Source | Use |
|---|---|---|
| `Repo::open`, `REDIRECTS` check | `src/git.rs` | Keep. Every new action opens the repository this way |
| `Repo::run` | `src/git.rs` | Keep. It adds `--literal-pathspecs`, `--no-optional-locks`, `core.fsmonitor=false` and `core.quotepath=false`. It sets `GIT_TERMINAL_PROMPT=0`, closes stdin, limits output and times out after 600 seconds |
| `Repo::tracked`, `required` | `src/git.rs` | Keep. A worktree passes this check, because `rev-parse --show-toplevel` gives the worktree folder |
| `Repo::status` | `src/git.rs` | Extend with `head`, `state` and `branch` for the states below |
| `commit_id` | `src/git.rs` | Keep. Every commit the person picks is a full 40 or 64 digit name |
| `explain` | `src/git.rs` | Keep. It redacts and shortens what Git said |
| `History` lock | `desktop/src-tauri/src/ipc/checkpoints.rs` | Every new command holds it. A checkpoint and a Git action never overlap |
| `checkpoints(..).save` | `desktop/src-tauri/src/ipc/checkpoints.rs`, M16 | Saves the folder before an action that changes files |
| `runs` table, `may_write`, status `running` | `src/store.rs` | Source of the check that refuses an action while a run is writing |
| `Folder`, `git`, `started` helpers | `tests/git.rs` | Every new test uses them |
| Commits dialog, `Difference`, the confirm row | `desktop/src/commits.tsx` | The new sections live in the same dialog |
| Screens and flows | `emdash` `features/source-control`, per the register | Evaluate for layout only. Record any copy in THIRD_PARTY.md |

## Facts checked on this computer
Git 2.55.0.windows.2, in new folders under `%TEMP%`, on 2026-12-18.
| Command | What Git did |
|---|---|
| `git switch feature` with a local change to a file that differs on `feature` | Exit 1. "Your local changes to the following files would be overwritten by checkout". Nothing changed |
| `git switch feature` with a local change to a file that is the same on both | Exit 0. The change came along |
| `git switch feature` with an untracked file that `feature` tracks | Exit 1. "The following untracked working tree files would be overwritten" |
| `git switch side` during a merge | Exit 128. "cannot switch branch while merging" |
| `git check-ref-format --branch` | Refuses `-bad`, `a..b`, `x.lock`, `HEAD`, `sp ace`. Accepts `@` and `refs/heads/x` |
| `git branch CaseB` when `caseb` exists | Exit 128. "a branch named 'CaseB' already exists". The files backend is in use |
| `git branch -d feature` not merged | Exit 1. "is not fully merged" |
| `git branch -d main` while `main` is checked out | Exit 1. "cannot delete branch 'main' used by worktree" |
| `--end-of-options` | `switch`, `branch`, `branch -d`, `tag`, `merge`, `worktree add` and `rev-parse` accept it |
| `git reset --keep HEAD~1` with a local change to a file the reset touches | Exit 128. "Entry 'a.txt' not uptodate". Nothing changed |
| `git reset --keep HEAD~1` with a local change to a file the reset does not touch | Exit 0. The change stayed |
| `git reset --soft HEAD~1` on the first commit | Exit 128. "unknown revision" |
| `git stash push --include-untracked -m "my save"` with staged, unstaged and new files | Exit 0. The folder became clean |
| `git stash apply --index -q <commit>` | Exit 0. Staged, unstaged and new files came back as they were. A commit name works in place of `stash@{n}` |
| `git stash apply --index` over a local change to the same file | Exit 1. "would be overwritten by merge". The save stayed |
| `git stash apply --index` that conflicts with a new commit | Exit 1. The file shows `UU`. The save stayed |
| `git stash drop`, then `git stash store -m keepme <commit>` | The save came back in the list |
| `git stash list --format=%gd%x1f%H%x1f%ct%x1f%gs` | One record for each save |
| `git merge --no-edit side`, no conflict | Exit 0. A merge commit, or a fast forward when possible |
| `git merge --no-edit s2` with a conflict | Exit 1. `MERGE_HEAD` exists. Status shows `UU a.txt`. `git diff --name-only --diff-filter=U -z` lists it |
| `git merge` with a local change to a file the merge touches | Exit 1. "would be overwritten by merge". Nothing changed |
| `git commit --no-edit` with a conflict left | Exit 128. "Committing is not possible because you have unmerged files" |
| `git checkout --ours -- a.txt`, then `git merge --abort` | Exit 0. `MERGE_HEAD` gone. The folder was as before the merge |
| `git checkout --theirs -- a.txt`, `git add -- a.txt`, `git commit --no-edit -q` | Exit 0. A merge commit with two parents |
| `git checkout --theirs` when the other side deleted the file (`UD`) | Exit 1. "does not have their version" |
| `git checkout -m -- a.txt` after taking one side | Exit 0. The conflict came back as `UU` |
| A `pre-merge-commit` hook that exits 1, with `git merge --no-ff` | Exit 1. "Not committing merge". `MERGE_HEAD` stayed and the changes stayed staged |
| The same hook with a fast forward | The hook did not run |
| `git revert --no-edit <id>` of a merge commit | Exit 128. "is a merge but no -m option was given" |
| `git revert --no-edit <id>` with a conflict | Exit 1. `REVERT_HEAD` exists. `git revert --abort` put everything back. `git commit --no-edit` after the fix finished it |
| `git tag v1` when `v1` exists | Exit 128. "already exists" |
| `git tag -d v2`, then `git update-ref refs/tags/v2 <tag object>` | The annotated tag came back with its message |
| `git for-each-ref --format=%(refname:short)%1f...` | `%1f` gives the unit separator. `%x1f` does not work in this command |
| `git for-each-ref` with `%(HEAD)` and `%(worktreepath)` | Marks the current branch and names the worktree that holds each branch |
| `git worktree add` for a branch that another worktree holds | Exit 128. "is already used by worktree" |
| `git worktree remove` with a changed file | Exit 128. "contains modified or untracked files, use --force" |
| `git worktree list --porcelain` | Records of `worktree`, `HEAD` and `branch` lines, with a blank line between them |
| `refs/messy-bun/undo/1` made with `git update-ref` | Not in `git branch`. It is in `git for-each-ref refs/messy-bun` and in `git log --all` |
| `core.autocrlf=true` and a CRLF file, then `core.autocrlf=false` | Status stayed clean both times |

## States
`Repo::status` returns one `state`.
| State | Git sign | What the view allows |
|---|---|---|
| `untracked` | no repository | Start tracking only |
| `empty` | `HEAD` names a branch with no commit | Commit only |
| `ready` | on a branch, no operation in progress | Everything in scope |
| `detached` | `symbolic-ref` fails | Create a branch here, switch to a branch |
| `merging` | `MERGE_HEAD` exists | Conflict review, take ours, take theirs, abort, finish |
| `reverting` | `REVERT_HEAD` exists | Same as `merging`, with revert abort |
| `other` | `rebase-merge`, `rebase-apply`, `CHERRY_PICK_HEAD` or `BISECT_LOG` in the Git dir | Nothing. The view says to finish it in another Git program |

## Undo table
Every action below saves the facts for its inverse before it runs. A hidden ref is `refs/messy-bun/undo/<time>` in the person's repository (question 1). A checkpoint is an M16 save in the private Git dir.

| Action | Git does | Saved first | Inverse |
|---|---|---|---|
| Create a branch | `git branch --end-of-options <name> <commit>` | nothing | `git branch -d --end-of-options <name>` |
| Switch | `git switch --end-of-options <name>` | checkpoint, name of the branch left | `git switch` back to it |
| Delete a merged branch | `git branch -d --end-of-options <name>` | hidden ref to its commit | `git branch --end-of-options <name> <saved>` |
| Undo the last commit | `git reset --soft HEAD~1` | hidden ref to `HEAD` | `git reset --soft <saved>` |
| Go back to an earlier commit | `git reset --keep <commit>` | hidden ref to `HEAD`, checkpoint | `git reset --keep <saved>` |
| Revert a commit | `git revert --no-edit <commit>` | hidden ref to `HEAD`, checkpoint | `git reset --keep <saved>` while the revert commit is still `HEAD`. Otherwise revert the revert commit |
| Save work aside | `git stash push --include-untracked -m <text>` | checkpoint | apply that save with `--index`, then drop it |
| Apply a save | `git stash apply --index -q <commit>` | checkpoint | restore the checkpoint |
| Drop a save | `git stash drop -q stash@{n}` after the app matches `n` to the commit | hidden ref to the save commit, its text | `git stash store -m <text> <saved>` |
| Merge a branch | `git merge --no-edit --end-of-options <name>` | hidden ref to `HEAD`, checkpoint | `git reset --keep <saved>` |
| Take ours or theirs | `git checkout --ours` or `--theirs -- <path>`, then `git add -- <path>`. For a side that deleted the file, `git rm -q -- <path>` | checkpoint | `git checkout -m -- <path>` |
| Abort a merge or revert | `git merge --abort` or `git revert --abort` | checkpoint | restore the checkpoint for the files. Start the merge again for the state |
| Finish a merge or revert | `git commit --no-edit -q` | hidden ref to `HEAD` | `git reset --keep <saved>` |
| Create a tag | `git tag --end-of-options <name> <commit>`, or with `-a -m <text>` | nothing | `git tag -d --end-of-options <name>` |
| Delete a tag | `git tag -d --end-of-options <name>` | hidden ref to the tag object | `git update-ref refs/tags/<name> <saved>` |
| Add a worktree | `git worktree add [-b <new>] --end-of-options <path> <branch>` | nothing | `git worktree remove <path>` while it has no changes |
| Remove a worktree | `git worktree remove <path>` | hidden ref to its `HEAD`, its branch name | `git worktree add` with the same path and branch |
| Return from any of these | the inverse above | a checkpoint before the inverse | the action again |

An inverse is offered only while it is still safe. For example, `git reset --keep <saved>` refuses on its own when local changes would be lost. The app shows what Git said and changes nothing.

## Core API
All functions are on `Repo` in `src/git.rs`. Each returns `io::Result`. Each write function first calls `required`, then reads `state` and refuses a state the table above does not allow. Errors are plain sentences that follow DESIGN.md.

| Function | Inputs | Returns | Errors |
|---|---|---|---|
| `status` | none | adds `state`, `head` (full commit name or null) | as now |
| `branches` | none | name, commit, current, worktree folder, merged into `HEAD`, time | not tracked |
| `create_branch` | name, start commit or none for `HEAD` | nothing | bad name, name taken, no commit yet |
| `switch` | branch name | nothing | bad name, unknown branch, held by another worktree, local work in the way (with the file list) |
| `delete_branch` | name | saved ref | current branch, held by a worktree, not merged |
| `undo_commit` | none | saved ref | no commit, first commit, state not `ready` |
| `go_back` | commit | saved ref | not an ancestor of `HEAD`, local work in the way |
| `revert` | commit | saved ref, `state` | merge commit, conflict (state becomes `reverting`) |
| `stashes` | none | commit, index, time, text | not tracked |
| `stash_save` | text | commit | nothing to save |
| `stash_apply` | commit | `state` | unknown save, local work in the way, conflict |
| `stash_drop` | commit | saved ref | unknown save |
| `merge` | branch name | `state` and conflict list | bad name, local work in the way, conflict, a hook refused |
| `conflicts` | none | path and kind (`both changed`, `deleted by us`, `deleted by them`, `both added`) | state not `merging` or `reverting` |
| `take` | path, side (`ours` or `theirs`) | nothing | path not in the conflict list, that side has no version |
| `abort` | none | nothing | state not `merging` or `reverting` |
| `finish` | none | commit | conflicts left, a hook refused |
| `tags` | none | name, commit, text or none | not tracked |
| `create_tag` | name, commit, text or none | nothing | bad name, name taken |
| `delete_tag` | name | saved ref | unknown tag |
| `worktrees` | none | folder, commit, branch or none | not tracked |
| `add_worktree` | folder, branch, new branch name or none | nothing | bad folder, branch held, bad name |
| `remove_worktree` | folder | saved ref | the main folder, changes in it, unknown folder |
| `actions` | none | the last undo records for this repository | not tracked |
| `reverse` | undo record id | nothing | record gone, inverse no longer safe |

`reverse` reads the record that the action wrote (question 2). It runs the inverse from the undo table.

## Tauri commands
All are in `desktop/src-tauri/src/ipc/git.rs`. Each takes `project`. Each holds the `History` lock. Each write command first checks that no run is writing in the project. Commands that change files save a checkpoint first. If the checkpoint fails, the command stops before Git runs.

`git_branches`, `git_branch_create`, `git_switch`, `git_branch_delete`, `git_undo_commit`, `git_go_back`, `git_revert`, `git_stashes`, `git_stash_save`, `git_stash_apply`, `git_stash_drop`, `git_merge`, `git_conflicts`, `git_take`, `git_abort`, `git_finish`, `git_tags`, `git_tag_create`, `git_tag_delete`, `git_worktrees`, `git_worktree_add`, `git_worktree_remove`, `git_actions`, `git_reverse`.

The existing `git_status`, `git_init`, `git_commit`, `git_log`, `git_files`, `git_diff` and `git_put_back` stay.

## The Commits view
The dialog keeps its current sections. New sections follow DESIGN.md. Interface text has no colons and no dashes. The theme is dark only. Every control works by keyboard and meets WCAG 2.2 AA.
1. A top line names the branch, for example "On main". With no branch it says "Not on a branch". A Branches menu lists branches and offers Switch, New branch and Delete.
2. During a merge or revert, a banner says "Merging feature into main" or "Reverting a commit". It lists the files that need a decision. Each file has See, Keep mine and Take theirs. The banner has Finish and Stop merging. Finish stays disabled while a file needs a decision.
3. Each earlier commit gets Undo this commit (last commit only), Go back here, Revert and Add a tag.
4. A Saved aside section lists saves with Apply and Delete. A Save aside button sits next to Commit.
5. A Tags section and a Worktrees section list items with Delete or Remove.
6. A Recent actions list shows the last actions with Undo for each. After any action, the note says what changed and that Undo is in Recent actions.
7. When a run is writing in the project, write controls are disabled. A line says "An agent is changing files here. Git actions wait until it finishes."

### What a destructive action asks first
The confirm row names the effect and the way back, then offers the action and Not now.
| Action | The confirm row says |
|---|---|
| Go back here | Your branch moves back to this commit. Later commits stay in Recent actions |
| Undo this commit | The commit goes away. Its changes stay in your folder, ready to commit |
| Revert | A new commit undoes the changes of this one |
| Delete a branch | The branch name goes away. Its commits stay in Recent actions |
| Delete a save | The save goes away. You can bring it back from Recent actions |
| Delete a tag | The tag goes away. You can bring it back from Recent actions |
| Stop merging | Your choices in this merge are lost. Your folder goes back to how it was |
| Keep mine or Take theirs | The file in your folder is replaced with that version |
| Remove a worktree | The worktree folder is removed. The branch and its commits stay |
| Apply a save | Saved changes go into your folder. A restore point is saved first |

Switch, create a branch, save aside, create a tag and add a worktree ask nothing. They lose no work.

## Agents, checkpoints and the person's Git
1. Providers cannot call any M17 command. Only the renderer calls them, and only after a click by the person.
2. A write command refuses while a run in that project has status `running` and `may_write` is true. A new store function `writing_run(project)` gives this. A read command still works.
3. A run that starts while a Git action holds the `History` lock waits for the lock before its first checkpoint.
4. M16 checkpoints live in a private Git dir under the app data folder. M17 never reads or writes that dir. M16 never writes refs in the person's repository.
5. Hidden refs use only `refs/messy-bun/`. M16 uses none of that namespace.
6. If another program holds `index.lock`, Git refuses. The app shows what Git said. The app never deletes a lock file.
7. An agent that runs Git itself is governed by M14 approvals, not by M17.

## Security rules
1. Argument lists only. Never a shell, never a string that Git splits.
2. Every branch or tag name passes `git check-ref-format --branch` (or `refs/tags/<name>` for tags). The app also refuses a name that starts with `-`, `refs/` or `@`, a name equal to `HEAD`, a control character and over 200 bytes. Git accepts `@` and `refs/heads/x`, so this extra check is required.
3. Every name goes after `--end-of-options`. Every path goes after `--`. Every commit is a full commit name from `commit_id`.
4. A save is picked by its commit name. The app finds its `stash@{n}` under the `History` lock, right before the drop.
5. `take` accepts only a path that `conflicts` listed. `--literal-pathspecs` stays on.
6. A worktree folder must be absolute. It must not exist or must be empty. It must not be inside the opened folder, inside the app data folder, a drive root or the home folder.
7. The app never passes `--force`, `-D`, `--hard`, `-f` or `clean`.
8. Hooks run. The view says so before Merge and Finish when the project has `pre-merge-commit`, `commit-msg`, `post-checkout` or `post-merge`. A refused hook leaves Git's state, and the view shows it.
9. No editor opens. Every command that could open one gets `--no-edit`. Stdin stays closed.
10. Windows paths. The folder loses its `\\?\` prefix before Git sees it. Paths from Git are compared as Git gives them, with forward slashes. Branch names that differ by letter case only are refused by Git, and the app shows that refusal.
11. Line endings. The app does not set `core.autocrlf` or `core.eol`. The person's settings apply. Tests set `core.autocrlf=false`, except one test that sets it to `true`.
12. Inherited `GIT_DIR` and the other `REDIRECTS` stop every action, as now.
13. Output from Git, hooks and file names is untrusted text. The view shows it as text.

## Tests
The seam is `Repo` with real Git in a temp folder, using the helpers in `tests/git.rs`. The store seam is the `runs` table.
| Test | Proves |
|---|---|
| `lists_branches_and_marks_the_current_one` | criteria 1 |
| `creates_and_switches_to_a_branch` | 2 |
| `refuses_a_switch_that_would_overwrite_local_work` | 3 |
| `refuses_a_switch_over_an_untracked_file` | 3 |
| `refuses_branch_names_that_look_like_options_or_refs` | 4 |
| `deletes_a_merged_branch_and_brings_it_back` | 5, 18 |
| `refuses_to_delete_an_unmerged_or_current_branch` | 5 |
| `undoes_the_last_commit_and_keeps_the_work_then_redoes_it` | 6, 18 |
| `goes_back_and_returns_to_where_it_was` | 7, 18 |
| `refuses_to_go_back_over_local_work_the_reset_touches` | 7 |
| `reverts_a_commit_and_undoes_the_revert` | 8, 18 |
| `a_revert_conflict_can_be_aborted_or_finished` | 8, 10 |
| `saves_staged_unstaged_and_new_work_aside_and_applies_it_back` | 11 |
| `drops_a_save_and_brings_it_back` | 12, 18 |
| `a_save_that_conflicts_stays_in_the_list` | 11 |
| `a_clean_merge_makes_a_commit_and_can_be_undone` | 9, 18 |
| `a_conflict_lists_files_and_takes_ours_or_theirs` | 10 |
| `a_side_that_deleted_the_file_is_taken_by_removing_it` | 10 |
| `aborting_a_merge_puts_the_folder_back` | 10 |
| `finish_is_refused_while_a_conflict_is_left` | 10 |
| `a_refused_merge_hook_leaves_a_merge_to_finish_or_abort` | 10, 16 |
| `creates_and_deletes_tags_and_brings_one_back` | 13, 18 |
| `adds_lists_and_removes_a_worktree` | 14 |
| `refuses_to_remove_a_worktree_with_changes` | 14 |
| `refuses_a_worktree_inside_the_opened_folder` | 14 |
| `status_names_the_state_during_merge_and_revert` | 15 |
| `no_action_touches_refs_outside_heads_tags_stash_and_messy_bun` | 17 |
| `a_crlf_file_stays_clean_after_a_switch` | 20 |
| `a_writing_run_blocks_git_actions_in_its_project` (store test) | 19 |

The Commits view runs once in the built app on a real project (criterion 21).

## Acceptance criteria
Each one is yes or no.
1. Does the view list every local branch and mark the current one?
2. Can the person create a branch and switch to it?
3. Is a switch refused, with nothing changed, when it would overwrite a local change or an untracked file?
4. Are branch and tag names that start with `-`, `refs/` or `@`, or that Git refuses, rejected before Git runs?
5. Can a merged branch be deleted, while an unmerged or current branch cannot?
6. Does Undo this commit keep the changes in the folder and the staging area?
7. Does Go back here refuse, with nothing changed, when local work would be lost?
8. Does Revert make one new commit, and does a revert conflict reach the `reverting` state?
9. Does a clean merge finish with no prompt and no editor?
10. In a conflict, does the view list the files, and do Keep mine, Take theirs, Stop merging and Finish work as the undo table says?
11. Does Save aside keep staged, unstaged and new files, and does Apply bring all three back as they were?
12. Can a dropped save be brought back?
13. Can tags be listed, created and deleted?
14. Can worktrees be listed, added and removed, with removal refused when the worktree has changes?
15. Does the view show the current branch, no branch, a merge in progress or a revert in progress?
16. Does a refused hook leave a state the person can finish or abort from the view?
17. Does every action except Create a branch, Create a tag and Add a worktree save a hidden ref or a checkpoint before it changes anything?
18. Does every action in the undo table have a working inverse, proved by a test?
19. Is every write action refused while a run with `may_write` is running in the same project?
20. Does any command set `core.autocrlf`, pass `--force`, or contact a remote? The answer must be no.
21. Did a person click through branches, a merge with a conflict, a save aside and an undo in the built app?
22. Do `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test --locked`, the desktop clippy and `npm --prefix desktop run build` pass?

## Open questions
1. **Where do hidden refs live?**
   a. `refs/messy-bun/undo/<time>` in the person's repository. They keep the commits safe from garbage collection. They show in `git log --all`.
   b. Only commit names in the app database. Garbage collection can remove those commits after the reflog expires.
   c. Both, with the app database as the list and the refs as the keep alive.
   Recommendation c, with a cap of 100 refs per repository. The oldest ref goes when the cap is reached.
2. **Where is the undo record kept?**
   a. A new table in the app database, keyed by project.
   b. The reflog message of the hidden ref.
   Recommendation a. It survives a reflog expiry and is easy to list.
3. **Is a branch that is not merged ever deleted?**
   a. Never in this slice.
   b. Yes, with `-D` after a hidden ref and a second confirmation.
   Recommendation a. Scope says merged only.
4. **Does Save aside include new files?**
   a. Yes, `--include-untracked`, never ignored files.
   b. No, tracked files only.
   Recommendation a. Without it, new files stay behind and look lost.
5. **Does a merge fast forward when it can?**
   a. Git's default. Fast forward when possible.
   b. Always `--no-ff`, so every merge has a commit and the hook runs.
   Recommendation a. It matches every other Git program.
6. **Where does a new worktree go by default?**
   a. A sibling folder `<parent>/<folder>-worktrees/<branch>`, which the person can change.
   b. Under the app data folder.
   Recommendation a. App data is refused by rule 6, and the person can find a sibling folder.
7. **Which runs block Git actions?**
   a. Only runs with `may_write` in the same project.
   b. Any running run in the same project.
   Recommendation a. A read-only run cannot change Git state.
8. **What does a switch with changes that Git carries do?**
   a. Switch, and the note says the uncommitted changes came along.
   b. Ask the person to save aside first.
   Recommendation a. It is Git's own behaviour and loses nothing.
9. **Is a merge commit revertable?**
   a. No in this slice. The view says why.
   b. Yes, with `-m 1`.
   Recommendation a. Picking a parent needs an explanation that this slice does not have.
