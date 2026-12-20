# ChatGPT / Codex Request Routing

<!--
@dependency-start
contract agent-runtime
responsibility Owns the ChatGPT conversation-closure versus Codex workspace-execution decision and typed handoff packet.
upstream design ../skills/README.md public and private skill visibility boundary
upstream design ../../documents/design/request-intent-and-update-relation.md explicit read, write, and request-update semantics
downstream design ../../AGENTS.md standalone repository entrypoint consumer
downstream design ../../ROOT_AGENTS.md live-integration entrypoint consumer
downstream design ../skills/agent-orchestration.md Codex-side workflow and owner routing consumer
downstream design github-connected-work.md current-session transport under the execution owner
downstream implementation ../../.codex/personal/skills/_chatgpt-codex-routing/SKILL.md private runtime discovery adapter
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/chatgpt_codex_routing.rs deterministic decision owner
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/chatgpt_codex_routing_native.rs finite-relation and monotonicity validation
@dependency-end
-->

## Route by requested outcome

Use chat for explanation, planning and reasoning from available information.
Use Codex for an explicit execution request, a workspace change, an observation
that needs local state or commands, iterative repair, or repository delivery.
For a mixed request, retain the full objective and send the execution portion
with its evidence requirements to [orchestration](../skills/agent-orchestration.md).

Respect an explicit chat-only limit. Explain any result that requires workspace
access and complete the supported analysis. Use an authorized connected
session for [GitHub work](github-connected-work.md).

The [native routing implementation](../../tools/runtime/dispatch/agent-canon/src/chatgpt_codex_routing.rs)
defines the machine-readable inputs, decision and reason ordering.
