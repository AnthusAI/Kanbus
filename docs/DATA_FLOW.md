# What leaves your machine

Kanbus keeps the board in files in your repository. Nothing is sent anywhere unless a feature below is in use. This page lists every feature that transmits data, what it sends, who receives it, and how to turn it off.

Kanbus has no remote telemetry. The `.kanbus/telemetry` data is a local console log that never leaves your machine.

## LLM features

LLM features are on by default and need a provider key, which `kbs init` offers to store and `kbs setup ai` stores in `~/.kanbus.env` (mode `600`). Without a key they do nothing and print a one-line hint. Kanbus routes calls through LiteLLM to the provider you configure (`ai.provider` and `ai.model` in `.kanbus.yml`); point `LITELLM_API_BASE` at your own proxy to keep traffic inside your network.

| Feature | When it runs | What is sent | How to turn it off |
| --- | --- | --- | --- |
| Right-now summaries | When `kbs now` or the console Now panel shows an issue whose summary is missing or stale. Board-mutating commands never call an LLM | The issue's title, description, status and its direct children's text | `right_now.enabled: false` |
| Standup rollups | `kbs standup` | Right-now summaries and titles of issues in the standup window | Do not run the command |
| Issue summaries | `kbs summarize` | The text of the issue you ask it to summarize | Do not run the command |
| Lifecycle compaction | `kbs lifecycle compact` | The text of the issues being compacted | Do not run the command |
| Issue router agents | When the issue router dispatches an agent (`router.workflow`) | The issue package an agent is assigned, to the provider profile you configured | Disable the router or its provider profile |

Each LLM call is logged locally in `project/events/llm_usage.jsonl`; `kbs cost` reports totals.

## Network sync and collaboration

| Feature | What is sent | To whom | How to turn it off |
| --- | --- | --- | --- |
| Realtime gossip (MQTT) | Issue events, so collaborators see changes before Git catches up | The broker URL in `realtime.broker`. The default `auto` makes the CLI publish nothing; only the console discovers a local broker | `KANBUS_REALTIME_TRANSPORT` or `realtime` settings; see [Realtime](REALTIME.md) |
| Jira sync | Issues you choose to push or pull | Your Jira site | Do not run the sync command |
| GitHub and Snyk sync | Security findings are pulled into the board; credentials are sent only to those services | GitHub and Snyk APIs | Do not run the sync command |
| Cloud storage and API | Board reads and writes | The Kanbus API you deploy | Use local files |
| Console (`kbsc`) | Serves the board on your network (see `CONSOLE_HOST` in [Environment variables](ENVIRONMENT_VARIABLES.md)) | Machines that can reach the port | `CONSOLE_HOST=127.0.0.1` |

Git itself sends your repository, including `project/`, to whatever remote you push to.

## Credentials

Keys live in `~/.kanbus.env` or your shell environment, never in `.kanbus.yml`. See [Security](../SECURITY.md#trust-and-executed-code) for what executes code on your machine.
