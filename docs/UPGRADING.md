# Upgrading

Kanbus ships as a Rust crate and a Python package at the same version. See [python/CHANGELOG.md](https://github.com/AnthusAI/Kanbus/blob/main/python/CHANGELOG.md) for what changed in each release.

## Upgrade the tools

```bash
cargo install kanbus --locked --force   # Rust: kbs and kbsc
pip install --upgrade kanbus            # Python: kanbus
```

Prebuilt binaries come from [GitHub Releases](https://github.com/AnthusAI/Kanbus/releases).

## Require a minimum version in a repository

A repository can pin the oldest CLI it supports with a one-line `kanbus-version` file at its root. Commands refuse to run on an older CLI and print an upgrade message. See [Project CLI version requirement](CLI_REFERENCE.md#project-cli-version-requirement).

## Add a `project_id` for realtime updates (0.40.0)

Realtime publishing is off for a project whose `.kanbus.yml` has no `project_id`. Run `kbs migrate project-id` once per repository on its integration branch and commit `.kanbus.yml`. Every machine using the repository needs kbs 0.40.0 or later first. Details are in [Realtime Collaboration](REALTIME.md).

## Hooks need approval (releases after 0.41.0)

Lifecycle hooks no longer run until you approve them for each clone with `kbs hooks trust`. Set `KANBUS_TRUST_HOOKS=1` in CI jobs that run repositories you control. See [Lifecycle Hooks](LIFECYCLE_HOOKS.md#trust-and-executed-code).
