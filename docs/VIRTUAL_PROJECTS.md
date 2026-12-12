# Virtual projects

A virtual project lets one board read the issues of other Kanbus projects, for example sibling repositories, so `kbs list` and `kbs standup` show work across all of them. Nothing is copied: the other project's files stay where they are.

## Configure

In `.kanbus.yml`, map a label to a path:

```yaml
virtual_projects:
  api:
    path: ../api
    display_name: API
  web:
    path: ../web
ignore_paths: [node_modules, vendor]
```

- `path` is the other project's directory (the one containing its `project/issues`). A missing path fails at load time with `virtual project path not found`, and a directory without an issues folder fails with `issues directory not found`.
- `display_name` is the label shown in reports; without it the key is used.
- A label must be unique, and it cannot equal this project's own `project_key`.
- `ignore_paths` lists paths to leave out when Kanbus discovers projects.
- A project-local override file merges `virtual_projects` additively, so a person can add private mappings without editing the shared file.

The older `external_projects` key is gone and is rejected in favor of `virtual_projects`.

## What you see

`kbs list` includes issues from every virtual project, including their project-local issues, and shows each issue's source project label. `kbs standup` treats the board plus its virtual projects as one congregation.

## Terms

- **Congregation**: the boards a report covers together, the primary board plus its virtual projects.
- **Partition**: one member of a congregation, identified by its key.

## Creating issues

`kbs create` writes to the current project by default. `kbs create --project <label>` writes to the named project instead (the current project key or a virtual project label), and an unknown label fails with `unknown project: <label>`. `--local` puts the issue in the target project's `project-local/` directory.

`new_issue_project` in `.kanbus.yml` sets the default target for `create`:

- A label (the current project key or a virtual project label) routes every new issue there.
- `ask` prompts for a project: the labels are listed on stderr and one is read from stdin. When the session is not interactive (`KANBUS_NON_INTERACTIVE=1`, or stdin or stdout is not a terminal without `KANBUS_FORCE_INTERACTIVE=1`) or stdin ends without an answer, `create` fails with exit code 1 and lists the labels to pass to `--project`.
- `--project` overrides it. `--local` without `--project` ignores it and uses the current project's local directory, so no prompt appears.
