# Migration from Beads

`kanbus migrate` converts a Beads (JSONL format) repository to the Kanbus JSON-per-issue format. This guide explains the workflow and the field mapping. The behavior is specified in `features/migration/beads_migration.feature`.

## Summary

- Source: Beads JSONL file (one JSON object per line)
- Destination: `project/issues/<id>.json` files
- Only one direction is stored for dependencies (outbound only)
- Validation is strict; invalid data must be corrected before import

## Workflow

1. Work in a git repository that has a `.beads/` directory containing `issues.jsonl`. Current Beads releases keep the board in a Dolt database and treat this file as an export, so write a fresh one first:

   ```bash
   bd export -o .beads/issues.jsonl
   ```
2. Run the migration:

   ```bash
   kanbus migrate
   ```

   This initializes a Kanbus project and converts every Beads issue. It fails with `no .beads directory`, `no issues.jsonl`, or `not a git repository` when the source is missing, and with `already initialized` when a Kanbus project already exists.
3. To import into a project that already exists, add `--into-existing`. It is safe to re-run: matching issue files are overwritten with the converted content.

   ```bash
   kanbus migrate --into-existing
   ```
4. If the migration reports errors, correct the source data and run it again. Errors name the problem, such as `missing id`, `unknown issue type`, `invalid status`, or `missing dependency`.
5. Validate the result with `kanbus validate`.

Blank lines in `issues.jsonl` are ignored, timestamps with fractional seconds are accepted, and a Beads issue type that maps to a different Kanbus type (for example `feature` to `story`) keeps the original in its metadata.

## Field mapping

The following table describes the mapping between Beads and Kanbus fields.

| Beads field | Kanbus field | Notes |
|-------------|----------------|-------|
| id | id | Preserved when possible; otherwise regenerated with prefix |
| title | title | Required |
| description | description | Markdown preserved |
| issue_type | type | Must exist in Kanbus config |
| status | status | Must be valid for the workflow |
| priority | priority | Converted to numeric priority |
| assignee | assignee | String identifier |
| owner | custom.beads_owner | Kept for reference |
| created_by | creator | String identifier |
| parent-child dependency | parent | Validated against hierarchy |
| labels | labels | Free-form labels |
| dependencies | dependencies | Converted to outbound links |
| comments | comments | Converted to Kanbus comment list |
| created_at | created_at | RFC3339 UTC |
| updated_at | updated_at | RFC3339 UTC |
| closed_at | closed_at | RFC3339 UTC or null |
| notes, acceptance_criteria, close_reason | custom | Kept under `beads_` keys |

## Validation and corrections

- Issues referencing missing parents or dependencies are rejected.
- Status values must exist in the configured workflow.
- Hierarchy violations must be corrected before import.
- If a Beads issue type does not exist in the Kanbus config, update the config first.

## After migration

- Run `kanbus validate` to check integrity.
- Review a sample of migrated issues in `project/issues/`.
- Commit the migrated files to git.
