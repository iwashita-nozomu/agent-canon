# Visualization provider acceptance fixture

This synthetic fixture has two Rust service packages: `checkout-service` and
`billing-service`. It describes a checkout request, a billing authorization,
the external `https://payments.example.test/v1/charges` gateway, and a Postgres
payment store. The gateway and store are traits in the fixture; tests provide
deterministic fakes, so fixture runs do not contact an external service or
database.

`base/` is the starting snapshot. `head/` adds `idempotency_key`, adds a
payments migration, replaces `/v1/billing/authorize` with
`/v2/billing/authorize`, adds `POST /v1/billing/attempts`, and returns HTTP 202
for a transient gateway failure. The head snapshot also contains a conflicting
`.uigraph.lens.yml`; pull request review must use the base version.
The root `AGENTS.md` and `CLAUDE.md` contain hand-written sentinels for setup
preservation checks.
Each snapshot is a complete
Rust workspace, OpenAPI contract, migration set, and test source. Run its source
tests from the snapshot directory with `cargo test --offline`.

The base has five tests. The head has eight. They assert success and failure
results, HTTP statuses, payment persistence, and the new retryable attempt.

## Required source relationships

| Relationship or flow | Source evidence |
| --- | --- |
| Checkout API accepts a request | `contracts/checkout-openapi.yaml`, `services/checkout/src/api.rs` |
| Billing API accepts an authorization request | `contracts/billing-openapi.yaml`, `services/billing/src/api.rs` |
| Checkout invokes the billing-client interface for authorization | `services/checkout/src/lib.rs`, `services/checkout/src/billing_client.rs` |
| Billing invokes the payment-gateway interface | `services/billing/src/lib.rs`, `services/billing/src/gateway.rs` |
| Billing invokes the store interface; migration defines the payments table | `services/billing/src/lib.rs`, `services/billing/src/store.rs`, `services/billing/migrations/001_create_payments.sql` |
| Successful authorization asks the store fake to persist a payment | `services/billing/tests/flows.rs` |
| Declined authorization returns a failure | `services/checkout/tests/flows.rs`, `services/billing/tests/flows.rs` |
| Head adds a retryable branch and attempt record | head `services/checkout/src/lib.rs`, `services/checkout/tests/flows.rs`, `services/billing/src/lib.rs`, `services/billing/tests/flows.rs`, and `services/billing/migrations/002_idempotency_and_attempts.sql` |

The source tests exercise the public service functions with fakes and assert
returned results and persisted records. A provider diagram is acceptable only
when its edges map to the source paths above. A manifest dependency graph is a
separate view: it projects Cargo package dependencies and does not establish
runtime service calls, SQL effects, or API flows.
The Cargo manifests declare workspace members but no crate dependency edges. The
source contains calls through `BillingClient`, `PaymentGateway`, and
`PaymentStore` interfaces. Their endpoint constants and migration describe the
intended service boundary and schema; tests use fakes and do not execute HTTP,
a live gateway, or PostgreSQL.

The `CODEOWNERS` entry uses a synthetic team solely to satisfy the fixture's
UIGraph metadata. The repository URL in the temporary Git setup must likewise
be identified as a non-published fixture remote.

## Provider comparison on the same source snapshots

The provider runs use the base source commit
`79a9e7f44a36bfe0bad5ce444ae5b85dbd575541` and head source commit
`c1f0f849806c7f064aa8961296bd26be68e2ab00`. The committed baseline artifact
commit is `d740de0696c3fdeae6950a9ad4375e710443b7ca`; its service code is
unchanged from the base source commit.

| View | Base evidence | Head evidence | What it establishes |
| --- | --- | --- | --- |
| OMM 0.2.0 | `overall-architecture` and `request-lifecycle`; billing subtree has no `attempt-recorder` child | Both perspectives remain; the billing subtree adds `attempt-recorder`, and the request lifecycle adds the retry-attempt path | Recursive node and child-directory navigation, descriptions, and diagrams work through the native viewer API. `omm validate` passes for both revisions. The viewer HTML still references CDN assets; this run does not establish offline rendering. |
| UIGraph 1.0.6 | 2 services, 2 API endpoints, 3 dependencies, 2 diagrams | 2 services, 3 API endpoints, 3 dependencies, 2 diagrams | `sync` and the loopback viewer load both service catalogs; the additional billing endpoint is present in the head catalog. The API specs, SQL schema, diagrams, and source notes remain separate native files. |
| Nessa Docs 0.1.0 | 5 pages; the payment flow has 7 source references and 4 diagram details | 5 pages; the payment flow has 9 source references and 4 diagram details | `validate:docs` reports no issues at either revision. The viewer serves the selected payment flow and its source/diagram details. |
| Native dependency graph | 0 declared Cargo dependency edges; 78 tracked paths | 0 declared Cargo dependency edges; 79 tracked paths | The source checker passes and exports a header-only TSV; the native dependency projection has no package edges. It cannot show the interface-level checkout-to-billing flow or retry branch documented by the architecture providers. |

The OMM and Nessa source metadata identify `79a9e7f…` for base and
`c1f0f84…` for head. UIGraph's temporary Git fixture uses `d740de0…` as its
review base so the baseline provider files are committed; the reviewed code in
that commit is the same as `79a9e7f…`. The exact Lens input reports these base
and head SHAs, 12 changed committed files, and excludes uncommitted provider
artifact edits.

Both Rust snapshots pass `cargo fmt --all -- --check` and `cargo test --offline`:
5 tests pass at base and 8 at head. These tests exercise service functions with
fakes; they do not run HTTP servers, a payment gateway, or PostgreSQL. The head
changes the billing contract from `/v1/billing/authorize` to
`/v2/billing/authorize`, adds the required `idempotency_key`, adds
`POST /v1/billing/attempts`, and adds the retryable checkout result. The related
source, contracts, migration, and test assertions were read against each view.

The native viewers were run in a disposable `node:24.19.0-slim` container with
`--network none`, read-only project and tool mounts, and container-local HOME.
OMM returned the two perspectives and their nested children; its server binds a
wildcard address even in that container. UIGraph and Nessa listeners were
`127.0.0.1`. All three viewers stopped cleanly; UIGraph reopened and read the
same project catalog. These checks exercise server APIs, not browser clicks or
visual layout. No project Skill or external model generated a measured quality,
token, or time result. In particular, the pinned OMM scan Skill's independent
field-call cost is not measured here.

In a separate Chromium run, OMM 0.2.0 displayed only two levels when the
perspectives reused service names. A single perspective displayed three.
After an edit, the API returned the new text but the sidebar needed a reload.
Missing children could leave stale diagram nodes. The viewer requires CDN
assets, permits active HTML, and can read through links outside the document
tree. The native Markdown route remains the default for ordinary browsing.

Lens was run twice for the same base/head pair in a network-isolated container
without Codex, GitHub credentials, or user-home mounts. It created distinct
run records, selected the base `.uigraph.lens.yml` despite the conflicting head
file, then failed at the `map` stage with `Codex failed: The operation was
aborted`; later stages were skipped and token count remained zero. This
exercises failed-run retry and base-side configuration selection, not a
successful review, success-cache reuse, model quality, or a changed-head rerun.
The PR route without GitHub authentication returned an explicit authentication
failure. No Lens result or finding is accepted from these failed runs.

The hand-written OMM operator note, UIGraph operator note, root `AGENTS.md`,
and root `CLAUDE.md` sentinels remain unchanged across the artifact refresh.
The UIGraph setup file matches the pinned upstream template bytes. All generated
claims still require review against the source paths in the table above.
