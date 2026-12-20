# long-form-writing
<!--
@dependency-start
contract skill
responsibility Documents long-form-writing for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design structure-planning.md reusable document structure contract
upstream design ../../ROOT_AGENTS.md general documentation boundary
upstream design ../internal-routines/verification-result-structuring.md interpretation of measured quantities
upstream design prose-reasoning-graph.md prose graph diagnostics and rewrite handoff overlay
upstream design ../../documents/tools/formal_proof.md mathematical claim proof-obligation routing
upstream design code-visualization.md visualization selection and native renderer delegation
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_headers.rs validates this adapter dependency header
@dependency-end
-->

## Procedure

Read the requested files and their sources. Identify the reader and the
question the document answers. Use [structure-planning](structure-planning.md#before-prose)
to settle section order and evidence before drafting.

Explain the finished system. In a design document, give the purpose, each
component's responsibility, the public guarantees and the reasons for the
design. State each fact once. Link to operational details in the runbook.
Keep pending decisions, TODOs and progress in the Issue or conversation.
Include procedures when the reader requested a how-to.

For a file edit, save the change and read the result. Check that each conclusion
follows from its [evidence](../internal-routines/verification-result-structuring.md#structure-before-writeout)
and that the requested files contain the finished text.
Use [Markdown checks](md-style-check.md) or the requested
[external writing service](README.md#installed-external-skill-handoffs).

## Specification input

Identify the adopted revision and source location. Preserve the distinction
between requirements, recommendations and examples. Resolve unclear values
from the governing sources or ask when the choice changes the result.
Apply [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174.html) when adopted by
the source. Check the original for meaning carried by layout or markings.

Link the defining API operation, schema, type or DDL for field constraints.
Explain the behavior and transitions the reader needs to understand.
