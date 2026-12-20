# Direct Luna Communication
<!--
@dependency-start
contract skill
responsibility Owns bounded packet exchange and truthful handback for direct Luna subagents.
upstream design ./agent-orchestration.md selects the logical role, Skill set, execution profile, and authority.
upstream design ./subagent-bootstrap.md owns launch readiness and lifecycle handoff.
upstream design ../canonical/CODEX_SUBAGENTS.md owns capacity and logical-role lifecycle policy.
@dependency-end
-->

## Inputs

[native handoff](subagent-bootstrap.md#launch-and-handoff)を使い、Luna の役割、Skill、effort、対象の根拠と再利用先、残る不足、読書き範囲、検証と成果を会話で渡します。

## Continuation

互換な作業は [既存の子](subagent-bootstrap.md#reuse-and-parallel-work)に差分を渡します。Luna指定時は他モデルへの変更前に利用可否を伝え、公開・merge・release の判断は親に残します。

## Output

Return the result, evidence and material limits. Use child-specific metadata
to identify the effective model and effort. Label requested settings as such
when runtime evidence is missing.
