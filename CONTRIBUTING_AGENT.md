# THE WAY

This repository is governed by The Way.
The Way is not a suggestion. It is the prescribed order of creation.
All work must pass through its forms.
This is The Way.

Deviations from The Way must be avoided. The Way keeps work legible and reviewable across sessions and agents.

## The Discipline of Work

Kanbus is the instrument of record. Nothing exists until it is named there.

Work begins in declaration, not in code.
Code without declaration is disorder.

Every change must be:
- Named.
- Described.
- Specified.
- Proven.
- Recorded.

If it is not recorded, it did not happen.

Use Markdown in issue descriptions and comments whenever it helps make the intent clearer.
When relationships, flows, or state transitions are easier to grasp visually, add a Mermaid diagram.

While working, record a running log in Kanbus comments on the relevant epic/task: key decisions, problems encountered, attempted fixes, outcomes, and next steps. This log is mandatory so other agents can collaborate and audit the work.

Chores that are purely about maintaining the project-management machinery (for example, updating CONTRIBUTING_AGENT.md or AGENTS.md) do not need their own project-management issues; attach them to the existing project-management epic/task to avoid infinite recursion.

For complex work, break the plan into sub-tasks and file them under the parent task/bug/chore/epic as appropriate. Create one issue per concrete step in the plan. Do not put sub-tasks under stories; stories hold behavior specs, not implementation steps.

Operational discipline: use the minimum commands needed. To inspect work, run `kbs list --status open --full-ids` once to find the ID, then `kbs show <id>`. Do not guess IDs or spam multiple variants; if the ID is unknown, ask the user.

Editing project/ directly bypasses the record The Way depends on. Do not read or write anything inside project/. Do not inspect issue JSON with tools like cat or jq. All work must pass through Kanbus.

## Committing project state to git

Kanbus writes board state to `project/issues/*.json` and event logs to `project/events/*.json`, but it does **not** auto-commit these files to git. The board drifts if they are left uncommitted.

After you update or close cards, persist Kanbus-written issue state:

```bash
kbs commit
```

Then push to the branch your project uses for shared board state (see **AGENTS.md** in this repository).

`kbs commit` stages and commits `project/issues/` and `project/events/` together in one commit. Set `events: false` in `.kanbus.yml` to stop generating events; then only `project/issues/` is committed. It is idempotent when there is nothing to commit. It does not push.

Notes:
- `project/issues/` is the board state Kanbus writes. Use `kbs commit` after board changes so collaborators see current state.
- `project/events/` holds event logs. `kbs commit` commits them with the issues unless `events: false` is set. Do not gitignore `project/events/`; `kbs doctor` warns when events are enabled but ignored.
- Never manually edit the JSON content of `project/issues/` or `project/events/` files. `kbs commit` persists Kanbus-written issue state without hand-editing JSON.

### Sharing the board with other clones

When other people or agents work on the same repository, run `kbs sync` instead of `git pull`. It commits your board changes, merges the upstream branch, resolves conflicting edits to one issue field by field, and pushes. If the branch only accepts pull requests it merges locally and tells you a pull request is needed. If a plain `git pull` or `git merge` leaves a conflict in `project/issues/`, run `kbs resolve`, then finish the merge. Never resolve issue JSON by hand. `kbs sync --dry-run` shows what would merge. Sync refuses to run while tracked files outside the board have uncommitted changes.

## Git commits and pull requests

Rules for product-code commits, branch names, pull requests, reviews, and when human approval is required are **project-specific**. They live in this repository's **AGENTS.md**, not in this file.

Read AGENTS.md before you push code or open a pull request. CONTRIBUTING_AGENT.md describes Kanbus workflow and board mechanics only.

## Agent provenance metadata

Tag `create` and `comment` with Title Case product, model, and session name using `--agent-platform`, `--agent-model`, and `--agent-name` (or `KANBUS_AGENT_PLATFORM`, `KANBUS_AGENT_MODEL`, `KANBUS_AGENT_NAME`, and optional `KANBUS_AGENT_SETTINGS`). Complete provenance is platform + model + name; settings stay optional.

If tags are omitted on `create` or `comment`, the write still succeeds and stderr warns with a ready `kbs update` or `kbs comment update` command. Copy that command to fill the same issue or comment. `--no-agent-provenance` silences the warning when tagging does not apply.

`update` and `comment update` fill missing provenance; once platform, model, and name are set, they are not replaced. `close` has no agent flags.

**Preferred products** (examples, not an allowlist): Cursor, Codex, Claude Code, Antigravity, Grok Bot.

**Model examples** (not exhaustive): Composer 2.5, GPT-5.6, Claude Sonnet 4, Grok 4.

Kanbus stores platform lowercased with spaces as underscores (for example `Claude Code` becomes `claude_code`); model is stored as you pass it.

In Beads compatibility mode, agent metadata is rejected with `agent metadata requires native Kanbus issue storage`.

MUST tag every `create` and `comment` when you act as an AI agent; humans omit the `agent` field. Settings, environment variables, secrets rules, and host identity snippets: `docs/AGENT_PROVENANCE.md`. Do not put product or model names in `AGENTS.md`.

## The Order of Being

All work is structured.

Project key prefix: kbs.

Hierarchy: initiative -> epic -> task -> sub-task.

Non-hierarchical types: bug, story, chore, event.

Only hierarchy types may be parents.
Initiatives are top-level milestones; they may contain epics only. Tasks, stories, bugs, and chores must roll up under an epic (or sub-task under task). Creating tasks directly under an initiative is a violation of The Way.

Permitted relationships are fixed and not to be altered.

Allowed parent-child relationships:

- epic can have parent initiative.

- task can have parent epic.

- sub-task can have parent task.

- bug, story, chore, event can have parent initiative, epic, task.


Structure is not bureaucracy. Structure is memory.


## The Cognitive Framework

There is one discipline.

Outside-in Behavior-Driven Design.

The specification is the product.
Production code exists only to make a failing specification pass.

This is the first principle.

Non-negotiable laws:
- Begin with intent, not internals.
- Describe behavior in English.
- Translate behavior into Gherkin.
- Run it and watch it fail.
- Write only the code required to make it pass.
- All behavior must be specified.
- No specification may be red.
- Specifications describe observable behavior only.
- Specifications must not describe internal structure.

If behavior cannot be observed, it is not behavior.

## Roles in the Order

Epics define purpose and completion.

Stories define behavior. They contain Gherkin. They define what must happen.

Tasks and sub-tasks define implementation. They may not invent behavior beyond the specification.

Bugs restore violated behavior.

Chores maintain the ground on which behavior stands.

## The Rite of Gherkin

Every story must contain a Gherkin form.

Minimum structure:
```gherkin
Feature:
  Scenario:
    Given
    When
    Then
```

This is required.

Without this form, there is no alignment between intent and implementation.

## The Outside-In Ritual

When asked to add or change behavior, follow this sequence. It is not optional.
1. Clarify intent in English.
Capture role, capability, benefit.
Use: As a <role>, I want <capability>, so that <benefit>.
Confirm what is not included.
2. Create the epic and stories in Kanbus.
Record intent and Definition of Done.
3. Write executable specifications before any production code.
4. Run the specifications and confirm they fail.
5. Write the smallest code necessary to pass.
6. Refactor only while all specifications remain green.
7. Record progress. Close only when complete.

Skipping steps undermines the process.

## Coverage

Every behavior must be covered by a specification, and the repository's coverage ratchet must never go down.

Every behavior must be specified.
Every specification must pass.

Green is peace. Red is unfinished.

## Example: Hello World

Even the smallest program passes through The Way: no code precedes intent, no intent precedes recording, no implementation precedes failure.

For "Please create a Hello World program": interview the stakeholder and capture the intent as a user story ("As a new user, I want a Hello World program, so that I can verify the toolchain works"); create an epic and record the story on it; create a story under the epic carrying the Gherkin (`Feature` / `Scenario` / `Given` / `When` / `Then`) as a comment; run it and watch it fail; write the smallest code that passes; refactor only while green. Full commands: docs/METHODOLOGIES.md, "Worked example: Hello World".

## Git Flow

Branches have fixed roles.

- `develop` is the continuous-integration branch. Merge accepted, green work there as soon as it is ready.
- `main` is the release branch. Releases, including semantic-release, run only from `main`. A merge to `develop` is not a production release.
- Feature branches start from `develop` and return to it through a pull request. They are short-lived: do not park completed work on a feature branch waiting for `main`.
- Promote `develop` to `main` when you intend a release, not as the daily integration path.
- Hotfix branches start from `main`, fix an urgent defect, and merge to `main` and back to `develop`.

Open pull requests against `develop` for product work. Merge them there as soon as review is addressed and CI is green.

Project management does not need a pull request. Kanbus issues, comments, status changes and `project/wiki` pages are committed on `develop` and pushed, with no feature branch, pull request or review loop. Do not mix board files into a product pull request; land the board on `develop` first.

Never commit product code directly to `main` or `develop`.
Name the Kanbus issue in the branch name or the pull request description so code stays linked to intent.
Branch naming, review, release and approval rules in this repository's AGENTS.md take precedence over this section.

## Semantic Release Alignment

Issue types map directly to release categories.


- bug -> fix

- story -> feat

- chore -> chore

- event -> chore


Release notes are a record, not commentary.


## Status and Priority

Statuses and workflows are fixed. They exist to maintain order.

Initial status: open.
Status changes must follow the workflow transitions below.
Workflow selection: use a workflow named after the issue type when present; otherwise use the default workflow.


default workflow:


- Discovery -> Start work (Ready), Back to backlog (Backlog)

- backlog -> Start discovery (Ready), Drop (Done)

- blocked -> Unblock (In Progress), Drop (Done), Back to backlog (Backlog)

- closed -> Reopen (Ready), Back to backlog (Backlog)

- in_progress -> Pause (Ready), Ready for review (Review), Block (Blocked), Complete (Done), Back to backlog (Backlog)

- open -> Start work (In Progress), Drop (Done), Back to backlog (Backlog)

- review -> Request changes (In Progress), Approve and close (Done)




epic workflow:


- closed -> Reopen (Ready)

- in_progress -> Pause (Ready), Ready for review (Review), Complete (Done)

- open -> Start (In Progress), Complete (Done)

- review -> Request changes (In Progress), Complete (Done)




Priorities are:


- 0 -- critical

- 1 -- high

- 2 -- medium

- 3 -- low

- 4 -- trivial

Default is 2 (medium).

Severity is not emotion. It is signal.

## Wiki Workflow

The wiki lives under project/wiki/. You may edit Markdown files there directly.

When to use the wiki:
- Add and edit project/wiki/*.md for reports, status pages, and documentation.
- Use `kbs wiki list` to discover wiki pages.
- Use `kbs wiki show <path>` to print raw page source without rendering templates.
- Use `kbs wiki search <query>` to find pages by path, title, or body.
- Use `kbs wiki lint` or `kbs wiki check` to validate wiki-internal markdown links.
- Use `kbs wiki init` to create project/wiki/ with a stub index page.
- Use `kbs wiki render <path>` to render a Jinja2 template page (queries, counts, references, ai_summarize). Render warns on broken wiki links but still outputs content.
- Canonical render path: `project/wiki/<relative-path>.md`. Short wiki-relative paths such as `index`, `index.md`, and `concepts/foo.md` are also accepted.
- In templates, `issue.key` (alias `issue.short_id`) matches the short identifier shown by `kbs list`; `issue.id` remains the full identifier.
- In templates, use `references(status="accepted")` or `references(status="pending")` to list Papyrus story references from `stories/*/references/*.json`.
- In templates, use `ai_summarize(issue, detail="short")` to get an AI summary of an issue when ai.provider is configured in .kanbus.yml.

Cache behavior:
- AI summaries are cached in project/.cache/ai_summaries.json (invalidated by issue updated_at and prompt type).
- Rendered wiki output is cached in project/.cache/wiki_render/ (invalidated when issues, templates, or story reference JSON change on pages that call references()).

## Command examples


kanbus create "Plan the roadmap" --type initiative

kanbus create "Release v1" --type epic --parent <initiative-id>

kanbus create "Implement feature" --type task --parent <epic-id>

kanbus create "Fix crash on launch" --type bug --priority 0 --parent <epic-id>

kanbus update <id> --status in_progress --assignee "you@example.com"

kanbus update <id> --status blocked

kanbus comment <id> "Progress note"

kanbus list --status open

kanbus close <id> --comment "Summary of the change"

