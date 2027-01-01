# Kanbus cloud: deployment shapes, sign-in contract and membership

> **Experimental.** The cloud API is in Preview and may still change. It gets fixes only until the 2027-02-14 checkpoint; see the [roadmap](../ROADMAP.md#core-and-experimental).

Status: design for kbs-cafe00e8 (team boards, step 6). Implemented so far: membership and tenant routes, the discovery document and `KanbusCloud`; not yet: approval pages, CLI commands, live deployment. The implementation order is at the end. The rule that governs every choice: no client, coding agent or CI job ever needs AWS credentials to use a cloud board. Clients speak only to the HTTPS API of one deployment, with a short-lived session obtained by signing in.

## One deployment, three ways to run it

The same artifact serves all three:

1. **Hosted multi-tenant**, operated by Anthus on a domain it owns. Many organizations (tenants) share one deployment; the service enforces isolation from the verified identity.
2. **Self-deployed**, by any team in its own AWS account from the released `@kanbus/cdk` package.
3. **Dedicated**, a self-deployable install that Anthus runs for one customer.

A deployment is described by a handful of parameters, never by code changes: its public domain, its tenant mode, who may create tenants, and which identity provider holds its users. `KanbusCloud` (new construct in `@kanbus/cdk`, wrapping `KanbusApi`) takes them:

| Parameter | Meaning |
| --- | --- |
| `domainName`, `certificate` | The deployment's public name, for example `boards.example.com`. Every URL below is on it. |
| `tenantMode` | `multi` (tenants are organizations, created by an operator) or `single` (one fixed tenant name, created at deploy time). Self-deployed and dedicated installs normally use `single`. |
| `identity` | `{ create: true }` builds a Cognito user pool and CLI app client; `{ issuer, audiences, ... }` reuses an existing provider (Chatticus and Prospectus keep theirs). |
| `operators` | Identities allowed to create tenants and to act across tenants, for support. Empty in `single` mode. |

The existing `KanbusApi` construct and the group-claim path stay as they are for products that embed kanbus-api; `KanbusCloud` adds the sign-in and membership surface on top.

## Sign-in contract

A deployment publishes one unauthenticated discovery document, and the CLI needs nothing else to sign in.

`GET https://<domainName>/.well-known/kanbus-cloud.json` answers

```json
{
  "protocol": 1,
  "api_endpoint": "https://boards.example.com",
  "issuer": "https://cognito-idp.<region>.amazonaws.com/<pool>",
  "client_id": "<public app client id, no secret>",
  "oauth_domain": "https://<prefix>.auth.<region>.amazoncognito.com",
  "token_endpoint": "https://<oauth_domain>/oauth2/token",
  "callback_uri": "http://127.0.0.1/callback",
  "broker_endpoint": "https://<broker function URL>",
  "remote_callback_uri": "https://boards.example.com/cli/callback",
  "tenant_mode": "multi",
  "default_tenant": null
}
```

These are exactly the fields of the cli-login `Target` (plus `tenant_mode` and `default_tenant`), so `kanbus login` and `kbs login` build a Target from the document and use the shared cli-login client: loopback PKCE when a browser is local, and the broker with an approval URL and matching code for `--remote` shells and agents' hosts. The session is kept in the operating system secure store under the target's key, in one format shared by `kbs` and `kanbus`.

Rules:
- The document is served over HTTPS only and the CLI refuses any other scheme. It contains no secret: the app client is public, PKCE-only, with no client secret and no implicit or password flows.
- A board's `.kanbus.yml` records `cloud: {url: <domainName>, tenant, project}`. The CLI fetches the discovery document from that URL, so moving a deployment is a one-line change and no client carries issuer or client-id settings of its own.
- The approval pages (`/cli/approve`, `/cli/callback`) are served by the deployment's own domain from a small function, per the cli-login protocol; the broker's function URL is public by design and rate limited. The broker runs the `cli-login` broker template (`infra/broker.yaml`) unchanged.
- The API accepts the access token only through the existing JWT authorizer. Tokens are short lived; the refresh token never leaves the secure store.
- `kbs login --cloud <url>` stores the session; `logout` revokes the refresh token; `whoami` prints identity, tenant roles and the boards the session can reach, by calling `GET /api/me`.

## Identity

The verified subject (`sub`) is the stable key. Each member also has a **handle**, the string used as assignee, author and actor on cloud boards and the value `KANBUS_USER`-style tooling shows. The handle is stored with the membership record, defaults to the local part of the verified email, must be unique within the tenant, and can be changed by a tenant owner. Git boards keep using whatever `KANBUS_USER` says; a person who works on both sets their handle to the same string once.

## Membership and roles

Access to a board is decided by records the service owns, not by Cognito groups, so adding or removing a person takes effect on the next request with no redeploy and no AWS call from the service or a client.

| Role | Can |
| --- | --- |
| `reader` | read the board |
| `member` | read and write issues |
| `board_owner` | member, plus manage that board's members and archive it |
| `tenant_owner` | every board of the tenant, create boards, manage tenant owners |
| `operator` | configured at deploy time; creates tenants; no implicit board access |

Records are control objects in a reserved namespace: `members/<tenant>.json` (tenant owners and handles) and `members/<tenant>/<project>.json` (board roles), each written with a revision check like the relations records, so concurrent edits never lose a change. The service resolves a request's grants from the verified `sub` and these records; a Cognito group claim, when present, remains an additional source for embedded products.

New routes, all requiring a signed-in user:

| Method | Route | Contract |
| --- | --- | --- |
| GET | `/api/me` | identity, handle, tenants and boards with roles |
| PUT | `/{tenant}/{project}/api/config` | a `tenant_owner` creates a board; a project key is required, never defaulted |
| GET | `/{tenant}/{project}/api/members` | list members; any member may |
| PUT | `/{tenant}/{project}/api/members/{subject or email}` | `board_owner` adds or changes a member with a role and optional handle |
| DELETE | `/{tenant}/{project}/api/members/{subject}` | `board_owner` removes a member; the last owner cannot be removed |
| POST | `/api/tenants` | an `operator` creates a tenant and its first owner (`multi` mode only) |

Adding a person by email creates a pending invitation that binds to the first sign-in whose verified email matches, so the owner never needs to know a subject.

## Commands

`kbs`/`kanbus`: `login`, `logout`, `whoami` (kbs-876d15b1), `cloud board create <tenant>/<project> --key <key>`, `cloud member add|list|remove`. `kbs cloud token` is removed: there is no `/api/tokens`, and per-board agent tokens are a later design (kbs-1953d9d9) built on the same sessions.

## Deployment and CI

The stack deploys through CI with GitHub OIDC into the account chosen in kbs-832a2110: a deploy role trusted only by this repository's release workflow, with no long-lived keys. A person with AWS access is needed once, from the M1, to bootstrap CDK and the OIDC role.

## Bar for hosting other people's data

Anthus does not take an outside tenant onto a Kanbus cloud that it operates until every item below is done. This applies to the hosted and dedicated shapes. Ryan set the rule on 2026-12-31.

- [ ] A restore from backup has been carried out and checked.
- [ ] Tenant isolation tests pass.
- [ ] Monitoring is in place.
- [ ] An incident response and disclosure plan exists.
- [ ] Terms of service are published.

## Implementation order

1. Membership records, grants resolution, `GET /api/me`, member routes and board creation by a tenant owner, in kanbus-api with Gherkin and tests (no AWS needed).
2. The discovery document and approval pages in kanbus-api, then `KanbusCloud` in `@kanbus/cdk` with CDK assertion tests.
3. `kbs`/`kanbus` cloud commands over the cli-login client (also kbs-876d15b1).
4. AWS account choice and bootstrap on the M1, then the CI deployment and a live proof.

## Open questions for Ryan

- Role names and the handle rule above are proposals; say if the hosted service needs a billing or plan concept per tenant before tenants can be created.
- Whether `reader` should exist in the first release or arrive with agent tokens.
