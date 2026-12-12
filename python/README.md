# Kanbus

**Track issues in your repository where your agents can participate.**

Kanbus keeps issues, events, and wiki pages as ordinary files next to your code, so people and coding agents share one board that travels with the repository. There is no database to run and no service to sign up for.

## Install

```bash
pip install kanbus
```

This installs the `kanbus` command. The Rust implementation of the same command line is available as `kbs` through `cargo install kanbus` or the prebuilt binaries on [GitHub Releases](https://github.com/AnthusAI/Kanbus/releases). Both are tested against the same behavior specifications.

## Quick start

```bash
kanbus init
kanbus create "Implement the login flow"
kanbus list --status open
kanbus show <id>
kanbus commit
```

`kanbus commit` stages and commits the board changes in `project/` to git.

## Learn more

- [Getting Started](https://github.com/AnthusAI/Kanbus/blob/main/docs/GETTING_STARTED.md): your first board, and the three ways to run Kanbus
- [CLI reference](https://github.com/AnthusAI/Kanbus/blob/main/docs/CLI_REFERENCE.md)
- [Configuration](https://github.com/AnthusAI/Kanbus/blob/main/docs/CONFIGURATION.md)
- [Kanbus compared with Beads](https://github.com/AnthusAI/Kanbus/blob/main/docs/VS_BEADS.md)
- Project site: https://kanb.us

## Contributing

See [CONTRIBUTING.md](https://github.com/AnthusAI/Kanbus/blob/main/CONTRIBUTING.md) and the [building from source guide](https://github.com/AnthusAI/Kanbus/blob/main/docs/dev/building-from-source.md).

## License

MIT
