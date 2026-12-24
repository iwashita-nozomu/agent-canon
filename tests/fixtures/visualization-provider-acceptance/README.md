# Visualization provider acceptance fixture

Synthetic checkout and billing Rust services use deterministic gateway and store
fakes. In each snapshot, run `cargo fmt --all -- --check` and
`cargo test --offline` (five base tests, eight head tests in the recorded run).
These verify return values, statuses and persistence requests, not live HTTP,
payments or PostgreSQL. The head changes the authorization endpoint to
`/v2/billing/authorize`, requires `idempotency_key`, adds
`POST /v1/billing/attempts` and records transient gateway failures as HTTP 202.

## Source relationships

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

Cargo manifests contain no inter-package edges. A manifest graph does not show
the interface calls or SQL effects in the table. The fixture's CODEOWNERS team
and temporary remote are synthetic; do not publish to that remote.

## Recorded provider comparison

Source commits: base `79a9e7f44a36bfe0bad5ce444ae5b85dbd575541`, head
`c1f0f849806c7f064aa8961296bd26be68e2ab00`. UIGraph Lens uses the artifact
baseline `d740de0696c3fdeae6950a9ad4375e710443b7ca` (same base service
code); its input included 12 changed committed files and excluded uncommitted
artifact edits.

| View | Base evidence | Head evidence | What it establishes |
| --- | --- | --- | --- |
| OMM 0.2.0 | `overall-architecture` and `request-lifecycle`; billing subtree has no `attempt-recorder` child | Both perspectives remain; the billing subtree adds `attempt-recorder`, and the request lifecycle adds the retry-attempt path | Recursive node and child-directory navigation, descriptions, and diagrams work through the native viewer API. `omm validate` passes for both revisions. The viewer HTML still references CDN assets; this run does not establish offline rendering. |
| UIGraph 1.0.6 | 2 services, 2 API endpoints, 3 dependencies, 2 diagrams | 2 services, 3 API endpoints, 3 dependencies, 2 diagrams | `sync` and the loopback viewer load both service catalogs; the additional billing endpoint is present in the head catalog. The API specs, SQL schema, diagrams, and source notes remain separate native files. |
| Nessa Docs 0.1.0 | 5 pages; the payment flow has 7 source references and 4 diagram details | 5 pages; the payment flow has 9 source references and 4 diagram details | `validate:docs` reports no issues at either revision. The viewer serves the selected payment flow and its source/diagram details. |
| Native dependency graph | 0 declared Cargo dependency edges; 78 tracked paths | 0 declared Cargo dependency edges; 79 tracked paths | The source checker passes and exports a header-only TSV; the native dependency projection has no package edges. It cannot show the interface-level checkout-to-billing flow or retry branch documented by the architecture providers. |

Viewers ran in a disposable `node:24.19.0-slim` container with
`--network none`, read-only mounts and a container-local HOME. OMM bound a
wildcard address; UIGraph and Nessa bound loopback. All stopped cleanly;
UIGraph reopened the same catalog. This tested APIs, not browser layout.

A separate Chromium run showed two OMM levels when perspectives reused service
names, and three with one perspective. Edited sidebar text needed a reload
and missing children could leave stale nodes. OMM requires CDN assets and can
render active HTML and follow links outside the document tree. Keep it on
isolated trusted inputs; ordinary browsing uses native Markdown.

Two isolated Lens runs selected the base configuration over the conflicting
head configuration and produced distinct run records, but failed at `map`
without Codex; the unauthenticated PR route failed explicitly. This is not
evidence of review correctness, successful cache reuse, head-change handling,
model quality, or token/time cost. No Lens finding was accepted.

Refresh checks preserved hand-written OMM and UIGraph notes and the root
`AGENTS.md` / `CLAUDE.md` sentinels; the UIGraph setup file matched the pinned
upstream template. Verify generated claims against the source paths above.
