# Git sync for team boards

Kanbus boards live in git, so a team shares one board by sharing a repository. This page is the written contract for `kbs sync`, `kbs resolve` and the optional merge driver. The Rust (`kbs`) and Python (`kanbus`) implementations follow it exactly and both run the same fixture set in `testdata/board-merge/`.

## Board-branch model

The board stays on code branches (Option A). The board paths are `project/issues/` and `project/events/`. Nothing about where the board lives changes, so existing repositories need no migration.

`kbs sync` works on the current branch and its upstream:

1. Commits any uncommitted board changes (the same commit `kbs commit` makes).
2. Fetches the upstream branch.
3. Merges it into the current branch. Conflicts in board issue files are resolved with the merge rules below.
4. Pushes the current branch to its upstream.

Outcomes of the push step:

| Situation | What sync does |
| --- | --- |
| Push accepted | Reports `Synced`. |
| Push rejected because the remote moved | Fetches and merges again, up to three attempts. |
| Push refused because the branch is protected and takes pull requests only | Keeps the local merge and reports that a pull request is needed. Exit status is success. |
| No upstream configured | Reports that there is nothing to sync with. |
| Non-board files are modified | Refuses before doing anything and lists the files. |

Option B (the board on its own shared branch) is a later choice. Moving to it would need a one-time migration of each repository's board history and a change to every worktree's checkout. This design does not block it: the merge rules below do not depend on which branch carries the board.

GitHub ignores custom merge drivers when it merges a pull request. A pull request whose board files conflict is fixed locally by merging the base branch and running `kbs resolve`.

## Merge rules

The merge is a three-way merge of one issue's raw JSON: base (common ancestor), ours and theirs. The rules are symmetric: swapping ours and theirs gives byte-identical output, so two clones merging each other converge.

Unknown fields are preserved. Timestamps are kept as the strings they were written as. Output is pretty-printed JSON with two-space indentation, no trailing newline, keys in the order of the side that has more keys (a tie goes to the side with the greater canonical JSON), followed by keys only the other side has.

For every top-level field, in order:

- Equal on both sides, or changed on only one side: take the changed side.
- Changed differently on both sides (a conflict): choose a winner (see below) and report the field.

### Winner of a scalar conflict

1. For each side, find the latest event for this issue that sets the field to that side's value. `field_updated` events set `payload.changes.<field>.to`. `state_transition` events set `status` to `payload.to_status`. Latest means greatest `occurred_at`, then greatest `event_id`.
2. If both sides have such an event, the later one wins. If only one side has one, that side wins.
3. If neither does, the side with the later `updated_at` wins.
4. If still tied, the side whose value has the greater canonical JSON text (keys sorted, compact) wins.

The merge never reads the clock.

### Derived fields

These never count as conflicts.

- `updated_at`: the later of the two.
- `closed_at`: after merging `status`, take the later non-null `closed_at` among the sides whose `status` equals the merged status, otherwise `null`.
- `right_now_summary` and `right_now_updated_at`: both come from the side with the later `right_now_updated_at`. A missing value is oldest. A tie goes to the greater canonical JSON of the summary.

### Collections

- `labels` and `dependencies` merge as sets against the base. An element removed on either side is removed. Elements added on either side are added. Elements keep their base order and new elements follow in canonical JSON order. Dependencies are identified by their whole `{target, type}` object.
- `comments` merge by comment `id`. A comment deleted on either side stays deleted. A comment added on either side is kept. A comment edited differently on both sides takes the greater canonical JSON. The merged list is ordered by `created_at`, then `id`.
- `custom` is merged key by key with the scalar rule. Other object fields, such as `agent`, are scalars.

### Whole issues

- Changed on one side and deleted on the other: the edited issue is kept and the sync reports it. Edits are never silently discarded.
- Added on both sides with the same id: merged with an empty base.
- Event files have unique names and are never merged. Git unions them.

### History

A merge writes no event. Every field value in the merged issue already has the event that produced it, which is what the winner rule reads.

### Validation after merging

After merging, sync checks every issue it changed and reports warnings without changing data: a `parent` that does not exist, a dependency whose target does not exist, and a cycle among `blocked-by` dependencies. The merge result is still written so the board stays usable. `kbs doctor` shows the same problems later.

## Commands

- `kbs sync [--dry-run] [--no-push]`: described above. `--dry-run` fetches and reports what a merge would do (which issues change and which fields would conflict) without changing anything.
- `kbs resolve [PATH ...]`: resolves issue files left conflicted by any `git merge`, `git rebase` or `git pull`, using the same rules, then stages them. With no paths it resolves every conflicted issue file. Other conflicted files are left alone and listed.
- `kbs resolve --configure-driver`: sets up the optional merge driver for this clone only (`git config` plus `.git/info/attributes`, nothing committed). With it, plain `git pull` resolves issue conflicts by itself. Sync and resolve work without it.

## Fixtures

`testdata/board-merge/<case>/` holds `base.json`, `ours.json`, `theirs.json`, optional `events.json` (the issue's events), `expected.json` (the exact expected bytes) and `conflicts.json` (sorted names of conflicting fields). Both test suites merge ours and theirs, then theirs and ours, and compare bytes.

Cases: `status_vs_comment`, `title_event_time_wins`, `title_updated_at_fallback`, `title_canonical_tie`, `labels_set_merge`, `comments_both_added`, `comment_deleted_stays_deleted`, `dependencies_set_merge`, `closed_at_follows_status`, `right_now_newer_pair`, `unknown_fields_and_custom`, `unchanged_one_side`.
