# Kanbus vs. Beads

Kanbus is a spiritual successor to [Beads](https://github.com/gastownhall/beads). Beads pioneered treating project management as part of the repository that coding agents work in, and Kanbus keeps that idea.

The two projects now store and share a board in different ways. This comparison was checked against the Beads 1.5.1 documentation on 2026-12-31. Beads moves quickly, so check its [current documentation](https://beads.gascity.com/) before deciding.

## At a glance

| | Beads 1.5.1 | Kanbus |
| :--- | :--- | :--- |
| **Storage** | A [Dolt](https://github.com/dolthub/dolt) database, a version-controlled SQL database | One JSON file per issue |
| **Sharing between machines** | `bd dolt push` and `bd dolt pull` against `refs/dolt/data` on the git remote | Ordinary commits and pull requests, or `kbs sync` |
| **Board changes in code review** | Kept apart from your branches and diffs | Part of the branch, visible in the diff |
| **Concurrent writers on one machine** | Single writer in the default embedded mode; server mode for more | Any process can write files; a change to an issue that moved underneath it is refused and retried |
| **Merging** | Cell-level merge by Dolt | Field-level merge driver for issue files |
| **Implementations** | Go | Python (`kanbus`) and Rust (`kbs`) running the same Gherkin specifications |

## When the difference matters

**Choose Kanbus** if you want the board to be plain files that you can read, diff and review with the code, with no database to run, back up or migrate.

**Choose Beads** if you want a SQL database with its own history and sync, a server that many writers share, or its wider set of agent and editor integrations.

## One file per issue

Kanbus stores each issue as `project/issues/<id>.json` and appends history to `project/events/`. Two people who change different issues touch different files. When two people change the same issue, `kbs sync` and the Kanbus merge driver combine the fields; see [Git sync](GIT_SYNC.md).

## Vocabulary

Kanbus uses the words most teams already use: initiative, epic, story, task, sub-task and bug. The hierarchy and workflows are set in `.kanbus.yml`.

## Coming from Beads

Kanbus imports the JSONL format that Beads exports. See [Migrating from Beads](MIGRATION.md).
