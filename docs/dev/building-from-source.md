# Building from source

This repository contains two implementations of Kanbus: Python and Rust. Both use the same Gherkin specs.

## Prerequisites

- Git
- Python 3.11+
- Rust 1.88+ (the repo root `rust-toolchain.toml` pins the compiler for rustup and CI)

## Python (developer install)

```bash
python -m venv .venv
source .venv/bin/activate
pip install -e "python[dev]"
```

The `dev` extra adds the test and lint tools and the optional `ai` extra (LiteLLM). A plain `pip install kanbus` installs only the core CLI; add `kanbus[ai]` for the AI summary commands.

Run the CLI:

```bash
kanbus --version
kanbus doctor
```

Note: the `kanbus` console script is available when the virtual environment is active.

### Wiki Markus dependency (`anthus-markus`, not PyPI `markus`)

Wiki HTML rendering uses [Markus](https://anthusai.github.io/Markus) (Anthus-Flavored Markdown). The Python CLI pulls in **`anthus-markus`** from PyPI (`markusmd.convert`). This is declared in `python/pyproject.toml` and installs with `pip install -e python`.

**Do not `pip install markus`.** The [PyPI package `markus`](https://pypi.org/project/markus/) is an unrelated metrics library. It will not render wiki `:::directives`.

The Rust `kbs` binary embeds Markus conversion (`wiki_markus`) and does not require a separate Markus install.

Smoke-test wiki rendering after install:

```bash
kbs wiki render project/wiki/index.md --html | grep markus-document
```

See [the wiki guide](../WIKI_GUIDE.md) for the full wiki and Markus pipeline.

## Rust (developer install)

```bash
cd rust
cargo build
```

Linux build dependencies (for OpenSSL/reqwest):

```bash
# Amazon Linux / RHEL / CentOS
sudo yum install -y gcc make perl-core openssl-devel pkgconfig

# Ubuntu / Debian
sudo apt-get update
sudo apt-get install -y build-essential perl pkg-config libssl-dev
```

Run the CLI:

```bash
./target/debug/kbs --version
./target/debug/kbs doctor
```

## Verify

```bash
make check-python
make check-rust
```

## Beads interoperability suite

This is a full integration check that uses the real Beads CLI and the real Beads repository data.

Prerequisites:
- Beads CLI (`bd`) installed and on PATH
- Go toolchain (for CI builds of Beads, not required if you use an existing `bd` binary)

Run locally:

```bash
python tools/build_rust_release.py
python tools/run_beads_interop_suite.py --bd-binary "$(command -v bd)" --rust-binary rust/target/release/kbs
```

CI runs this suite in the `beads-interop` job after the standard quality gates.

## CI publish (semantic-release + crates.io)

Semantic-release runs in `python/` and creates the release commit. That commit
updates the Python package version, `rust/Cargo.toml`, and `rust/Cargo.lock`
before creating the `kanbus-py-*` tag. The semantic-release workflow then adds a
companion `kanbus-rust-*` tag at the same commit, and `release.yml` publishes
from that tagged source tree.

Rust publish guardrails:
- The crate version in `rust/Cargo.toml` must match the `kanbus-rust-*` tag.
- Steps: `cargo fmt --check`, `cargo clippy --locked -- -D warnings`, `cargo test --locked`, `cargo package --locked`, `cargo publish --locked`.
- Publishes through crates.io Trusted Publishing: the job exchanges its GitHub OIDC identity for a short-lived token, so no long-lived registry secret exists. The trusted publisher on crates.io must name `release.yml` in this repository.

## Prebuilt Binaries

Release artifacts include:
- `kbs`: CLI for issue management (create, list, update, close, comment, etc.)
- `kbsc`: Web UI server for realtime kanban board visualization

The console server provides a React-based UI with Server-Sent Events for live updates. Run it locally with:

```bash
CONSOLE_DATA_ROOT=/path/to/project kbsc
```

Then open http://127.0.0.1:5174 in your browser to view your kanban board.

`kbsc` listens on all interfaces (`0.0.0.0`) by default, so the board is also reachable from other devices on your network; reads are unauthenticated there and writes are accepted from localhost only. Set `CONSOLE_HOST=127.0.0.1` to restrict it to this machine.

**macOS (Apple Silicon):** If `kbsc` is immediately killed (`zsh: killed kbsc`), macOS is likely killing a *copy* of the ad-hoc signed binary. Use a symlink instead of a copy so the same binary that was built is executed: `ln -sf $(pwd)/rust/target/release/kbsc ~/.cargo/bin/kbsc`. Or run the binary by path: `./rust/target/release/kbsc`.

For multi-tenant deployments, set `CONSOLE_TENANT_MODE=multi` and access via `/:account/:project/` URLs.

## Dependency security

- **npm (infra/amplify):** `infra/amplify/package.json` uses `overrides` to pin patched versions of `minimatch`, `@smithy/config-resolver`, `fast-xml-parser`, and `lodash`. `aws-cdk-lib` is kept at latest 2.x. Remaining vulnerabilities are in transitive dependencies of `@aws-amplify/backend`; they require upstream releases. Run `npm audit` from `infra/amplify`.
- **Dependabot:** `.github/dependabot.yml` enables weekly version and security updates for npm (infra/amplify, apps/console, apps/kanb.us, packages/ui), pip (python/), and cargo (rust/). Review and merge PRs to stay current.
- **Rust:** `cargo audit` may report one allowed advisory (rustls-pemfile unmaintained, via rumqttc). Track rumqtt/rumqttc for updates.
- **Python:** Project dependencies are in `python/pyproject.toml`. Run `pip-audit` inside a venv that has only `pip install -e python` to audit Kanbus deps; system or conda envs may include unrelated packages.

## Platform status

| Platform | Python install | Rust release build | Notes |
|----------|----------------|--------------------|-------|
| macOS (local) | Verified | Verified | `kanbus --version` and `kanbus doctor` run in temp repo |
| Linux | Pending | Pending | Needs validation |
| Windows | Pending | Pending | Needs validation |
