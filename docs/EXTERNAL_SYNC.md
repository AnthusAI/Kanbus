# Syncing from Jira, Snyk and GitHub

> **Experimental.** Jira, Snyk and GitHub sync may still change. It gets fixes only until the 2027-02-14 checkpoint; see the [roadmap](../ROADMAP.md#core-and-experimental).

Three commands import work from other systems into the board. They only pull; nothing is written back. Each accepts `--dry-run` to show what would change without writing files.

| Command | Imports | Credentials |
| --- | --- | --- |
| `kbs jira pull` | Jira issues | `JIRA_API_TOKEN` and `JIRA_USER_EMAIL` |
| `kbs snyk pull` | Snyk vulnerabilities, as bug issues | `SNYK_TOKEN` (OAuth bearer token or legacy API key) |
| `kbs github dependabot pull` | Dependabot alerts, as bug issues | `GITHUB_TOKEN` or `GH_TOKEN` |

Credentials come only from the environment, never from `.kanbus.yml`. A missing variable stops the command with a message naming it.

## Configuration

```yaml
jira:
  url: https://example.atlassian.net
  project_key: ABC
  sync_direction: pull
  type_mappings: {Story: story, Bug: bug}
  field_mappings: {}
snyk:
  org_id: 00000000-0000-0000-0000-000000000000
  min_severity: low
  parent_epic: kanbus-abc123
  repo: acme/widgets
github_security:
  repo: owner/repo
  dependabot:
    min_severity: low
    state: open
    parent_epic: kanbus-abc123
```

- `snyk.min_severity` and `github_security.dependabot.min_severity` take `critical`, `high`, `medium` or `low`. `snyk pull` also accepts `--min-severity`, `--org-id` and `--parent-epic` overrides.
- `parent_epic` is the id of the epic the imported bugs are attached under.
- `snyk.repo` and `github_security.repo` default to the repository named by the `origin` remote.
- Dependabot `state` defaults to `open`.

A later pull updates the issues it created before, matched by the upstream identifier, rather than creating duplicates. For tests, `KANBUS_SNYK_API_BASE` and `KANBUS_GITHUB_API_BASE` point the commands at a stand-in server.
