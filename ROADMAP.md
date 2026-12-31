# Roadmap

Kanbus plans its work on its own board. This page says where it is heading and what it has decided not to do. For the current list, run `kbs list --status open` or read `project/issues`.

## Core and experimental

**Core:** both CLIs, the console, git sync, the wiki, the issue hierarchy, workflows, policy rules, agent provenance and methodologies.

**Experimental:** the issue router, coordination and mutual exclusion, MQTT gossip, Jira, Snyk and GitHub sync, the VS Code extension, and the cloud API (which stays Preview).

Experimental areas get fixes only until the checkpoint on 2027-02-14. The goal until then is that people outside Anthus use Kanbus in real repositories, so the effort goes into the core. What resumes after the checkpoint depends on what those people ask for.

## Direction

- Make local files and shared git boards dependable. Only local files are fully supported today; files in the cloud are labeled Early, and S3/DynamoDB storage is labeled Preview.
- Keep LLM features (right-now summaries, standups) clear about what data they send. See [what leaves your machine](docs/DATA_FLOW.md).
- Keep Python and Rust as two full implementations that behave identically, enforced by the shared Gherkin specs.
- Pluggable methodologies, so process opinions live in bundles and not in the core.

## Out of scope for now

These are deliberate decisions, not oversights:

- File attachments on issues
- Time estimates and story-point tracking
- Bulk export to CSV or other formats (the issue files are plain JSON in your repository)
- Internationalization of the CLI and console

## Supported platforms

Prebuilt `kbs` and `kbsc` binaries are published for Linux, macOS (Apple Silicon and Intel) and Windows. The full Rust test suite runs on Linux only. The Python CLI runs wherever Python 3.11 or later does. The VS Code extension is experimental (version 0.1.0).

## Governance

Kanbus is maintained by Anthus. Maintainers decide what is merged; the [contributing guide](CONTRIBUTING.md) describes how to propose a change.
