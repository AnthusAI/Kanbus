# Machine-readable output

Agents and scripts can ask for JSON instead of text. Both CLIs (`kbs` and `kanbus`) produce the same documents.

## Commands with `--json`

| Command | Output |
| --- | --- |
| `create`, `update`, `close`, `show` | The issue as one JSON object |
| `list` | A JSON array of issues |
| `comment <id> <text>` | The new comment as one JSON object |
| `validate` | `{"valid": true, "errors": []}`, or `{"valid": false, "errors": ["..."]}` with exit status 1 |
| `ready`, `now`, `standup`, `wiki list`, `wiki render`, `wiki search`, `router plan`, `router recover` | Documented in the [CLI reference](CLI_REFERENCE.md) |

The issue object has the stored fields of the issue file: `id`, `title`, `description`, `type`, `status`, `priority`, `assignee`, `parent`, `labels`, `dependencies`, `comments`, `created_at`, `updated_at`, `closed_at`, `custom`, and `agent` when provenance was recorded. Fields the CLI adds only for display are left out. Unknown fields written by a newer Kanbus are kept as they are.

Output goes to standard output as indented JSON. With `--json`, status lines such as `Updated kbs-abc` are not printed.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Success |
| 1 | Any failure: not found, validation failure, invalid usage or I/O error. The message is on standard error as `Error: ...` |

Commands do not yet distinguish failure kinds with separate exit codes, and errors are not yet emitted as JSON; match on the message text if you need to tell failures apart.
