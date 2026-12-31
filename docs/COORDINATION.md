# Coordination

> **Experimental.** Coordination and mutual exclusion may still change. It gets fixes only until the 2027-02-14 checkpoint; see the [roadmap](../ROADMAP.md#core-and-experimental).

When several workers, such as agents on different machines, may pick up the same work, coordination lets exactly one of them hold it. A claim is a soft lease recorded in Git, so it works with no central server.

```bash
kbs coordination claim   --resource kbs-abc --owner agent-1 --claim-id run-42
kbs coordination renew   --resource kbs-abc --owner agent-1 --claim-id run-42 --extend 30m
kbs coordination inspect --resource kbs-abc
kbs coordination release --resource kbs-abc --owner agent-1 --claim-id run-42
```

- **resource** is any key you choose to lock on, usually an issue id.
- **owner** identifies the worker, and **claim-id** is a stable identifier for this attempt. Renew and release only act for the owner and claim id that made the claim.
- **extend** replaces the lease length with a positive integer followed by `s`, `m` or `h`.
- **revision** (on `claim`, default 1) is a logical revision number supplied by the router.

A claim that is not renewed expires, so a crashed worker does not hold work forever. Claims, renewals and releases are immutable event records under `project/events/`, which is how other clones see them once they are pushed.

`kbs coordination publish-result` records an artifact reference for a logical task revision, so a worker can announce what it produced.

See the `coordination` settings in [Configuration](CONFIGURATION.md) and [Realtime](REALTIME.md) for the messaging side. The [issue router](ISSUE_ROUTER_OPERATOR_GUIDE.md) uses these claims to keep two agents off one issue.
