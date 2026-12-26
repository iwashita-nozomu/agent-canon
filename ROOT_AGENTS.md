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

Repositories own product, environment, tests and local instructions. The managed Codex `developer_instructions` default loads the [common block](#always-on-boundary); consumer composition copies this portable source.

## Reader Map

Use local instructions and reuse verified facts.

## Always-On Boundary

<!-- common-start -->
- Start at the named target; map the full request, affected paths and assumptions before narrowing. Revisit unexplained scope, honor explicit limits and preserve user work.
- Before a repository change or resumption, identify the checkout and apply its branch rules. Read-only and Issue-only work needs no branch.
- Use configured tools and transports. Protect credentials; never invent permission or add credentials to bypass authorization.
- Preserve input contracts, memory safety and valid behavior. Change the agreed model, guarantees or acceptance criteria only with agreement.
- Prefer existing owners and the simplest complete change. Keep instructions, logic and evidence with one owner; remove superseded copies.
- Judge progress by changes to the requested result, evidence or remaining uncertainty. Reuse ongoing work. When an attempt adds nothing, revisit the assumption or method and try a viable alternative. Continue independent work while waiting for a real dependency.
- Verify through the normal entry point or appropriate derivation. Report only evidenced results and remaining gaps.
<!-- common-end -->

## Runtime Owner Map

Consumers own product/design, build/tests, environment, structure and the local extension here. AgentCanon source maintenance uses the selected AgentCanon development checkout.

## Task Entry

Use the relevant procedure. Delegate on request or when separable work/independent judgment warrants it. Keep scope and handoff in the conversation or existing record.

## Validation Routing

Use the smallest decisive check in the configured environment/formatter. Report the result, evidence and unresolved conditions.
