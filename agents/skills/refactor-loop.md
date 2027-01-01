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

[入口から利用側](repository-reading.md)まで公開 API、設定経由の利用、失敗時の保護をたどり、[維持する仕組み](../../documents/conventions/software-engineering-principles.md#sep-06-kiss)を見極めます。

- [既存の実装](code-decomposition.md)で役割を担えるなら利用側を直接つなぎ、中間層を除きます。
- 固有の差があれば共通部分だけをまとめます。例えば、一覧と図で同じ集計結果を使い、表示だけを分けます。
- 独立して変わる規則や権限の境界は分けて保ちます。仕様から得たテストの期待値も、実装の誤りを検出するために独立させます。

[文書](document-canon-cleanup.md)では共通の説明を一か所に置き、[数式](computational-optimization.md#remove-unsupported-stabilization)では同じ仮定で成立する導出を共有します。

## 移行と確認

[依存順](dependency-analysis.md#conditional-cross-module-resolution)に利用側を移して[旧経路](../../documents/design/responsibility-cleanup.md#duplicate-implementation-retirement)を除きます。
最後の用途が消えた設定・補助・検査から、さらに役目を終えた依存をたどります。
元の入口や導出で結果と保証を確かめます。[レビュー](change-review.md#review-and-recheck)では統合先や利用側に移った手間も含めて見直します。
