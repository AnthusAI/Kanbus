# Security Policy

## Reporting a vulnerability

Please report suspected vulnerabilities privately through GitHub: open the repository's **Security** tab and choose **Report a vulnerability**. Do not file a public issue or pull request for a security problem.

Include the affected version or commit, the steps to reproduce, and the impact you expect. We will acknowledge the report, investigate, and coordinate a fix and disclosure with you.

## Supported versions

Security fixes are made on the latest release of the Python package (`kanbus` on PyPI) and the Rust crate (`kanbus` on crates.io), which are released together.

## Scope

In scope: the `kbs`, `kbsc` and `kanbus` command-line tools, the Kanbus API service, and the shared board UI. Credentials for AI features are stored by `kbs setup ai` in `~/.kanbus.env` with mode `600`; reports about how Kanbus stores or transmits them are welcome.

## Trust and executed code

- **Hooks.** Lifecycle hooks in `.kanbus.yml` run arbitrary commands. They do not run until you approve them for that clone with `kbs hooks trust`; the approval lives in `~/.kanbus/trusted-hooks.json` and is invalidated when the hook configuration changes. See [Lifecycle Hooks](docs/LIFECYCLE_HOOKS.md#trust-and-executed-code).
- **Methodology bundles and tools.** Project bundles can declare tool commands. Treat a bundle like a hook: review it before enabling it in a repository you did not write.
- **Console server.** `kbsc` binds `0.0.0.0` by default, so other machines on the network can read the board; writes are accepted from localhost only. Set `CONSOLE_HOST=127.0.0.1` to keep it local.
- **LLM features.** Right-now summaries are on by default and send issue text to the configured LLM provider. `kbs setup ai` stores the provider key in `~/.kanbus.env`. See [What leaves your machine](docs/DATA_FLOW.md) for every feature that transmits data.
