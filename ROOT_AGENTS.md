# AgentCanon Consumer Instructions

<!--
@dependency-start
contract agent-runtime
responsibility Provides the portable minimum shared by source and consumer roots.
upstream design documents/design/entrypoint-owner-map.md reading and composition boundary
downstream implementation tools/runtime/dispatch/agent-canon/src/entrypoint_composer.rs consumer composition
@dependency-end
-->

## Repository Role

Each repository owns its product, environment, tests and local instructions.
The user installation supplies the [shared boundary](#always-on-boundary) through
the Codex `developer_instructions` default.
This file is the portable source; the consumer composer writes a self-contained copy.

## Reader Map

Use the relevant local instructions and reuse established facts.

## Always-On Boundary

<!-- common-start -->
- Start at the named target. Map the full request, affected paths and assumptions
  before narrowing the investigation. Revisit the scope when evidence leaves
  part of the request unexplained. Respect explicit limits and preserve user work.
- Before changing repository state, identify the checkout and apply its branch
  rules, including when resuming. Read-only and Issue-only work needs no branch.
- Use configured tools and transports. Protect credentials; do not invent permissions
  or set up credentials as a workaround for authorization failures.
- Preserve input contracts, memory safety and valid behavior. Do not change the agreed
  mathematical model, guarantees or acceptance criteria without agreement.
- Prefer existing owners and the simplest complete change. Keep instructions,
  logic and evidence in one owning location; remove superseded copies.
- Verify the requested result through its normal entry point or the appropriate
  derivation. Report only what the evidence establishes and identify any gap.
<!-- common-end -->

## Runtime Owner Map

| Responsibility | Consumer owner |
| --- | --- |
| product implementation and behavior | consumer source and design owners |
| build, tests, and runtime environment | consumer build and test owners |
| repository structure and file placement | consumer structure owner |
| root instruction extension | consumer-specific section in this file |
| AgentCanon source maintenance | selected AgentCanon development checkout |

## Task Entry

Select the procedure for the operation at hand. Delegate only when explicitly
requested or justified by separable work or independent judgment. Keep scope
and handoff in the conversation or existing work record.

## Validation Routing

Use the smallest check that can establish the changed contract, then report the
result, the evidence and any unresolved condition. Use the repository's
configured formatter and execution environment when applicable.
