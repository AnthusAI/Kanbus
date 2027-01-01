# Kanbus

**Track issues in your repository where your agents can participate.**

![Python CI](https://raw.githubusercontent.com/AnthusAI/Kanbus/badges/python-ci.svg)
![Rust CI](https://raw.githubusercontent.com/AnthusAI/Kanbus/badges/rust-ci.svg)
![Python Coverage](https://raw.githubusercontent.com/AnthusAI/Kanbus/badges/python-coverage.svg)
![Rust Coverage](https://raw.githubusercontent.com/AnthusAI/Kanbus/badges/rust-coverage.svg)
[![PyPI](https://img.shields.io/pypi/v/kanbus.svg)](https://pypi.org/project/kanbus/)
[![Crates.io](https://img.shields.io/crates/v/kanbus.svg)](https://crates.io/crates/kanbus)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

Kanbus keeps issues, events, and wiki pages as ordinary files next to your code, so people and coding agents share one board that travels with the repository. There is no database to run and no service to sign up for.

## Quick start

```bash
pip install kanbus        # installs the `kanbus` command
cargo install kanbus      # installs `kbs`, `kanbus` and the `kbsc` console
                          # or download kbs from GitHub Releases

kbs init                  # with pip, use `kanbus` in place of `kbs`
kbs create "Implement the login flow"
kbs list --status open
kbs show <id>
kbs commit                # commit board changes to git
```

Claude Code users can add the [Kanbus plugin](plugins/kanbus/README.md) with `/plugin marketplace add AnthusAI/Kanbus` and `/plugin install kanbus@kanbus`.

[Building from source](docs/dev/building-from-source.md) covers developer installs, and [Getting Started](docs/GETTING_STARTED.md) walks through your first board.

## Three ways to run it

| | Local files | Files in the cloud | S3 and DynamoDB |
| --- | --- | --- | --- |
| Where the board lives | `project/` in your working tree | `project/` in a shared git repository | A private S3 bucket indexed by DynamoDB |
| Who writes to it | You and your agents | Everyone with a clone, plus CI and cloud sandboxes | Signed-in users of a web application, through the Kanbus API |
| Status | Stable | Early; live updates over MQTT are optional and experimental | Preview, experimental |

All three use the same issue format, configuration, workflows, and validation. [Getting Started](docs/GETTING_STARTED.md) compares them and has a guide for each.

## Core and experimental

**Core**, where the effort goes: both CLIs, the console, git sync, the wiki, the issue hierarchy, workflows, policy rules, agent provenance and methodologies.

**Experimental**, usable but getting fixes only for now: the issue router, coordination and mutual exclusion, MQTT gossip, Jira, Snyk and GitHub sync, the VS Code extension, and the cloud API (Preview). The [roadmap](ROADMAP.md#core-and-experimental) says why and for how long.

## Why files

- **One issue per file.** Parallel edits by people and agents merge cleanly, and every issue has a stable path you can link to from GitHub.
- **Git is the history.** Branches, reviews, blame, and revert work on the board exactly as they do on code.
- **Familiar vocabulary.** Initiatives, epics, tasks, and sub-tasks are the Jira terms models already know, with a small core model of status, priority, and dependencies.
- **A wiki that reads the board.** Markdown pages render with live issue data, so planning documents reflect the real state of the project.
- **Agent provenance and WIP.** Writes can record which agent and model acted, and `kbs now` reinjects work in progress after an agent's context is compacted.

Kanbus is a spiritual successor to [Beads](https://github.com/gastownhall/beads). Where Beads keeps the board in a Dolt database, Kanbus keeps it in plain files that are committed and reviewed with your code, and it imports Beads JSONL exports. See [Kanbus vs. Beads](docs/VS_BEADS.md) and [Migrating from Beads](docs/MIGRATION.md).

## Two implementations

Kanbus ships a Python CLI (`kanbus`) and a Rust CLI (`kbs`, plus the `kbsc` console server). They are separate, complete implementations that run the same Gherkin behavior specifications in [`features/`](features), so commands, output, and file formats match. Python installs with `pip` and is the lighter dependency; Rust is faster on large boards.

The index daemon is opt-in: set `KANBUS_DAEMON=1` to let read-heavy commands use an automatically started daemon, and see `kbs daemon-status` and `kbs daemon-stop`. Without it, commands never start or wait for a background process.

## Console

Prebuilt `kbs` and `kbsc` binaries are published for Linux, macOS (Apple Silicon and Intel) and Windows. The Rust test suite runs on Linux only. The Python CLI runs anywhere Python 3.11 or later does, and its install is checked on Linux, macOS and Windows.

`kbsc` serves a web board for the repository you run it in, on the `console_port` from `.kanbus.yml` or `http://127.0.0.1:5174/`. Prebuilt binaries embed the frontend, and `kbs console screenshot` captures the board as a PNG. See [Getting Started](docs/GETTING_STARTED.md) for installation and `./dev.sh` for development.

## Documentation

- [Documentation site](https://kanb.us/docs/) and [Getting Started](docs/GETTING_STARTED.md)
- [Concepts and data model](docs/CONCEPTS.md)
- [CLI reference](docs/CLI_REFERENCE.md) and [configuration](docs/CONFIGURATION.md), both generated from the code
- [Methodologies](docs/METHODOLOGIES.md): pluggable process guidance for your agents
- [Realtime collaboration](docs/REALTIME.md) (experimental), [wiki guide](docs/WIKI_GUIDE.md), [lifecycle hooks](docs/LIFECYCLE_HOOKS.md)
- [Agent compaction and right-now summaries](docs/AGENT_COMPACTION_RIGHT_NOW.md); run `kbs setup ai` once to store an LLM key for AI features, and see [what leaves your machine](docs/DATA_FLOW.md)
- [Architecture](docs/ARCHITECTURE.md) and [troubleshooting](docs/TROUBLESHOOTING.md)
- [Roadmap](ROADMAP.md), [contributing](CONTRIBUTING.md) and [code of conduct](CODE_OF_CONDUCT.md)

## Questions and problems

Ask in [GitHub Discussions](https://github.com/AnthusAI/Kanbus/discussions), or see [Getting help](docs/GETTING_HELP.md) for how to report a problem.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Report vulnerabilities as described in [SECURITY.md](SECURITY.md).

## License

MIT. Built by [Anthus AI Solutions](https://anth.us), who use Kanbus so agents and humans share one board.
