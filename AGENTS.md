## Project management with Kanbus

Use Kanbus for task management.
Why: Kanbus task management is MANDATORY here; every task must live in Kanbus.
When: Create/update the Kanbus task before coding; close it only after the change lands.
How: See CONTRIBUTING_AGENT.md for the Kanbus workflow, hierarchy, status rules, priorities, command examples, and the mistakes to avoid. Never inspect project/ or issue JSON directly (including with cat or jq); use Kanbus commands only.
Performance: Prefer kbs (Rust) when available; kanbus (Python) is equivalent but slower.
Warning: Editing project/ directly violates The Way. Do not read or write anything in project/; work only through Kanbus.
Git / PR policy: Rules for product-code commits, branch names, pull requests, and human approval live in this repository's AGENTS.md (outside this Kanbus section). CONTRIBUTING_AGENT.md covers Kanbus board mechanics such as `kbs commit`; follow AGENTS.md for product code and git workflow.

## Right-now WIP (`kbs now`)

Pull current board context on demand: `kbs now` (whole-project WIP tree), `kbs now --list` (flat), `kbs now --json --list` (machine-readable, includes priority), `kbs now <id>` (focused on an issue and its descendants; add `--list` for flat). Re-injection after context compaction is a hook pattern: [docs/AGENT_COMPACTION_RIGHT_NOW.md](docs/AGENT_COMPACTION_RIGHT_NOW.md).

## Tooling pointers

Details and examples: [docs/dev/agent-tooling.md](docs/dev/agent-tooling.md).

- **Install on PATH**: the agent environment only sees `/usr/local/bin`; run `tools/install-system.sh` (or `--mode symlink` to avoid reinstalling after each `cargo build --release`) so `kbs` and `kbsc` are always available.
- **Wiki Markus**: Kanbus wiki HTML uses Markus (`anthus-markus`, import `markusmd`). Never `pip install markus`; that is an unrelated PyPI package. Guide: [docs/WIKI_GUIDE.md](docs/WIKI_GUIDE.md#markus-renderer-not-pypi-markus).
- **VideoML (Kanb.us videos)**: render with `node scripts/render-videos.js`, upload with `scripts/upload-videos.js`; needs `VIDEOML_CLI`, `BABULUS_BUNDLE`, Node 20+. See [docs/dev/videoml-pipeline.md](docs/dev/videoml-pipeline.md).

## Console board screenshots (agents)

When asked to **see the board**, capture it with `kbs console screenshot` (not a text `kbs list`) and do not describe the board in prose. Layout flags: `--view all|initiatives|epics|issues`, `--expand-all`, `--expand <status>`, `--collapse <status>`, `--output <file>`. For a newsroom or pod board use `--view all --expand-all`. If the screenshot cannot express the requested layout, extend `kbs console screenshot` rather than substituting a text summary. Examples: [docs/dev/agent-tooling.md](docs/dev/agent-tooling.md).

### Console ports

Each project checkout needs a unique `console_port` in `.kanbus.yml`; the maintainer's port assignments are in [docs/dev/console-ports.md](docs/dev/console-ports.md).

# CRITICAL PROJECT POLICY: NO EMOJIS

**ZERO TOLERANCE: No emojis anywhere in this project**: code (comments, docstrings, errors), documentation, git commit messages, Kanbus issue titles and descriptions, CLI output, and test scenarios. Use clear, professional text.

## CRITICAL: No Backward Compatibility or Fallback Logic

**Strict, non-negotiable policy across the entire Kanbus project:**

- **NO backward compatibility code**: never preserve old code paths when moving to a new approach.
- **NO fallback logic**: never check multiple locations or try alternative approaches.
- **NO "support both ways"**: there is ONE correct way; implement only that.
- **NO legacy support**: old structures are upgraded through migration, not supported forever.
- If old data exists, fail with a clear error message; document migration paths separately (migration epic, Epic 14), not in runtime code.

Rationale and WRONG/RIGHT examples: [docs/dev/agent-tooling.md](docs/dev/agent-tooling.md#no-backward-compatibility-or-fallback-logic-rationale-and-examples).

## Code Style Standards

Full rules and examples: [docs/dev/code-style.md](docs/dev/code-style.md). Summary:

- **Python**: Ruff (`ruff check python/`) and Black (`black python/`) with zero warnings; Sphinx-style docstrings (`:param`, `:type`, `:return`, `:rtype`, `:raises`) REQUIRED on all public functions, classes, and modules; type hints on all signatures; Pydantic models at boundaries.
- **Rust**: `cargo clippy -- -D warnings` and `cargo fmt --check` with zero warnings; rustdoc (`///`, `//!`) REQUIRED on every public struct, enum, function, and method; `Result<T, E>` with `?`; error messages must match Python exactly; serde structs at boundaries.
- **Both**: long, clear, descriptive names with no abbreviations (`generate_issue_identifier()`, not `gen_id()`); NO line-level comments, block comments only for high-level rationale; small self-documenting functions; validation errors become clear user-facing messages.

## Behavior specs are authoritative (read this before coding)

Kanbus is **behavior-spec-first**. Gherkin scenarios in `features/` are the source of truth. Python (`python/`) and Rust (`rust/`) are **derived implementations** that must stay in parity with them. Do not invent CLI behavior in code and add a feature file later. For every behavior change:

1. Write or extend the Gherkin scenario in `features/` first (see `CONTRIBUTING_AGENT.md`, "The Rite of Gherkin").
2. Run the specs and confirm the new scenarios fail for the right reason.
3. Implement Python (step definitions in `python/features/steps/`, then production code) and Rust (step definitions in `rust/features/steps/`, then production code) so both pass the same scenarios with identical observable behavior.
4. Run `tools/check_spec_parity.py` and all quality gates; open a PR only when all gates pass.

Production code exists only to make failing specifications pass. Tasks and sub-tasks implement what the spec already describes; they do not define new behavior.

## Spec Parity Requirements

Python and Rust must produce identical behavior for the same inputs: same JSON key ordering, RFC3339 timestamps, 2-space pretty-printing (byte-for-byte comparison in tests), same error messages and exit codes, same CLI output formatting and order.

## Behave Tag Semantics

`behave.ini` defaults to `~wip ~console ~console-server ~slow`. Run console-server scenarios with `behave --tags "@console-server and not @slow"` and `KBSC_BINARY` set to the built kbsc. CI runs the main job with `~wip ~console-server ~slow` plus a `python-console-parity` job; `@slow` screenshot capture needs Playwright Chromium and is not in default CI. Tag details: [docs/dev/agent-tooling.md](docs/dev/agent-tooling.md#behave-tag-semantics).

## Quality Gates (All Must Pass)

Before any PR can merge:

1. **Format**: `black --check python/`, `ruff check python/`, `cargo fmt --check`, `cargo clippy -- -D warnings`.
2. **Documentation**: all Python functions have Sphinx docstrings; all Rust public items have doc comments.
3. **Spec parity**: `tools/check_spec_parity.py` passes (every step a feature uses exists in both implementations; it also lists one-sided definitions, which should shrink over time); `tools/check_command_parity.py` passes (no top-level command in only one CLI unless listed in `tools/parity/one_sided_commands.txt`).
4. **Behavior specs**: `behave` and `cargo test` pass.
5. **Coverage**: reports come from explicit tests; `tools/coverage_ratchet.py` passes against `config/coverage-baselines.json` (frozen ratchet; update baselines only intentionally with `--update-baseline`); the Rust/Python gap does not widen. Commands: [docs/dev/coverage-local.md](docs/dev/coverage-local.md); policy: [docs/RUST_COVERAGE.md](docs/RUST_COVERAGE.md).
6. **YAML test cases** (when implemented): both implementations pass identical vectors.
7. **Agent docs**: `kbs setup agents --force` leaves a clean tree unchanged, and `AGENTS.md` plus `CONTRIBUTING_AGENT.md` stay under 25 KB combined; move long reference material into `docs/` and link it.

## Git Flow Standards

**Product code** and **Kanbus board state** use different commit paths; do not infer branch or PR rules from CONTRIBUTING_AGENT.md.

### Branches

- **`main`**: stable, production-ready. Direct commits are restricted.
- **`develop`**: integration branch. Feature branches target `develop` via pull request.
- **Feature branches**: branch from `develop` (for example `feature/my-change` or `cursor/descriptive-name-<id>`); merge back through PR review.
- **Releases**: when `develop` is stable, merge `develop` into `main`.
- **Hotfixes**: may branch from `main` and merge to both `main` and `develop`.

### Kanbus board state in git

After you create, update, or close issues, run `kbs commit` then `git push origin develop` (the branch shared for board state). Never hand-edit issue JSON. Mechanics: CONTRIBUTING_AGENT.md.

### Product code and pull requests

- Implement product changes on feature branches; open pull requests into `develop`. Do not push product code directly to `main`.
- Cloud and local coding agents may commit and push feature branches and open draft PRs when run instructions require it; human review (Software Director ACCEPT) is required before merge unless explicitly waived.
- Check your branch (`git status`) first; branch from `develop` unless told otherwise; preserve uncommitted changes when switching branches.
- Do not amend or rewrite commits the user has already reviewed without explicit approval.
