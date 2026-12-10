# Lifecycle Hooks

Lifecycle hooks are a first-class Kanbus integration surface for running project-defined logic on command lifecycle boundaries.

**Not coding-agent compaction hooks.** Kanbus CLI lifecycle hooks fire on `kbs` command boundaries. Coding-agent compaction reinjection (Claude Code SessionStart `compact`, Cursor `preCompact`, and so on) is documented separately in [Agent Compaction and Right-Now Elicitation](AGENT_COMPACTION_RIGHT_NOW.md).

The hook engine is implemented with behavior parity in Python and Rust CLIs.

## Core model

- `HookPhase`: `before` or `after`
- `HookEvent`: normalized lifecycle event name (see catalog below)
- `HookInvocation`: canonical JSON payload delivered to hooks
- `HookResult`: execution outcome metadata (success, timeout, exit code, duration, message)
- `HookHandler`: execution contract (external command handler in v1)

## Event catalog (v1)

Mutating operations:

- `issue.create`
- `issue.update`
- `issue.close`
- `issue.delete`
- `issue.comment`
- `issue.dependency`
- `issue.promote`
- `issue.localize`

Read operations:

- `issue.show`
- `issue.list`
- `issue.ready`

## Runtime semantics

- Hooks run at CLI lifecycle boundaries in both native and Beads compatibility modes.
- Before-hooks on mutating operations are fail-closed by default.
- After-hooks are non-blocking observers.
- External hooks receive JSON payload via `stdin`.
- Per-hook controls: `blocking`, `timeout_ms`, `cwd`, and `env`.

Global disable controls:

- CLI flag: `--no-hooks`
- Environment variable: `KANBUS_NO_HOOKS=1`

## Configuration (`.kanbus.yml`)

```yaml
hooks:
  enabled: true
  run_in_beads_mode: true
  default_timeout_ms: 5000
  before:
    issue.update:
      - id: validate-update
        command: ["./hooks/validate-update.sh"]
        timeout_ms: 1200
  after:
    issue.create:
      - id: notify-created
        command: ["./hooks/notify-created.sh"]
        env:
          WEBHOOK_URL: "https://example.invalid/hooks"
```

Hook entry fields:

- `id` (required)
- `command` (required argv list)
- `blocking` (optional)
- `timeout_ms` (optional)
- `cwd` (optional)
- `env` (optional map of string->string)

Validation checks:

- unknown events are rejected
- empty event hook lists are rejected
- duplicate hook IDs are rejected per phase/event
- command and `cwd` paths are validated by `kbs hooks validate`

## Invocation payload contract

All hooks receive a stable envelope:

```json
{
  "schema_version": "kanbus.hooks.v1",
  "phase": "after",
  "event": "issue.create",
  "timestamp": "2026-03-08T16:31:44.021Z",
  "actor": "dev@example.com",
  "mode": {
    "beads_mode": false,
    "project_root": "/repo",
    "working_directory": "/repo",
    "runtime": "python|rust"
  },
  "operation": {}
}
```

`operation` includes event-specific context (identifiers, filters, before/after issue snapshots when available).

## Policy guidance alignment

Policy guidance now runs through the lifecycle hook engine as a built-in provider.

- Preserves existing policy DSL and guidance semantics.
- Fires on post-operation events where policy guidance already applied (`create`, `update`, `close`, `delete`, `show`, `list`, `ready`).
- `--no-guidance` and `KANBUS_NO_GUIDANCE` suppress policy guidance only.
- External project hooks remain active unless hooks are globally disabled.

## Trust and executed code

Hooks run arbitrary commands from `.kanbus.yml`, so a cloned repository must not be able to run code on your machine just because you used `kbs` in it. External hooks stay inert until you approve them for that clone, the same way `direnv allow` works.

- Approval is stored outside the repository, in `~/.kanbus/trusted-hooks.json` (override the location with `KANBUS_HOOK_TRUST_FILE`).
- An approval is keyed by the repository path and a fingerprint of the hook configuration. Editing any hook command, working directory or environment invalidates the approval.
- While hooks are unapproved, Kanbus prints one notice per command and skips the external hooks. The built-in policy guidance provider is unaffected.
- `kbs hooks trust` approves the hooks currently defined; `kbs hooks untrust` withdraws that approval. Review them first with `kbs hooks list`.
- In CI, where nobody can run `kbs hooks trust`, set `KANBUS_TRUST_HOOKS=1` for jobs that run repositories you control.

## CLI operations

```bash
# inspect lifecycle hooks
kbs hooks list

# validate configuration and executable paths
kbs hooks validate

# approve or withdraw approval of this repository's hooks on this machine
kbs hooks trust
kbs hooks untrust

# disable all hooks for one command
kbs --no-hooks list

# disable all hooks for a shell session
KANBUS_NO_HOOKS=1 kbs list
```
