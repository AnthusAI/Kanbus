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

## Compatibility policy

- A minor release may add new optional fields to `.kanbus.yml` and to issue files. Issue fields an older CLI does not know are kept when it rewrites the file.
- An older CLI rejects `.kanbus.yml` keys it does not recognize and names the first one in the error, for example `unknown configuration fields: some_key`. Upgrade Kanbus to fix it.
- `kbs init` writes a `kanbus-version` file with the version that created the project, so older CLIs stop with an upgrade message instead of misreading the board. Raise it when you start relying on newer features.

## Add a `project_id` for realtime updates (0.40.0)

Realtime publishing is off for a project whose `.kanbus.yml` has no `project_id`. Run `kbs migrate project-id` once per repository on its integration branch and commit `.kanbus.yml`. Every machine using the repository needs kbs 0.40.0 or later first. Details are in [Realtime Collaboration](REALTIME.md).

## Hooks need approval (releases after 0.41.0)

Lifecycle hooks no longer run until you approve them for each clone with `kbs hooks trust`. Set `KANBUS_TRUST_HOOKS=1` in CI jobs that run repositories you control. See [Lifecycle Hooks](LIFECYCLE_HOOKS.md#trust-and-executed-code).

## kanbus-api changes for boards stored in S3 (releases after 0.42.0)

This applies to applications that run `kanbus-api`, not to boards kept in a repository. The cloud API is in Preview.

### What changed

- `GET /{tenant}/{project}/api/issues/{id}/events` returns events newest first, at most 100 per request. It takes `limit` (1 to 100, default 100) and `before`, and answers `{issue_id, events, next_before}`. To read a whole history, pass `next_before` back as `before` until it is null. A client that expects every event in one response, or oldest first, must change.
- A board created before this release has no history index, so that route answers `409 history_index_not_built` until the index is rebuilt.
- Such a board also has no relations index, so writes that depend on parents or dependencies answer `409 relations_index_not_built` until it is rebuilt.
- `sort=id` is new on the issue list route. It pages through a board of any size with `cursor`, and works on one board at a time.

### Upgrade steps

1. Update every client that reads issue events to follow `next_before`.
2. Deploy the new service.
3. For each existing board, as a principal with the provisioning capability for it, run both rebuilds. Send `POST /{tenant}/{project}/api/board/history-index/rebuild` and `POST /{tenant}/{project}/api/board/relations/rebuild`, each with an `X-Operation-Id` header containing a new UUID. The first body is `{}`. While the response has `"complete": false`, send `{"cursor": "<next_cursor>"}`.
4. Check that an issue's events and a parent or dependency change both succeed.

Both rebuilds can run while people are writing, and running one again is safe. Boards created after the upgrade need neither. Route details are in the [kanbus-api README](https://github.com/AnthusAI/Kanbus/blob/main/services/kanbus-api/README.md).
