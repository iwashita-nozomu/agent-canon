<!--
@dependency-start
contract design
responsibility Documents the retained Codex role/model configuration owners and their boundary from task execution state.
upstream design ../../agents/agents_config.json owns permanent role identities and responsibilities
upstream design ../../agents/model_profiles.toml owns model/profile values and role bindings
upstream design ../../agents/canonical/CODEX_SUBAGENTS.md owns role descriptions and selection guidance
upstream design ../../agents/skills/agent-orchestration.md owns workflow and capability selection
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/codex_agent_role_eval/model_profiles.rs materializes role profile views
downstream design ../../agents/skills/computational-optimization.md owns mathematical-intent review
downstream design ../tools/formal_proof.md owns formal proof work
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/hook_dispatcher.rs owns the native hook route
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/run_evaluation.rs owns native Eval execution
@dependency-end
-->

# Codex Role and Model Selection

This document is a short map of the retained role and model configuration. The
listed source files remain canonical; this page does not define a second role
registry or a task execution protocol.

## Canonical sources

[Role identity](../../agents/agents_config.json), [model/effort binding](../../agents/model_profiles.toml), [selection guidance](../../agents/canonical/CODEX_SUBAGENTS.md) and [native generation](../tools/agent-canon.md) are separate owners. Update the owning source and verify generated `.codex/agents/*.toml`; never duplicate role/model values.

## Role selection

Select configured roles by responsibility: Sol coordinates; Luna covers reasoning/design/implementation/integration/review; optional Spark does bounded low-latency implementation, Terra cross-cutting read-only review, and Skill evaluation only explicit evaluation. Exact IDs and values are configured. Current user scope and native tools determine actual authority, never a role name.

## Independent domain owners

[Optimization](../../agents/skills/computational-optimization.md), [proof exploration](../../agents/skills/algorithm-proof-exploration.md) and [Lean evidence](../tools/formal_proof.md#proof-evidence-contract) own mathematical contracts. Native [hook](../../tools/runtime/dispatch/agent-canon/src/hook_dispatcher.rs), [event](../../tools/runtime/dispatch/agent-canon/src/hook_event_log.rs), [archive](../../tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs), [Eval](../../tools/runtime/dispatch/agent-canon/src/run_evaluation.rs) and [manifest](../../tools/runtime/dispatch/agent-canon/src/eval_manifest_paths.rs) keep their artifacts; no general run bundle.

## Execution boundary

Native Codex collaborates; the conversation and Git hold task state. No per-task lifecycle, spawn/writer receipt, close token or capacity inference from configured role settings.
