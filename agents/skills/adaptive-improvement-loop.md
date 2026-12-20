# adaptive-improvement-loop
<!--
@dependency-start
contract skill
responsibility Documents adaptive-improvement-loop for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/design/responsibility-rationale.md existing-evidence reuse and validation-selection boundaries
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/token_footprints.rs current Codex token comparison
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/export_agent_loop_traces.rs read-only selected-run hook trace projection
@dependency-end
-->

## Procedure

全成果と採否条件を保ち、既存結果・前提と現在挙動から競合する説明を調べます。[数値手法](computational-optimization.md#method-choice)を確認し、[判断に必要な測定](experiment-lifecycle.md#method)だけ一変更ずつ追加します。説明と合わない結果が出たら再検討し、不要になった変更を除き、依頼した成果を確立したら終えます。

## Agent-path comparisons

版と実際の記録を照合し、挙動は[同条件の評価](empirical-prompt-tuning.md#workflow)、費用は[トークン計測](tokens.md)で比較します。判断と根拠は既存記録へ。
