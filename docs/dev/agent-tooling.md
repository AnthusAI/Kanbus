# Agent tooling reference

Detail behind the short pointers in AGENTS.md.

## Console board screenshots

When the user or Quality asks to **see the board**, capture it with `kbs console screenshot` (not a text `kbs list`). Set layout flags on the command so the PNG matches the ask; do not describe the board in prose when a screenshot can show it.

```bash
# Default: light mode, console default type filter, config-collapsed columns stay collapsed
kbs console screenshot

# Newsroom / pod board: every issue type, every column expanded (backlog, blocked, closed, etc.)
kbs console screenshot --view all --expand-all --output board.png

# Single-type views match the console tabs (initiatives, epics, issues)
kbs console screenshot --view epics --expand-all

# Expand or collapse specific status columns (status keys from .kanbus.yml)
kbs console screenshot --expand backlog --expand closed
kbs console screenshot --collapse in_progress
```

`--view all` uses the console `?type=all` filter (the "All" type selector). `--view initiatives|epics|issues` navigates to that tab path. Column expand/collapse is applied in the headless capture session (Playwright), not via deprecated `kbs console view` / `collapse-column` live-control commands.

If screenshot cannot express the requested layout, extend `kbs console screenshot` in Kanbus rather than substituting a textual board summary.

## System-wide kbs/kbsc install (agent PATH)

The agent environment only sees `/usr/local/bin` by default. To ensure `kbs` and `kbsc` are always available without PATH hacks, use the repo helper:

```bash
tools/install-system.sh
```

To avoid reinstalling after every build, use a one-time system-wide symlink:

```bash
tools/install-system.sh --mode symlink
```

This may require sudo once to create the links in `/usr/local/bin`. After that, rebuild with `cargo build --release` and the symlinks will pick up the new binaries automatically.

## Wiki Markus rendering

Kanbus wiki HTML uses [Markus](https://anthusai.github.io/Markus) (`anthus-markus`, import `markusmd`). **Do not `pip install markus`** — PyPI `markus` is Mozilla's metrics library and is unrelated.

- Rust `kbs`: built-in `wiki_markus` (no separate install)
- Python `kanbus`: `anthus-markus` from PyPI, installed via `pip install -e python`
- Smoke test: `kbs wiki render project/wiki/index.md --html | grep markus-document`

Full guide: [docs/WIKI_GUIDE.md](docs/WIKI_GUIDE.md#markus-renderer-not-pypi-markus).

## No backward compatibility or fallback logic: rationale and examples

**This is a strict, non-negotiable policy across the entire Kanbus project:**

- **NO backward compatibility code**: Never preserve old code paths when updating to a new approach
- **NO fallback logic**: Never check multiple locations or try alternative approaches
- **NO "support both ways"**: There is ONE correct way, implement that way only
- **NO legacy support**: Old structures are upgraded through migration, not supported forever
- **ONE way to do things**: If there's a new metadata location, use ONLY that location

**Why this matters:**
- Fallback logic creates exponential complexity
- Multiple code paths mean multiple failure modes
- Backward compatibility prevents evolution
- "Just in case" code becomes permanent debt

**What to do instead:**
- Implement the current, correct approach cleanly
- If old data exists, fail gracefully with clear error messages
- Document migration paths separately (don't mix with runtime code)
- Use the migration epic (Epic 14) for structured data migration

**Examples of what NOT to do:**
```python
# WRONG - trying both locations with fallback
try:
    config = load_from_new_location()
except:
    try:
        config = load_from_old_location()  # NO! Don't do this!
    except:
        config = default_config()
```

**Examples of what TO do:**
```python
# RIGHT - one location, clear error
try:
    config = load_configuration_from_project_directory()
except FileNotFoundError as error:
    raise ConfigurationError(
        "No config.yaml found in project/ directory. "
        "Run 'kanbus init' to initialize a new project."
    ) from error
```

## Behave tag semantics

The Python behavior specs use tags to control which scenarios run by default and in CI:

- **`~wip`**: Excluded by default. Work-in-progress scenarios that are not yet ready.
- **`~console`**: Console UI scenarios excluded by default (require console features).
- **`~console-server`**: Scenarios that require a running kbsc are excluded by default. Run only when `KBSC_BINARY` is set or in the dedicated CI job that builds kbsc first.
- **Local full run**: `behave` uses the `behave.ini` default tags, `~wip ~console ~console-server ~slow`.
- **Console-server only**: `behave --tags "@console-server and not @slow"` with `KBSC_BINARY` set to the path to the built kbsc binary.

CI runs the main behave job with `~wip ~console-server ~slow` and a separate `python-console-parity` job that builds kbsc and runs `behave --tags "@console-server and not @slow"`. Live `@slow` screenshot capture requires Playwright Chromium and is not part of default CI.

