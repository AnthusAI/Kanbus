# Files in the cloud

**Status: Early.** Sharing a board through git is ordinary pushes and pulls and works today. Live updates over MQTT are optional, and you run the broker yourself.

In this setup the board lives in a hosted git repository. Everyone who works on it, whether a person on a laptop, an agent in a cloud coding sandbox, or a CI job, has a clone and uses the same `kbs` commands as in the [local files](local-files.md) guide. Git carries changes between clones. An optional MQTT broker that announces each change the moment it happens makes it feel live.

```mermaid
flowchart TB
  remote[(Hosted git repository)]
  alice[Alice's clone]
  agent[Agent sandbox clone]
  ci[CI job clone]
  broker{{MQTT broker, optional}}
  alice <-- push / pull --> remote
  agent <-- push / pull --> remote
  ci <-- push / pull --> remote
  alice -. live updates .-> broker
  agent -. live updates .-> broker
  broker -. live updates .-> alice
```

Complete the [local files](local-files.md) guide first, at least through step 4.

## 1. Put the board in the hosted repository

Push the repository that holds `.kanbus.yml` and `project/` to GitHub, GitLab, or any git host:

```bash
git remote add origin git@github.com:acme/website.git
git push -u origin main
```

Before you push, check that `.kanbus.yml` carries a `project_id`, which `kbs init` creates. Live updates are scoped by the `project_id` that `kbs init` writes to `.kanbus.yml`, so two repositories never see each other's changes on a shared broker. A project without a `project_id` has realtime turned off.

## 2. Join from another clone

On another machine, in a cloud sandbox, or in CI:

```bash
git clone git@github.com:acme/website.git
cd website
kbs setup env KANBUS_USER --value bob@example.com
kbs list
```

The clone needs only a Kanbus CLI. Agents in sandboxes should set `KANBUS_USER` (or pass `--agent-name` and the other agent flags) so their changes are attributed.

## 3. Sync with the team

Each issue is its own file, so new issues created in different clones never conflict. The loop is:

```bash
kbs sync                    # commit your board changes, merge everyone else's, push
kbs update acme-aeec87 --status in_progress
kbs sync
```

`kbs sync` commits `project/issues` and `project/events`, fetches the branch's upstream, merges it, and pushes. Run it before you start a change and after you finish. If the branch only accepts pull requests, sync merges locally and tells you to open one. `kbs sync --dry-run` shows what would merge without changing anything. Sync stops if tracked files outside the board have uncommitted changes.

### When two people change the same issue

Sync merges the two versions of an issue field by field. A comment added in one clone and a status change in another both survive. If both clones changed the same field, the later edit by event time wins and sync tells you which fields it decided. The exact rules are in [Git sync](../GIT_SYNC.md).

If a plain `git pull` leaves a conflict in an issue file, do not edit the JSON by hand. Run:

```bash
kbs resolve                 # merge every conflicted issue file and stage it
git commit --no-edit
```

To have plain `git pull` resolve issue conflicts by itself, run `kbs resolve --configure-driver` once in each clone. Nothing is committed and sync works without it.

For work that several agents might pick up at once, use the coordination commands (`kbs coordination --help`) so only one claims an issue. See [Configuration](../CONFIGURATION.md) for the `coordination` settings.

## 4. Optional: live updates over MQTT

Git moves changes when someone pushes. With a shared MQTT broker, every `kbs` change is also announced immediately, and other clones show it before they pull. Your files stay the source of truth; the broker only carries notifications.

Point every clone at the same broker. In `.kanbus.yml`, so it is committed for everyone:

```yaml
realtime:
  transport: mqtt
  broker: mqtt://broker.example.com:1883
  autostart: false
```

Or per machine, without changing the repository:

```bash
export KANBUS_REALTIME_TRANSPORT=mqtt
export KANBUS_REALTIME_BROKER=mqtt://broker.example.com:1883
```

Any MQTT 3.1.1 broker works, such as Mosquitto on a small server. With the default `broker: auto` the CLI does no broker discovery, autostart or publishing, so set an explicit `mqtt://` broker as above. Only the console (`kbsc`) discovers or starts a local broker on `auto`.

Check it: in one clone run

```bash
kbs gossip watch --print
```

and in another run `kbs create "Hello from the other clone"`. The watcher prints an `issue.mutated` event right away, and `kbs list` in the first clone shows the new issue before any `git pull`. That comes from the overlay cache in `project/.overlay/`, which is why it is gitignored. `kbs overlay reconcile --all --prune` clears entries that git has caught up with.

## Next

- Tune live updates and the overlay cache: [Realtime collaboration](../REALTIME.md).
- Put a board in front of people who do not use git, inside an application of your own: [S3 and DynamoDB in the cloud](cloud-database.md).
