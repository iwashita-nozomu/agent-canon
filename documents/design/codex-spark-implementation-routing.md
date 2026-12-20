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

| Concern | Owner | Role |
| --- | --- | --- |
| Permanent role identities, responsibilities, and Codex agent mapping | [`agents/agents_config.json`](../../agents/agents_config.json) | Selects the logical role and its responsibility. |
| Model, reasoning effort, and role/profile bindings | [`agents/model_profiles.toml`](../../agents/model_profiles.toml) | Supplies the configured model profile for each role. |
| Role descriptions and selection guidance | [`CODEX_SUBAGENTS.md`](../../agents/canonical/CODEX_SUBAGENTS.md) | Explains how the configured roles fit current workflows. |
| Generated role views | [`evaluate-codex-agent-roles`](../../documents/tools/agent-canon.md) | Materializes `.codex/agents/*.toml` from the canonical configuration. |

Update the owning source when a persistent role or model selection changes.
Treat generated views as readback. Do not copy model values or role instructions
into another registry.

## Role selection

役割は依頼内容と workflow から選び、正確な範囲は上記設定に従います。
Sol は親、Spark は範囲を限定した実装、Terra は横断の read-only review、skill evaluator は明示された評価に用います。
role や model の選択により権限は増えません。

## Independent domain owners

数理は [computational-optimization](../../agents/skills/computational-optimization.md)、
証明は [algorithm-proof-exploration](../../agents/skills/algorithm-proof-exploration.md) と
[証拠契約](../tools/formal_proof.md#proof-evidence-contract) を参照します。
フック・アーカイブ・Eval は各 source owner が入力・形式・検証を定め、汎用 run bundle にまとめません。

## Execution boundary

作業は選択した Codex の機能、会話、Git で管理します。専用 task lifecycle、
進捗記録、spawn/writer receipt、close token を要求しません。role profile は容量や実稼働の証拠ではありません。
