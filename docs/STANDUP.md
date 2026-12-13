# Standup reports

`kbs standup` builds a report from the "right now" summaries of your issues. It needs no meeting notes: the facts come from the board.

```bash
kbs standup                              # board-wide meeting script
kbs standup --profile director-brief     # executive brief
kbs standup kbs-abc kbs-def              # scoped to two issues and their descendants
kbs standup kbs-abc --no-recursive       # only the named issues
kbs standup --json                       # machine-readable output
```

## What it reports

With no issue ids the report covers the congregation: your board plus every [virtual project](VIRTUAL_PROJECTS.md), limited to issues that are `in_progress` or `blocked`, at most 30. With ids it covers those issues and, unless you pass `--no-recursive`, their descendants.

## Profiles

- `meeting-script` is the default: a script of what was completed, what is happening today and what is blocked.
- `director-brief` is the executive version, with a Momentum section that uses the same rollup rules as the Today section.

## Time windows

`--window rolling` looks back a fixed time, set with `--lookback` (for example `24h` or `1d`). `--window calendar` reports by calendar day; `--skip-weekends` folds Friday to Sunday into Monday's completed bucket, and `--no-skip-weekends` turns that off.

## Rollups

`--rollup` chooses how the Today section groups work:

- `flat`: one bullet per leaf issue.
- `project`: one labeled bullet per project, summarized from the right-now facts below it.
- `tree`: nested by hierarchy, with a summary on a parent when its children differ.

When omitted, boards with virtual projects use `project`, a single board uses `flat`, and explicit issue ids use `tree`.

Project labels in the brackets use one name per project: the `display_name` of the virtual project when set, otherwise the primary board's configured name, otherwise the project key.

Right-now summaries are generated when they are displayed, so a first standup after a long gap may take a moment while summaries are refreshed. See [Configuration](CONFIGURATION.md) for the LLM provider they use.
