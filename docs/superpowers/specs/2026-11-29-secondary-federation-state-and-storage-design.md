# User/setting sync and pooled storage in a secondary federation — design

Date: 2026-11-29
Status: design — decisions resolved, ready for implementation.

## Problem

A box in a secondary federation can reach its site through more than one
gateway, and the edge proxy also acts as a load balancer. Two requests for the
same person can therefore be handled by different boxes, or arrive through a
different gateway than the one that first saw the box. Today the federation
syncs just enough to keep reachability: which gateways answer, which boxes
enrolled where, and who last heard a box. It does not carry the person's
accounts, groups or settings, so the view of "who am I and what may I change"
depends on which box answers. That is worse than an inconvenience: section
authorisation is decided from the local people file, so a balanced request can
be a different permission decision on each box.

The second half is storage. Longhorn already pools the spare disk of boxes
that join one edge's mesh cluster. Boxes behind different gateways of one
secondary cluster form one LAN and one federation, but they do not form one
pool. The handbook calls cross-site pooling a follow-up with its own design and
lists "one storage pool across boxes" as still to come. This document is that
design, for one federation at a time.

## Decided constraint: Rancher is the management plane

**Decision:** Rancher is a hard requirement, not a preference. Build on Rancher
as the management plane and Longhorn as the pooled-storage layer. Do not build
a bespoke control plane for either capability.

**Why:** the user's explicit direction. It also matches what the tree already
uses: k3s and rke2 are the two Kubernetes instances (`modules/cluster.nix:4-10`,
`docs/superpowers/specs/2026-09-09-k3s-mesh-design.md:80-109`), Longhorn is the
pinned storage chart (`modules/edge.nix:2003-2005`), and even the local VM
storage provisioner is `rancher/local-path-provisioner`
(`modules/edge-vms.nix:113-120`). "Rancher" here means the Rancher management
server and Fleet, not just those components. A second, hand-rolled authority
for clusters or settings would split ownership between two systems and
reintroduce the drift this project has repeatedly removed.

**Consequences, stated plainly:**

- No new gateway state service, new CRD as source of truth, new scheduler or
  hand-written control loop is an option below. Rancher owns cluster
  management; Longhorn owns pooled block storage.
- This supersedes
  `docs/superpowers/specs/2026-09-09-k3s-mesh-design.md:374-378`, which put
  "Rancher the management platform (Fleet, the multi-cluster UI)" out of scope.
  That line must be corrected when this is implemented.
- It does **not** make Rancher the sign-in authority for the box's admin pages,
  nor does it put passwords in a Kubernetes secret. Authelia and the people
  file stay where `docs/security-model.md:73-130` puts them. Rancher is the
  management plane for clusters and Kubernetes-facing configuration; the
  NixOS configuration keeps its existing keepers.
- Rancher does not itself pool storage. One Longhorn pool still needs one
  Kubernetes cluster whose nodes hold the disks. Rancher manages and imports
  that cluster; it does not make three clusters into one pool.

## Goals

1. A person's public identity facts and the settings that govern their work
   are the same on every box that can handle a request for them in one
   secondary federation.
2. No password hash, spare key, appliance token or mesh signing key becomes
   federation state.
3. Boxes in one secondary federation can form one Longhorn pool managed by
   Rancher, without opening an edge's 9345/6443 to another site.
4. Everything keeps the appliance property: a box boots, serves its own data
   and rebuilds with the edge and Rancher down.
5. A person's identity and settings follow the request. When the load balancer
   sends them to a different box, they do not sign in again and no setting or
   work in progress is lost.
6. The system administrator acts once per federation, not once per box: no
   hand-syncing boxes, no copying user accounts, no babysitting a pool.

## Non-goals

- A single pool across all sites of a hub. That still conflicts with
  `handbook/docs/in-depth/edge-federation.md:270-276` and would need its own
  decision.
- Migrating an existing appliance or an installed base.
- Making the market sell a local-only pool by default.
- Replacing the local k3s instance, the published branch sync or the box's
  private configuration repository.

## Anti-goals (a failure even if it works)

- A box whose own services need Rancher, the hub or another gateway at boot.
- A path where a remote change can create `losos-owner`, remove the last
  administrator, reset an account's password, or grant a section without the
  same checks an Apply goes through.
- A path where `kindashared` capacity reaches the market or an official
  edge's cluster.
- A "user sync" that tells one box which people have accounts on another
  without the person's consent.
- A person who sees a sign-in page, or loses a setting, because the balancer
  moved their request to another box.
- An administrator who has to touch each box to add a person, change a
  setting, add a disk, or heal a pool.

## Convenience is a requirement, not a trade-off

Security and privacy are constraints here, not the only objective. The point is
that everyone, including the sysadmin, ends up with a simpler life than they
have today. A design that is safe but leaves the common path manual has failed
this design. Two commitments follow:

1. **The request follows the person.** The edge proxy balances load, so a
   person's next request can land on a different box. They must not see a
   sign-in page, lose a setting, or get a different answer to "what may I do"
   because of it. Sign-in happens once against the issuer; the signed
   assertion travels with the request, and the receiving box verifies it and
   issues its own local session before it answers.
2. **The administrator acts once.** Adding a person, changing a setting,
   adding a disk or healing a pool is one action for the federation, not one
   per box. No per-box user copying, no per-box config sync by hand, no pool to
   watch. When a box joins or fails, the federation converges without anyone
   logging into that box.

### Manual admin steps, counted

`N` is the number of boxes a person or a pool spans. The counts below exclude
the one-time setup of Rancher and the federation itself. "Per failover" means
the balancer sends a request to a box that has not seen that person before.

Capability A:

| Option | Add or change one person/setting | Per failover | Admin upkeep |
| --- | --- | --- | --- |
| A1 · Affinity only | affinity is already hashed today; each box's account still made by hand | 1+ per person: create the account, person signs in again | none automated; drift grows with N |
| A2 · Signed secondary sync | 1 record, but consent and authority decided by hand for each | 0 once recorded | guard the cluster secret; peer table is memory-only |
| A3 · Pairwise mesh links | 1 invitation per pair (N−1 links) | 1 per uncovered box: new link, then sign-in | maintain links as boxes come and go |
| **A4 · Mirror + federated sign-in (recommended)** | **1 vouched assertion at the issuer; boxes create accounts themselves** | **0; no re-login while the assertion is current** | **approve issuer once; Fleet bundle once** |
| A5 · Rancher as sole authority | 1 change in Rancher | 0, but people file and Rancher drift apart | reconcile two identity stores |
| A6 · Hub directory | 1 change on the hub | 0, but every person is visible to the hub | hub operator runs the directory |

Capability B:

| Option | Add one box | Ongoing | On box or gateway failure |
| --- | --- | --- | --- |
| B0 · Status quo | 1 join per edge pool (N pools) | watch each pool | manual rejoin |
| **B1 · Rancher federation-local cluster (recommended)** | **1 opt-in on the box; Rancher registers it** | **one pool in the Rancher UI; no per-box sync** | **Longhorn reschedules; no admin action** |
| B2 · Multi-cluster + backup | 1 per cluster, then configure backup jobs | manage clusters and a backup target | restore by hand |
| B3 · Cluster across sites | 1 join over the uplink plus a CNI overlay | slow WAN replication to watch | automatic but slow |
| B4 · SkyPilot k3s reused | 0 new cluster, but a tier decision each time | two sharing tiers in one cluster | unclear ownership |

The recommended options are the only ones that are both automatic and do not
move a secret or a person's directory across a trust boundary. A1 and B0 are
cheap to set up but hand the work back to the admin on every failover and every
new box. A5 and A6 are automatic only by paying with a second identity store or
hub-wide visibility, which the security constraints rule out. A2 is automatic
but makes a shared gateway secret the authority for people, which is not
acceptable even though it saves steps.

### Where convenience and security genuinely conflict

Stated plainly rather than buried:

- **Opt-in identity versus "everyone everywhere".** `cloud/mesh/mod.rs:167-169`
  requires that an offer not reveal who has an account here. Auto-provisioning
  every federation user to every box would break that. The common path stays
  automatic for a person who has consented once; a box that has not been told
  about a person stays quiet. One one-time consent by the person is the price
  of the privacy rule, and the admin is not in that loop.
- **Rancher's reach versus no babysitting.** Rancher gets cluster-level
  authority and sees metadata. A purist could keep it out, but that puts
  per-box management work back on the admin, which the user has rejected. Keep
  the management server operator-controlled, the agent outbound-only and the
  account scoped; do not reduce it to a read-only observer that cannot do the
  job.
- **Caching identity facts versus re-login.** A receiving box must hold signed
  group facts to answer without the issuer, so there are more copies of public
  facts. No secret crosses. That is accepted: a sign-in on every balanced
  request would be worse for the person and would not improve secrecy.
- **Buyer-side restic versus zero-touch storage.** The recovery code is a
  manual step for the buyer, not the admin, and stays. A lender can read what
  lands on its disk (`handbook/docs/in-depth/mesh.md:125-128`); removing
  encryption to simplify the pool is not an option.
- **Excluding `kindashared` versus one big pool.** Some boxes will not join a
  market-eligible pool and keep their own capacity. That is less convenient
  for those owners, but merging the tiers would break the promises in
  `handbook/docs/types/storage-modes.md:45-70`.
- **Local-only overrides convenience.** `AGENTS.md` allows only
  local/self-hosted instances. Nothing in this design depends on an external
  inference service, and no hosted instance is a candidate — that rule wins
  before convenience is weighed. If inference is ever involved, the only
  acceptable basis is what already exists here: the loopback-only, keyless
  endpoint in `backend/src/tag/unsloth.rs` and `docs/tag-unsloth.md`. Do not
  search for or propose a hosted one.

## Current state, with references

A word of warning on "mesh": this tree uses it for three different things —
the Kubernetes/Longhorn cluster (`modules/cluster.nix`, `modules/edge.nix`),
person-to-person file-sharing links (`backend/src/cloud/mesh/`,
`modules/cloud.nix`), and the gateway federation
(`handbook/docs/in-depth/edge-federation.md`,
`edge/registrar/src/secondary.rs`). The pool in this design is the first, the
federation is the third, and the second never carries accounts or settings.

### Federation and its one shared control channel

`handbook/docs/in-depth/edge-federation.md:16-43` defines primary, secondary
and tertiary links; `:52-79` defines secondary clusters and the runtime file
`losos.edge.secondary.file` (name, member, shared secret, joined peers, mode
0600). `edge/registrar/src/secondary.rs:63-77` is that file's shape;
`:114-145` is `SyncMsg`; `:49-61` caps peers at 16, allows five minutes of
clock skew and names the route `POST /cluster/secondary/sync`. Messages are
HMAC-SHA256 under the cluster secret with a domain-separated context
(`:257-286`); ages, not timestamps, carry when each gateway last heard a box.
The loop is in `edge/registrar/src/server.rs:4314-4350` (own message) and
`:4457-4580` (the route and the peer loop).

What travels today is deliberately narrow: enrolled boxes with their tokens
and last-seen ages (`server.rs:4311-4411`). The comment at
`secondary.rs:29-34` says the tokens cross the LAN in the clear exactly as on
a heartbeat, and that the secret never does. The peer table is memory-only
(`:315-330`), relearned after a restart. Operator whitelist rows are *not*
shared: `server.rs:4323-4328` sends an empty token for them, and
`:4409-4410` refuses to adopt a peer's version over one. `Peers::holds`
(`:413-442`) picks exactly one gateway to relay a box so the hub's route does
not flap. That solves routing, not user state.

`edge/registrar/src/secondary.rs:296-304` derives an rke2 token from the
cluster secret (`rke2_token`), but a repo-wide search finds only the definition
and its test (`:600-606`): no gateway currently serves a cluster. Do not treat
that helper as an existing control plane.

### Settings and configuration today

Three keepers write `/etc/nixos`, serialised on one daemon thread and one state
lock (`handbook/docs/in-depth/autoprovision.md:121-130`):

1. the box's private LosOS Repos configuration repository
   (`backend/src/config_repo.rs:1-30`); nothing secret is in it, and the
   repository is private because `/repos/` may be published through a tunnel
   (`:15-18`). `POST /api/config/sync` runs one pass on demand
   (`backend/src/losos.rs:1828-1840`, HTTP at `backend/src/http.rs:7234-7240`,
   admin-only in `backend/sections.json:252`). Divergence is *reported*, never
   force-pushed or merged (`losos.rs:1873-1885`).
2. the published branch that carries new versions.
3. the autoprovision mirror: one branch, `modules/overrides.nix` plus
   `boxes/<name>/`, "reachable without a prompt from every box of the mesh",
   with "nothing on it is secret"
   (`backend/src/autoprovision.rs:1-23`, `:35-46`;
   `handbook/docs/in-depth/autoprovision.md:24-45`). `plan_mesh`
   (`autoprovision.rs:258-282`) decides take/push/nothing; a take goes through
   the gates every Apply does, a clash resolves by mirror-head committer time
   against this box's last push (`losos.rs:2135-2145`, `:2186-2304`). The gates
   are shape, option document, edge gate and mesh check
   (`losos.rs:1996-2011`). `losos.autoprovision.enable` is off by default;
   taking a mesh's configuration means running what the mesh commits
   (`autoprovision.md:132-135`). The reconciler's first pass is after 20 seconds
   and then every 30 seconds, on one detached thread under the state lock
   (`config_repo.rs:513-517`, `:542-592`). Note a gap: the module sets only the
   mirror URL and box name (`modules/autoprovision.nix:45-55`), while the
   handbook says both "reachable without a prompt" and "one more private
   repository clone" (`autoprovision.md:26-30`, `:43-45`). How the mirror is
   authenticated has to be settled before it is trusted federation-wide.

### People and identity today

`/var/lib/losos-identity/users.yml` holds name, display name, groups and an
argon2id hash; lososd is its only writer and Authelia watches the file
(`backend/src/people.rs:1-18`, `docs/security-model.md:81-94`). The Users pane
is admin-only, refuses to change the owner, yourself or the last administrator
(`people.rs:85-101`; `docs/security-model.md:88-94`). Section access is read
from the file on every call, so removal takes effect immediately. The spare
Bearer key bypasses Authelia (`docs/security-model.md:104-108`) and can do
anything root can (`:44-51`).

Cross-box identity already has one working precedent: a person's own box gives
them a Matrix OpenID token, the receiving box checks it with the issuing box
over the LAN and creates an account under that identity —
`nix/tests/repos-federation.nix:11-16`, `backend/src/forge/matrix.rs:5-8` and
`:469-479`. No password hash crosses boxes there.

LosOS Cloud's mesh links are per-pair and signed by an Ed25519 key that never
leaves the box; another box's key is pinned on first contact
(`backend/src/cloud/mesh/identity.rs:1-9`, `:59-67`, `:131-153`). Offers are
accepted for people unknown here **so that a share does not reveal who has an
account on this box** (`backend/src/cloud/mesh/mod.rs:167-169`). That is a
privacy rule, not an implementation detail.

### Storage today

`handbook/docs/types/storage-modes.md:25-43`: a box lends unused room to a
replicated pool Longhorn runs "across the boxes of one edge"; the `shared`
account's directory is encrypted with a TPM-sealed key loaded only while
sharing is on, and `notshared` and `shared` cannot read each other. `:45-70`
adds the `kindashared` tier: local gateways only, no market, its own key and
its own account.

The mesh cluster is one rke2 cluster per edge. The edge runs the server and
deploys the pinned Longhorn chart; joining boxes are rke2 agents labelled
`node.longhorn.io/create-default-disk=true`, while the edge has no such label
and stores no replicas (`modules/cluster.nix:614-630`,
`modules/edge.nix:1976-2005`, `handbook/docs/in-depth/mesh.md:120-130`).
`docs/superpowers/specs/2026-09-09-k3s-mesh-design.md:158-171` records why the
cluster exists, and that cross-LAN replication needs an encrypted CNI overlay
and will be slow over WAN. The option already requires that overlay — canal
with WireGuard or cilium with WireGuard (`modules/options.nix:4464-4472`) — and
B1 inherits it. The two-cluster rule is an explicit warning in
`handbook/docs/in-depth/mesh.md:28-32`: a k3s agent cannot start while its
server is unreachable, so the box's own services must not live in the mesh
cluster.

`handbook/docs/in-depth/edge-federation.md:270-276` says the hub does not
bridge two sites' clusters, that nothing forwards 9345/6443 over the uplink,
and that cross-site pooling is a follow-up with its own design.
`handbook/docs/start/what-is-losos.md:50-53` lists "one storage pool across
boxes" as still to come. A lender can read what lands on its share; a buyer's
backups are encrypted on the buyer's box with restic and the recovery code
(`handbook/docs/in-depth/mesh.md:125-128`, `nix/tests/mesh-backup.nix:1-35`);
the registrar's storage path likewise keeps replicas, the edge and the network
on ciphertext only (`edge/registrar/src/server/storage.rs:1-11`).

Gateway-local scheduling already chose a *separate* k3s cluster for
kinda-shared capacity (`modules/skypilot-gateway.nix:1-10`, `:38-77`;
`docs/superpowers/specs/2026-11-15-skypilot-mesh-design.md:192-197`). That
cluster must not quietly become the Longhorn pool without revisiting that
decision.

## Capability A — user and setting sync

### What may be shared

| Data | Share? | Authority / guard |
| --- | --- | --- |
| Login name, display name, group membership, public signing key, home box | Yes, by explicit consent | The person's home box or Rancher-managed identity, signed; receiving box checks it before granting sections |
| Argon2id hash, spare key, appliance/mesh/rke2 tokens, fscrypt keys | Never | Stay on the box that owns them; Authelia's file and `/var/secrets` |
| NixOS options (`modules/overrides.nix`) | Yes, only through the autoprovision mirror | Same gates as Apply (`losos.rs:1996-2011`); cluster-wide only |
| Per-user UI preferences | Yes, as signed small records | Same consent and section checks; never a setting that rebuilds the box |
| Kubernetes-facing mesh settings (storage class, policies, scheduler knobs) | Yes | Rancher/Fleet manifests, scoped to the federation's cluster |

### Options

| Option | Shape | Security / privacy trade-off |
| --- | --- | --- |
| A1 · Affinity only | Make the load balancer pin each person to one box; no state travels. The official cluster already hashes appliance ids for edge choice (`edge-federation.md:81-100`). | Cheapest and safest: nothing new crosses a trust boundary. Fails the stated requirement during failover — a request that must move still finds no account on the other box. Cannot be the whole answer. |
| A2 · Extend the existing signed secondary sync | Add public user facts and small settings records to `SyncMsg`/`Peers`, reusing the HMAC channel. | No new transport, but the cluster secret is shared by every gateway, so any member can forge any record; tokens already cross the LAN in the clear and the table is memory-only. It tells every gateway who exists unless filtered. Consent and per-record authority would have to be invented on top — the beginning of a custom control plane, which the decided constraint rules out. |
| A3 · Pairwise LosOS Cloud links | Use the existing signed `Op` set and pinned Ed25519 keys to carry profile/group facts between boxes that have a share or an explicit link. | Strongest per-pair authentication and disclosure control; owner-box authority is already the rule (`cloud/mesh/mod.rs:1-14`). But it is a mesh of pairs, not a federation-wide view, and the `UNANSWERED = 500` offer table is not a directory. Good for shares; not sufficient for load-balanced requests. |
| A4 · Existing mirror plus federated sign-in | NixOS settings via the autoprovision mirror; users via the Matrix-OpenID-style vouching already in `git-federation.nix`/`forge/matrix.rs`, with Rancher/Fleet owning Kubernetes-facing settings. | Keeps password hashes local, reuses gated writes, and gives a receiving box a verified identity instead of a password to copy. Needs the issuer box reachable at first sign-in; a cached account must not become a permanent grant. No new control plane. |
| A5 · Rancher/Fleet as the whole settings and user authority | Put all settings and accounts in Rancher (Fleet GitOps plus Rancher SSO) and make Rancher the IdP for boxes. | One management plane, which is the decided direction for clusters. But Fleet manages Kubernetes manifests, not `/etc/nixos`, and Rancher's identity is for Rancher, not Authelia's file backend with its owner/last-admin rules. Making it authoritative would either duplicate the people file or bypass `docs/security-model.md`'s guarantees. Rejected as the *sole* mechanism; accepted for cluster-facing settings in A4. |
| A6 · Hub-side directory | Register every person and setting on the official hub so any edge can answer. | Would give the hub operator every person on every site and put a user directory on the relay path — the exact reason `edge-federation.md:157-162` gives for boxes not registering with the hub, and it conflicts with "the passport stays local" (`:282-284`). Rejected. |

### Recommendation for A

Adopt **A4**, with Rancher/Fleet carrying only Kubernetes-facing mesh settings:

1. **NixOS settings** continue through the existing autoprovision mirror. Its
   gates are already the Apply gates, its mirror is already non-secret, and
   its last-writer-wins rule is already documented and visible in the History
   pane. Do not invent a second settings authority.
2. **Cluster-facing settings** (Longhorn storage-class parameters, admission
   policy, network policy, scheduler knobs) become Fleet manifests in the
   Rancher management plane, scoped to the federation's cluster. This is the
   part of "settings sync" that genuinely belongs to the management plane.
3. **People** are provisioned by a signed vouched assertion, following the
   Matrix OpenID precedent: the issuer is the person's home box (or, if the
   user later chooses Rancher SSO as issuer, Rancher), the receiving box
   creates a local account with the asserted login and groups, and applies its
   own `losos-owner`/last-admin/reserved-name rules. Password hashes, the
   spare key and tokens are never in the assertion. Group changes carry an
   issuer sequence number; a stale assertion cannot restore removed access.
4. **The load balancer** keeps deterministic affinity where it can
   (`edge-federation.md:81-100` already hashes appliance ids), so convergence
   is not needed for every request. Affinity is a mitigation, not the
   mechanism: failover still needs 1–3.
5. **Offers of identity remain opt-in.** Syncing a person to a box is a
   positive act by that person, not an automatic consequence of two gateways
   sharing a secret. This preserves the rule at `cloud/mesh/mod.rs:167-169`.
6. **The signed assertion travels with the request.** The edge proxy forwards
   it to whichever box answers; that box verifies the issuer and grants a local
   session without a second sign-in. Per-user preferences ride the same signed
   record, so a balanced request does not lose state. This closes the gap
   between "the account exists there" and "the person is signed in here" that
   the OpenID precedent alone does not cover.

On convenience (counts in "Manual admin steps, counted"): A4 is one vouched
action at the issuer per person or change, zero per failover, and no per-box
user copying. It is the only option in the table that is zero-touch in the
common path while keeping hashes, tokens and the directory on the owner's side.
A1 saves setup work but turns failover into a manual account copy plus a
re-login. A2 and A5 buy automation by moving authority to a shared gateway
secret or a second identity store, so they are rejected even though their step
counts look low.

### Conflicts this does not wave away

- The secondary cluster's secret authenticates *gateways*, not people
  (`secondary.rs:60-61`). The design does not let a gateway vouch for a user
  it does not itself authenticate.
- The OpenID precedent creates a *Forge/LosOS Repos* account
  (`backend/src/forge/matrix.rs:1-17`), not an Authelia people-file account.
  This design extends the pattern; the people-file writer and the
  owner/last-admin/reserved-name guards must be applied, not assumed to carry
  over.
- A new assertion must not travel over a self-signed mesh link: signatures stop
  impersonation and modification, but with `self_signed` a middle box can read
  the traffic (`backend/src/cloud/mesh/dial.rs:4-8`). The proxied request over
  the TLS tunnel is the path here, not A3's pairwise link.
- `POST /api/config/sync` is admin-only (`backend/sections.json:252`); a
  remote mirror take is gated by `gate_overrides`, not by the caller's HTTP
  route. The same gates must apply to anything Fleet changes that touches a
  box setting.
- The mesh mirror's conflict rule uses wall-clock commit time
  (`losos.rs:2142-2145`), while secondary sync deliberately bounds clock skew
  and uses ages (`secondary.rs:57`, `:282-286`). Do not mix the two into one
  ordering rule; settings keep the mirror's rule, identity assertions keep an
  issuer sequence.
- Rancher seeing every imported cluster is new visibility for a site. Keep
  the management server under the site/hub operator's control, never a
  third-party tenant, and keep Rancher credentials off boxes except the agent.

### Implementation steps for a future session

1. Define the vouched-assertion shape and its validation as pure code beside
   `backend/src/forge/matrix.rs`/`backend/src/people.rs`; cover issuer,
   subject, groups, sequence, expiry, and the refusal cases from
   `people.rs:85-101`. No password field in the type.
2. Add a narrow box-side endpoint that accepts an assertion, checks the issuer
   the same way the OpenID flow does, and writes through the existing people
   writer; keep it admin/section-gated and audit-logged.
3. Wire the edge proxy to forward the signed assertion with the request so the
   receiving box can issue its own local session without a second sign-in, and
   carry per-user preferences in the same signed record. This is the step that
   makes "no re-login, no lost state" true rather than just "account exists".
4. Extend the existing mesh/History report with a user-sync line so a person
   can see which issuer granted which groups and when; do not expose the
   spare key or tokens.
5. Add Fleet bundles for the Kubernetes-facing settings only, with an explicit
   allow-list; refuse a bundle that tries to write NixOS settings or a people
   file.
6. Update `handbook/docs/in-depth/autoprovision.md` and the security model
   with the new assertion flow, and `edge-federation.md` with the fact that
   identity vouching is opt-in and gateway-scoped.
7. Tests: unit tests in `backend/tests/` for assertion validation and for
   owner/last-admin/reserved-name refusals; a VM test beside
   `nix/tests/repos-federation.nix` where one box vouches for a person, a second
   box creates their account and section access, a forwarded assertion yields a
   session with no second sign-in, a stale assertion is refused, and the issuer
   goes down without blocking local sign-in; a browser test of the History
   pane's new line; an admin-route test that the endpoint is not reachable by a
   viewer.

## Capability B — one Longhorn pool per federation, managed by Rancher

### What the pool is

One rke2 cluster whose nodes are the boxes of one secondary federation, with
one Rancher-managed Longhorn installation and one `longhorn` storage class.
Rancher is the management plane: cluster registration, RBAC, Fleet, health and
the Longhorn UI/operation surface. Longhorn remains the storage layer on the
boxes' `shared` directories. No new bespoke control plane is introduced.

### Options

| Option | Shape | Security / privacy trade-off |
| --- | --- | --- |
| B0 · Status quo | One Longhorn pool per edge; a secondary cluster's gateways share only routing. | Nothing new to attack. Does not deliver a pool across the boxes in one federation. |
| B1 · Rancher-managed federation-local cluster (recommended) | A single rke2 cluster for one secondary federation. Gateway(s) host its control plane on the LAN; Rancher management server imports/manages it through an outbound registration agent. Boxes join as rke2 agents with the `create-default-disk` label. Longhorn is deployed from the pinned chart. | Keeps 9345/6443 off the uplink and the hub out of the data path. Rancher sees cluster metadata and can change workloads, so its account must be tightly scoped and the management server must be operator-controlled. Reverses the current "each edge is its own cluster" sentence and needs the SkyPilot gateway-cluster decision revisited. |
| B2 · Rancher multi-cluster, Longhorn per cluster, backup/DR between them | Rancher manages several clusters; each has its own Longhorn pool; cross-site copies are snapshots/backups to a store, not a live pool. | Lowest trust and matches today's boundaries; no cross-site scheduling. Does not meet "one pool across boxes" — keeps as the fallback if the open topology question comes back "across sites". |
| B3 · Rancher-managed cluster spanning sites over the uplink | One cluster, gateways/boxes at several sites joined through the hub's uplink with a WireGuard CNI. | Gives a true cross-site pool, but forwards the control plane over a link the federation doc forbids bridging, and `k3s-mesh-design.md:166-171` says WAN replication is slow. Only if the user explicitly overrides `edge-federation.md:270-276`. |
| B4 · Reuse the gateway-local SkyPilot k3s cluster for Longhorn | Add Longhorn to `modules/skypilot-gateway.nix`'s k3s cluster. | No new cluster to run, but that cluster exists specifically so kinda-shared capacity never reaches the official edge (`skypilot-gateway.nix:67-74`). Sharing a cluster with a market-eligible pool would blur the sharing tiers; rejected. |

No option proposes a hand-rolled scheduler, a new gateway state protocol or a
new storage daemon: the decided constraint excludes them.

### Recommendation for B

Adopt **B1**, staged:

1. **One federation, one cluster.** Scope the pool to one secondary cluster on
   one LAN. Do not bridge it to the hub's cluster or another site's cluster.
   Rancher manages and imports it; the cluster's own API stays on the LAN,
   with Rancher's agent initiating the outbound connection.
2. **Keep the two clusters on a box.** The local k3s instance still runs the
   owner's own apps and boots with every other machine down
   (`handbook/docs/in-depth/mesh.md:28-32`). The federation rke2 agent joins
   only when `losos.cluster.enable` is on and the owner opted into this pool.
3. **Keep the sharing tiers.** `kindashared` boxes do not join a
   market-eligible pool; locally lent storage stays off the market unless the
   user later decides otherwise. The existing `shared`/`kindashared` keys and
   accounts are not merged.
4. **Keep buyer-side encryption.** A lender can read what lands on its disk
   (`mesh.md:125-128`); a pool spanning more boxes widens that set. Buyers keep
   client-side restic encryption with their recovery code
   (`nix/tests/mesh-backup.nix:1-35`). If private volumes are required later,
   that is per-volume encryption, not a reason to skip the buyer's layer.
5. **Let Rancher own cluster operations, not box boot.** Rancher/Fleet may set
   pod security, network policy and Longhorn parameters. A failed Rancher
   server must leave the cluster serving existing volumes; a box must never
   wait for Rancher to boot its own services.

The federation storage class is set to two Longhorn replicas, not the chart
default: a 30 GiB volume at three replicas costs about 90 GiB raw, while two
replicas still survive one box failure and add no component.

On convenience (counts in "Manual admin steps, counted"): B1 is one opt-in per
box and then no per-box pool work — Longhorn reschedules on failure and Rancher
shows one pool. It is the only option that removes babysitting without widening
the trust boundary to a hub or merging the sharing tiers. B0's "no new surface"
is paid for with N pools and manual rejoins. B2 keeps the old trust boundary but
makes recovery a manual restore; B3 and B4 are cheap in steps only by hiding a
cross-site override or a tier conflict. Rancher's reach is the price paid for
zero-touch operations; the mitigation is an outbound-only, scoped agent, not a
read-only observer that cannot do the job.

### Conflicts this does not wave away

- `edge-federation.md:270-276` says the hub does not bridge two sites'
  clusters and each edge is its own cluster. B1 keeps both facts for the hub
  but changes "each edge is its own cluster" inside one LAN. That sentence must
  be rewritten when this lands; it is a design change, not a clarification.
- `docs/superpowers/specs/2026-11-15-skypilot-mesh-design.md:192-197` decided
  gateway-local k3s for kinda-shared scheduling "not the official edge's rke2
  cluster". B1 adds a second gateway-side cluster. Running both on a gateway
  is a real resource and port-collision question, not a footnote.
- Rancher adds privileged agents and a remote management credential to a box
  whose security model has no shell and no inbound management port
  (`docs/security-model.md:13-23`). Enrolment must be signed and the agent
  outbound-only; otherwise this weakens the appliance boundary.
- Rancher is not currently pinned or offline-buildable here; the mesh chart is
  (`modules/edge.nix:2003-2005`). Packaging and pinning the Rancher server and
  agent is a prerequisite, not an afterthought.
- `edge/registrar/src/secondary.rs:296-304` derives a cluster token but is
  unused. Do not press it into service as a Rancher token; use Rancher's own
  registration mechanism.

### Implementation steps for a future session

1. Record the HA gateway topology in the ADR under `docs/decisions/`.
2. Package and pin the Rancher management server and registration agent the
   way the Longhorn chart is pinned; prove the box can boot and serve its own
   apps with both unreachable.
3. Add NixOS options under `options.losos` in `modules/options.nix` for the
   federation pool (cluster identity, Rancher registration token file,
   joining gateways, eligible sharing tier), with assertions that refuse
   `kindashared` and refuse a stock `mattbox` node name as
   `modules/cluster.nix:583-591` already does.
4. Wire the join so a box in this pool gets its registration from Rancher and
   the `node.longhorn.io/create-default-disk=true` label through the existing
   `modules/cluster.nix:614-630` path; no raw 9345/6443 over the uplink.
5. Deploy Longhorn from the existing pinned chart
   (`losos.edge.cluster.longhornChart`) into this cluster and expose one
   `longhorn` storage class, with Fleet bundles for policy only.
6. Update the handbook pages that call this future work
   (`what-is-losos.md:50-53`, `edge-federation.md:270-276`,
   `storage-modes.md:25-43`) and correct the SkyPilot design's Rancher
   out-of-scope line.
7. Tests: extend `nix/tests/cluster-vm.nix`, which today stubs the registrar
   join and explicitly excludes Longhorn (`:98-106`), to boot a Rancher-managed
   pool with two appliances and one gateway; extend `nix/tests/edge-clusters.nix`
   so a box behind either gateway sees the same Longhorn volume and no 9345/6443
   goes over the uplink; assert a `kindashared` box is not a pool member; assert
   a box's own k3s pods stay up with Rancher and the edge stopped; assert a
   buyer's backup is ciphertext on a pooled volume. Note that
   `nix/tests/mesh-backup.nix` uses a stand-in apiserver, so its assertion is not
   proof of real Longhorn replication — closing that gap is part of this step.

## Decided choices

The user resolved all eight open questions. Rancher as the management plane
and Longhorn as the pooling layer were already settled as hard constraints.
Nothing is left blocking implementation.

1. **Pool scope:** one pool per LAN federation. No pool spanning sites through
   the uplink; `edge-federation.md:270-276` stands unchanged.
2. **Rancher placement and authority:** one Rancher management server on the
   hub, with an outbound registration agent from each cluster. Rancher manages
   cluster lifecycle, not merely imports and observes clusters.
3. **Identity issuer:** the person's home box. Rancher SSO is not the issuer,
   so the Authelia people file and the `losos-owner` rules stay as they are.
4. **Fleet's remit:** Kubernetes-facing settings only. Fleet does not write
   NixOS settings; the autoprovision mirror and its gates remain their only
   keeper.
5. **Load-balancer scope:** boxes in one secondary federation only, not
   official edges in a hub's cluster. No user state goes onto the hub path.
6. **Market scope:** the federated pool is local-only, not market-eligible.
   This settles the conditional in recommendation B1's step 3.
7. **Gateway HA:** HA rke2 servers on all gateways. This deliberately departs
   from the simpler single-gateway-server option: it survives a gateway
   failure, at the cost of more weight on machines that also run SkyPilot.
8. **Assertion transport:** forwarded signed header or short-lived token
   exchange on the proxied request. No redirect back to the issuer, so
   "no re-login" stays literally true.

## SkyPilot compatibility

SkyPilot's own design calls for one mesh scheduler replacing the registrar's
systemd heads, with llama.cpp RPC as the memory pool, the official edge serving
shared capacity, and a gateway-local server for kinda-shared capacity
(`2026-11-15-skypilot-mesh-design.md:14-22,55-67,84-101,103-141,192-201`). A4
and B1 do not depend on that replacement. They need one federation rke2 cluster
for proxied requests and local-only pooled storage. Coexistence depends on
keeping those clusters and their admission scopes separate.

The tree contains a plan, not a finished scheduler. `modules/skypilot.nix:22-34`
pins one upstream manifest at build time and drops it into rke2's manifest
directory. Its `skypilot-jobs` namespace enforces Pod Security `baseline` and
only warns `restricted` (`:40-91`). `modules/skypilot-gateway.nix:38-51` starts a
gateway-local k3s server, but `:53-65` is still a namespace placeholder with no
API server deployment, and `:67-76` only writes a `marketEligible = false` policy
file. No gateway-local agent join exists in `modules/cluster.nix`, and
`nix/tests/kindashared.nix:18-29,310-372` still asserts the tier gate, not
SkyPilot placement.

The registrar has a serving path only when `--skypilot-api` is passed
(`edge/registrar/src/inference.rs:353-456,764-769`). No Nix module passes that
flag, so normal builds keep using systemd heads (`modules/edge-inference.nix:269-330`).
That path guesses three API routes, accepts any 2xx, and falls back to a local
URL. Rented compute is submitted as a plain Kubernetes Job, not through
SkyPilot, and the response describes metering that has no implementation
(`edge/registrar/src/server.rs:2346-2491`). The model-seed Job uses
`busybox:1.36` (`modules/edge-inference.nix:168-203`), so the offline claim is
not yet true either.

No repo-authored runtime path reaches hosted or cloud inference. The only
external fetch is the pinned build-time GitHub URL in `modules/skypilot.nix:27`,
and its contents are not vendored, so this audit cannot vouch for the upstream
manifest. Runtime calls go to the configured API base and the in-cluster
Kubernetes API. An operator could still point `--skypilot-api` off-box.

Concrete mitigations before any SkyPilot work is treated as production:

- Keep the federation rke2 cluster out of SkyPilot. Do not deploy a SkyPilot
  API server, serving jobs, or rented jobs there; Rancher and Fleet manage that
  cluster only. Gateway-local k3s stays a separate scheduler with its own pod
  CIDR, since `modules/inference-lend.nix:63-81` accepts the default
  `10.42.0.0/16`, which both clusters would otherwise share.
- Keep gateways unlabelled for Longhorn and leave Longhorn off the SkyPilot k3s
  instance. The federation storage class keeps two replicas and a volume cap;
  it does not absorb the 64 GiB model PVCs in `modules/edge-inference.nix:127-131`.
- Keep the sharing tiers disjoint. Kinda-shared capacity stays on the
  gateway-local scheduler and out of market listings, as
  `nix/tests/kindashared.nix:338-342` already requires. The local-only
  federation pool is not an extra SkyPilot backend.
- Constrain `--skypilot-api` to loopback or a LAN address, replace the guessed
  routes with the real pinned API, and set Pod Security `restricted` before
  relying on the fence. A4's forwarded assertion must also reach any proxied
  request whose backend becomes a SkyPilot endpoint.

Add `nix/tests/skypilot-federation-separation.nix`: one gateway with HA rke2
servers and SkyPilot k3s, one shared box, one kinda-shared box, one federation
box. Assert distinct cluster CIDRs and ports, no Longhorn disk on a gateway, no
SkyPilot namespace or pod in the federation cluster, a refused market listing
for the kinda-shared box, a federation pod refused at the lender RPC port while
a gateway-local pod is accepted, and no off-box API base or cloud credential in
any pod spec.

## What would change this design

- Rancher stops being a hard requirement: the B1 topology could be simplified
  and the SkyPilot gateway cluster reused; the A4 split would still hold.
- The user authorises a hub-visible directory or a cross-site control plane:
  A6 or B3 comes back, and the federation privacy rules are rewritten
  deliberately rather than assumed.
- A volume-encryption primitive lands on the box: the buyer-side restic layer
  could be complemented, not replaced, by per-volume keys.
