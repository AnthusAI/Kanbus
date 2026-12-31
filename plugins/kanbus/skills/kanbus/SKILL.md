---
name: kanbus
description: Track work on the Kanbus board in this repository. Use when a repository has a .kanbus.yml file and you are planning, starting, finishing or looking up tasks, bugs and stories, or when the user asks about the board.
---

# Kanbus

The board is a set of files under `project/` in this repository. People and agents share it, and git carries it between clones. Work with it only through the CLI: never read or edit the files under `project/issues/` or `project/events/`.

Use `kbs`. A Python installation provides the same commands as `kanbus`.

If `CONTRIBUTING_AGENT.md` exists, read it first: it holds this repository's rules and they override this page. If there is no `.kanbus.yml`, ask the user before running `kbs init`.

## Look before you work

```bash
kbs now --raw                        # work in progress, without LLM summaries
kbs ready                            # issues with nothing blocking them
kbs list --status open
kbs show <id>
```

## Record the work

```bash
kbs create "Fix the login redirect" --type bug --priority 1 --parent <epic-id>
kbs update <id> --status in_progress
kbs comment <id> "What I found and what I will try next"
kbs close <id> --comment "What changed"
```

- Create or pick an issue before changing code, and set it to `in_progress` when you start.
- Types are `initiative`, `epic`, `story`, `task`, `bug`, `chore` and `sub-task`. Priorities run from 0 (critical) to 4.
- Add `--agent-platform "Claude Code" --agent-model <model> --agent-name <name>` to `create`, `update` and `comment` to record who acted.
- Comment on decisions, dead ends and next steps so the next session can continue.

## Share the board

```bash
kbs commit                           # commit board changes only
kbs sync                             # merge and push the board when others use it too
```

Follow the repository's git rules before pushing.

`kbs <command> --help` documents every option.
