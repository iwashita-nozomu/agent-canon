# experiment-lifecycle
<!--
@dependency-start
contract skill
responsibility Owns experiment run identity, lifecycle state, reproducibility core, and explicit rerun/publication decisions without owning artifact files or report prose.
upstream design ../canonical/skills.md skill canon registry
upstream design structure-planning.md reusable experiment and report structure contract
upstream design prose-reasoning-graph.md claim support and source-based reasoning review
@dependency-end
-->

## Method

依頼のモデル・条件・更新数を揃え、最終判断を変える測定か、明示依頼された測定だけを追加します。既存結果を先に使い、採否を左右する曖昧さは着手前に解消します。長い実行は短時間で見えない量、その観測時点、所要時間の根拠を示します。合意した範囲・停止条件を保ち、[設定](computational-optimization.md#hyperparameter-selection)と[追加変更](computational-optimization.md#before-optional-changes)に根拠を置きます。

短い診断・試しの計算・比較は会話と既存の実行出力で判断し、別の手順書・メモ・topic・報告を作りません。研究の主張を裏づけるため採用する正式実験では、既存の実行経路でソース・設定・コマンド・結果を対応付けます。長時間の投入では受付と結果保存先を伝え、完了を確認します。途中で判断の前提が変われば[実験の必要性と条件](../internal-routines/experiment-change-loop.md)を見直します。

## Topic boundary

Use the project's execution entry point, topic layout and artifact records.

Follow [result retention](retention.md) when removing code or invalidating results.
正式実験の branch は既存 README・設定・報告で起点と目的を辿れるようにします。論文・報告の作成は依頼または採用する成果の必要性によります。
