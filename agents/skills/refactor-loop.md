# refactor-loop
<!--
@dependency-start
contract skill
responsibility Chooses what to remove, consolidate or keep separate from the outcomes and guarantees each part supports.
upstream design ../canonical/skills.md skill canon registry
upstream design dependency-analysis.md unified change-impact and repair-planning packet
upstream design ../../documents/design/responsibility-cleanup.md replacement retirement and necessary consumer migration
upstream design code-decomposition.md placement of implementation responsibilities
upstream design change-review.md evidence-driven review and recheck
@dependency-end
-->

## 削減の判断

**必要な役割と、それを独立して持つ理由を分けて考えます。**
[入口から利用側](repository-reading.md)までをたどり、公開 API、設定経由の利用、失敗時の保護を確かめます。
同じ保証を満たす案から、利用側を含めて変更箇所や分岐が減る構成を選びます。

- 用途を終えた処理は除きます。補正や例外分岐は、それを必要にした原因から見直します。
- 必要な役割は、同じ情報や規則を扱う[既存の実装](code-decomposition.md)にまとめられるか検討します。そこに利用側を直接つなげば、元の層を除けます。
- 固有の差があれば共通部分だけをまとめます。例えば、一覧と図で同じ集計結果を使い、表示だけを分けます。
- 独立して変わる規則や権限の境界は分けて保ちます。仕様から得たテストの期待値も、実装の誤りを検出するために独立させます。

同じ入力から決まる設定は元の情報から導きます。[文書](document-canon-cleanup.md)では共通の説明を一か所に置き、[数式](computational-optimization.md#remove-unsupported-stabilization)では同じ仮定で成立する導出を共有します。

## 移行と確認

[依存順](dependency-analysis.md#conditional-cross-module-resolution)に利用側を移して[旧経路](../../documents/design/responsibility-cleanup.md#duplicate-implementation-retirement)を除きます。
最後の用途が消えた設定・補助・検査から、さらに役目を終えた依存をたどります。
元の入口や導出で結果と保証を確かめます。[レビュー](change-review.md#review-and-recheck)では統合先や利用側に移った手間も含めて見直します。
