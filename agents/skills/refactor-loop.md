# refactor-loop
<!--
@dependency-start
contract skill
responsibility Finds dispensable work by tracing requirements to outcomes and removing superseded dependencies.
upstream design ../canonical/skills.md skill canon registry
upstream design dependency-analysis.md unified change-impact and repair-planning packet
upstream design ../../documents/design/responsibility-cleanup.md replacement retirement and necessary consumer migration
upstream design code-decomposition.md placement of implementation responsibilities
upstream design change-review.md evidence-driven review and recheck
@dependency-end
-->

## Purpose

求める結果を既存の情報と機能から得る最も単純な方法を考え、現状と照らします。
判断の軸は **「これを省くと、誰が、どの条件で、何を失うか」** です。
[入口から利用側](repository-reading.md)までの流れと、各要素が支える成果を双方向にたどります。
公開 API、設定経由の呼び出し、例外時の保護も利用の根拠です。

## 削減の判断

- 補正や例外分岐を必要にした原因まで戻ります。原因を取り除けるなら、そこを直して専用の処理も除きます。
- 同じ入力から決まる値は元の情報から導き、同じ計算結果を複数の出力に使います。同じ理由で変わる規則は[一か所](code-decomposition.md)で決めます。
- 既存の機能で保証を満たせる部分は任せ、固有の差だけを残します。例えば、既定値の決定元は一つにし、仕様から独立に得たテストの期待値は保ちます。

[文書](document-canon-cleanup.md)なら読者の判断が変わる説明、[数式](computational-optimization.md#remove-unsupported-stabilization)なら結論の導出や保証に必要な仮定・項を残します。

## 移行と確認

[依存順](dependency-analysis.md#conditional-cross-module-resolution)に利用側を移して[旧経路](../../documents/design/responsibility-cleanup.md#duplicate-implementation-retirement)を除きます。
最後の用途が消えた設定・補助・検査から、さらに役目を終えた依存をたどります。
統合先に増えた条件や、利用側へ移った手間も判断に含めます。

元の入口や導出で、必要な結果と失敗時の保証を確かめます。[レビュー](change-review.md#review-and-recheck)では、同じ変更をもう一度行うときの修正箇所と必要な判断を比較します。
