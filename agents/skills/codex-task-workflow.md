# codex-task-workflow

<!--
@dependency-start
contract skill
responsibility Carries a selected repository-changing task through its current owners and closeout.
upstream design ../canonical/CODEX_WORKFLOW.md phase selection
upstream design ../canonical/CODEX_IMPLEMENTATION.md design and implementation ownership
upstream design ../canonical/CODEX_COMPLETION.md validation and delivery
upstream design ../COMMUNICATION_PROTOCOL.md handoff boundary
upstream design ../task_catalog.yaml workflow and execution route
downstream design ../../.codex/personal/skills/codex-task-workflow/SKILL.md runtime discovery adapter
@dependency-end
-->

## Execution route

[依頼全体](agent-orchestration.md#decision-order)と得られた結果から残る仕事を見極めます。原因が曖昧なら[実際の挙動](dependency-analysis.md#method)をたどり、判断の対象が変われば[その時点の担当スキル](task-routing.md#in-flight-skill-reads)を参照します。

## Implementation and deletion

[必要な性質から設計を選び](../canonical/CODEX_IMPLEMENTATION.md#design-integrity-gate)、[共通規約](../../documents/conventions/README.md)と対象言語の規約（[C++](../../documents/conventions/coding-conventions-cpp.md) など）に従います。[差分](change-review.md#procedure)は利用側から見直します。

### MVP

試作は依頼された操作を入口から結果まで試せる形にします。画面は[ブラウザー](html-output.md)で確認し、利用者が試せる入口を示します。

## Validation and delivery

[検証と完了](../canonical/CODEX_COMPLETION.md#6-validation)では、変更した部分を組み合わせた結果を依頼の全成果と照合します。
