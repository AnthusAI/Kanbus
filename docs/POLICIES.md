# Policies

A policy is a rule about how issues may change, written in a small Gherkin-style language. Kanbus checks policies when you create, update, close, delete or view an issue. A failing rule either rejects the command or, for guidance, prints advice and lets it continue.

## Where policy files live

Policy files end in `.policy` and sit in `project/policies/`. Kanbus loads every file in that directory. `kbs policy list` shows what was loaded, and `kbs policy validate` reports syntax errors in any of them.

## The language

A policy file has a `Feature`, optional `Rule` groups, and `Scenario` blocks. Each scenario says when it applies (`Given` and `When` steps) and what must then be true (`Then` steps).

```gherkin
Feature: Task assignment

  Scenario: A task needs an assignee before work starts
    Given the issue type is "task"
    When transitioning to "in_progress"
    Then the issue must have field "assignee"
```

- Every `Given` and `When` step has to match for the scenario to apply; otherwise it is skipped for that command.
- Every `Then` step in an applicable scenario has to hold. The first failing scenario stops evaluation and the command fails with exit status 1.
- The error names the policy file, the scenario and the failed step, so the person or agent seeing it knows which rule to read.

## The step library

`kbs policy steps` prints the whole library, and `--category given|when|then` or `--search <text>` narrows it. The steps are:

| Kind | Step |
| --- | --- |
| Given | `the issue type is "TYPE"`, `the issue has label "LABEL"`, `the issue has a parent`, `the issue priority is N`, `the issue status is "STATUS"`, `the custom field "FIELD" is set` |
| When | `transitioning to "STATUS"`, `transitioning from "STATUS"`, `transitioning from "A" to "B"`, `creating an issue`, `closing an issue`, `updating an issue`, `deleting an issue`, `viewing an issue`, `listing issues`, `listing ready issues` |
| Then | `the issue must have field "FIELD"`, `the issue must not have field "FIELD"`, `the field "FIELD" must be "VALUE"`, `all child issues must have status "STATUS"`, `no child issues may have status "STATUS"`, `the issue must have at least N child issues`, `the parent issue must have status "STATUS"`, `the issue must have at least N labels`, `the issue must have label "LABEL"`, `the description must not be empty`, `the title must match pattern "REGEX"`, `the custom field "FIELD" must be set`, `the custom field "FIELD" must be "VALUE"` |
| Then (guidance) | `warn "TEXT"` |

## Rejection and guidance

A `Then` assertion that fails rejects the command. `warn "TEXT"` never rejects: it prints the text so a person or an agent gets a prompt at the moment it matters.

```gherkin
Feature: Epic coaching

  Scenario: Remind people to decompose an epic
    Given the issue type is "epic"
    When creating an issue
    Then warn "Create at least one child story or task before moving this epic to ready."
```

`kbs policy check <id>` runs the rejecting rules against an issue without changing it. `kbs policy guide <id>` runs only the guidance. Pass `--no-guidance` to any command, or set `KANBUS_NO_GUIDANCE`, to silence guidance for one run; rejection is unaffected. Policy guidance is also what [lifecycle hooks](LIFECYCLE_HOOKS.md) call after a command finishes.

## A worked example

Require a description on high-priority tasks, and an assignee for any task that starts:

```gherkin
Feature: Working agreements

  Rule: Urgent work is explained
    Scenario: High-priority tasks need a description
      Given the issue type is "task"
      Given the issue priority is 1
      When updating an issue
      Then the description must not be empty

  Rule: Work has an owner
    Scenario: A task needs an assignee when it starts
      Given the issue type is "task"
      When transitioning to "in_progress"
      Then the issue must have field "assignee"
```

Save it as `project/policies/working-agreements.policy`, then run `kbs policy validate`. Trying `kbs update <task> --status in_progress` on an unassigned task now fails with the file name, the scenario name and the step that did not hold.
