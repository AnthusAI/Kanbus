# Kanbus (Rust crate)

Kanbus tracks issues as ordinary files next to your code, so people and coding agents share one board that travels with the repository. This crate is the Rust implementation of the command line and the board console.

## Install

```bash
cargo install kanbus
```

This installs three binaries:
- `kbs` and `kanbus`: the command line for creating, listing, and managing issues
- `kbsc`: the console server, a web board with embedded frontend assets

Prebuilt `kbs` archives for macOS, Linux and Windows are on [GitHub Releases](https://github.com/AnthusAI/Kanbus/releases).

## Quick start

```bash
kbs init
kbs create "Fix the login flow"
kbs list --status open
kbs commit
```

To open the board in a browser:

```bash
kbsc
```

## Learn more

- [Getting Started](https://github.com/AnthusAI/Kanbus/blob/main/docs/GETTING_STARTED.md)
- [CLI reference](https://github.com/AnthusAI/Kanbus/blob/main/docs/CLI_REFERENCE.md)
- [Configuration](https://github.com/AnthusAI/Kanbus/blob/main/docs/CONFIGURATION.md)
- Project site: https://kanb.us

## License

Licensed under the MIT License. See `LICENSE` in this directory.
