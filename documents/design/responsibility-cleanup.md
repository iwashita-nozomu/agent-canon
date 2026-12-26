<!--
@dependency-start
contract design
responsibility Defines when to consolidate shared behavior and retire superseded implementations.
upstream design ../conventions/software-engineering-principles.md maintained code-space objective
downstream design ../../agents/skills/refactor-loop.md structural changes and consumer migration
downstream design ../../agents/skills/change-review.md review of preserved behavior
downstream design ../../agents/skills/README.md skill maintenance and distribution
@dependency-end
-->

# 責務の統合と旧実装の廃止

同じ判断を複数の場所で維持すると、変更のたびに利用側で挙動がずれます。
[全体の単純さ](../conventions/software-engineering-principles.md#sep-06-kiss)は、
その判断を所有する箇所と、利用側が知る必要のある依存関係から評価します。
独立に変わる要件は[別々の責務](../../agents/skills/code-decomposition.md)を持ちます。

## Duplicate Implementation Retirement

RC-09 では、置換先の実装、利用側の移行、旧経路の廃止を一つの変更として扱います。
残す範囲は公開契約、到達可能な呼び出し、状態や副作用、失敗時の保証で決まります。
既存の外部ツールを使う場合も、対象の版と提供範囲、導入先、ライセンスやデータ保護との適合が判断材料です。

[リファクタリング](../../agents/skills/refactor-loop.md)の対象には、設定、登録、生成物、
旧実装専用の依存・フラグ・検査も含まれます。共有部品と利用者の作業やデータを保ち、
[レビュー](../../agents/skills/change-review.md)で実際の入口から移行先の動作と参照先を確かめます。
復元元は対象の Git リビジョンです。

## Skill Maintenance Delegation

汎用の作成と改訂は [skill-creator](https://github.com/openai/skills/blob/main/skills/.system/skill-creator/SKILL.md)、
AgentCanon 固有の登録と配布は [Updating Skills](../../agents/skills/README.md#updating-skills) が担当します。
スキル数や記述量は構造の指標です。挙動と費用は[実際の依頼と結果](../../agents/skills/empirical-prompt-tuning.md#workflow)で評価します。
