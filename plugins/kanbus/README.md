# Kanbus plugin for Claude Code

Adds two things to Claude Code:

- A `kanbus` skill, so Claude knows the board commands and when to use them.
- A hook that lists the issues in progress after Claude Code compacts its context. It runs `kbs now --raw`, which reads only the local board and needs no LLM key.

## Requirements

The Kanbus CLI (`kbs` or `kanbus`) on your `PATH`, and a repository initialized with `kbs init`. In a repository without `.kanbus.yml` the hook does nothing. The hook is a bash script.

## Install

In Claude Code:

```text
/plugin marketplace add AnthusAI/Kanbus
/plugin install kanbus@kanbus
```

## Uninstall

```text
/plugin uninstall kanbus@kanbus
```
