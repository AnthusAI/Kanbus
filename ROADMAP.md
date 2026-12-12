# Roadmap

Kanbus plans its work on its own board. This page says where it is heading and what it has decided not to do. For the current list, run `kbs list --status open` or read `project/issues`.

## Direction

- Make local files, files in the cloud, and S3/DynamoDB storage equally dependable. Only local files are fully supported today; the others are labeled Early or Preview.
- Grow LLM and decision-model features (right-now summaries, standups, the issue router) and make clear what data they send. See [what leaves your machine](docs/DATA_FLOW.md).
- Keep Python and Rust as two full implementations that behave identically, enforced by the shared Gherkin specs.
- Pluggable methodologies, so process opinions live in bundles and not in the core.

## Out of scope for now

These are deliberate decisions, not oversights:

- File attachments on issues
- Time estimates and story-point tracking
- Bulk export to CSV or other formats (the issue files are plain JSON in your repository)
- Internationalization of the CLI and console

## Supported platforms

Prebuilt `kbs` and `kbsc` binaries are published for Linux, macOS (Apple Silicon and Intel) and Windows. The full Rust test suite runs on Linux only. The Python CLI runs wherever Python 3.11 or later does. The VS Code extension is early (version 0.1.0).

## Governance

Kanbus is maintained by Anthus. Maintainers decide what is merged; the [contributing guide](CONTRIBUTING.md) describes how to propose a change.
