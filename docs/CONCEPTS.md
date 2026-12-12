# Concepts and data model

This page defines the terms the rest of the documentation uses, and shows the files Kanbus reads and writes.

## Glossary

| Term | Meaning |
| --- | --- |
| Board | The set of issues in one project directory, as shown by `kbs list` or the console. This is the everyday word. |
| Project | The configured identity of a board: `project_key` and `project_directory` in `.kanbus.yml`. "Project" and "board" name the same thing from the configuration side and the user side. |
| Virtual project | Another project directory (for example a sibling repository) that is configured under `virtual_projects` and read alongside the primary board. Its issues carry a `project_label`. |
| Congregation | The set of boards that one command reports on together: the primary board plus its virtual projects. It appears in the standup and reporting commands. |
| Partition | One member of a congregation, identified by its key. Report prefixes use that partition's display name. |
| Tenant | The hosted API's word for a project. Local use never needs it. |
| Issue | One JSON file under `project/issues/`. |
| Event | One immutable JSON record of a change to an issue, under `project/events/`. |

The commands `kbs` and `kanbus` are the same program. The guides use `kbs` because it is shorter; the CLI reference and the specifications use `kanbus`.

## Where files live

```
.kanbus.yml            configuration
kanbus-version         the Kanbus release that last wrote this project
project/issues/        one JSON file per issue
project/events/        one JSON file per change, committed together with the issues
project-local/         the same layout for issues that are never shared
```

`kbs commit` stages `project/issues/` and `project/events/` together. Setting `events: false` in `.kanbus.yml` stops event files being written.

## Issue ids

The file name is the full id, for example `kbs-01183008-de5d-4e17-a4c3-81ccd85dd088.json`: the project key in lower case, a dash, and a UUID. Commands show and accept a shortened form, the key plus the first six characters of the UUID (`kbs-011830`). When two listed issues would share a short form, `kbs list` lengthens both until they differ, and any unambiguous prefix is accepted wherever an id is.

## An issue file

```json
{
  "id": "kbs-01183008-de5d-4e17-a4c3-81ccd85dd088",
  "title": "Fix legacy tskl records that fail kbs validate",
  "description": "",
  "type": "task",
  "status": "closed",
  "priority": 2,
  "assignee": null,
  "creator": null,
  "parent": "kbs-e4ce1f0b-9fac-41d2-964e-43d0bc07e6f1",
  "labels": ["overall-review"],
  "dependencies": [],
  "comments": [
    {
      "id": "f24d7823-cb31-46cf-96aa-13caaa2eb13d",
      "author": "unknown",
      "text": "Fixed.",
      "created_at": "2026-12-11T05:14:28.894277568Z",
      "comment_type": "default"
    }
  ],
  "created_at": "2026-12-10T23:06:41.746670186Z",
  "updated_at": "2026-12-11T05:14:29.017942876Z",
  "closed_at": "2026-12-11T05:14:28.953943693Z",
  "right_now_summary": null,
  "right_now_updated_at": null,
  "custom": {}
}
```

`closed_at` is required exactly when the status is `closed`. Dependencies are objects with a `target` id and a `type` from `blocked-by` and `relates-to`. A file written by a newer Kanbus may carry fields this release does not know; see [Upgrading](UPGRADING.md) for the compatibility policy.

## Hierarchy

`hierarchy` in `.kanbus.yml` lists the parent-child levels from the top, by default `initiative`, `epic`, `task`, `sub-task`. A parent must be an issue of a level above its child in this list; `kbs validate` reports violations (for example, a task cannot have a task as its child, so use a sub-task). The other configured `types` (`bug`, `story`, `chore`) may sit under any level.

## Statuses and workflows

A workflow maps each status to the statuses it may move to. `kbs update --status` and `kbs close` refuse a transition the workflow does not list. The default workflow has four statuses: `backlog`, `open`, `in_progress` and `closed`. Statuses belong to categories (To do, In progress, Done) that boards use for columns and for the work-in-progress count. The full schema is in [Configuration](CONFIGURATION.md).

## Events

Every create, update, comment, dependency change and delete writes an event file named `<UTC timestamp>__<event id>.json`. An event records `schema_version`, `event_id`, `issue_id`, `event_type`, `occurred_at`, `actor_id` and an action-specific `payload`. Events are the audit trail and the input to coordination and the console's history; issue files remain the source of truth for current state.
