# long-form-writing
<!--
@dependency-start
contract skill
responsibility Documents long-form-writing for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design structure-planning.md reusable document structure contract
upstream design ../../ROOT_AGENTS.md general documentation boundary
upstream design ../internal-routines/verification-result-structuring.md interpretation of measured quantities
upstream design prose-reasoning-graph.md claim support and source-based reasoning review
upstream design ../../documents/tools/formal_proof.md mathematical claim proof-obligation routing
upstream design code-visualization.md visualization selection and native renderer delegation
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_headers.rs validates this adapter dependency header
@dependency-end
-->

## Procedure

Use [structure planning](structure-planning.md#before-prose) for new prose or changes to the argument. Preserve the surrounding structure for local edits.

Describe the finished system: purpose, component responsibilities, public guarantees and rationale. State each fact once, link operating details to the runbook, and keep pending work in the Issue or conversation. Include procedures for how-to requests.

Read back edits and verify [evidence](../internal-routines/verification-result-structuring.md#structure-before-writeout). Use [Markdown checks](md-style-check.md) or the requested [external service](README.md#installed-external-skill-handoffs).

## Specification input

Identify revision and source location; preserve requirements, recommendations, examples and meaning carried by layout or markings. Apply [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174.html) only when adopted. Ask when unresolved choices change the result. Link the defining operation, schema, type or DDL for field constraints and explain the relevant behavior and transitions.
