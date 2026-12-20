# Experiment Review（実験レビュー）
<!--
@dependency-start
contract template
responsibility Documents Experiment Review for this repository.
upstream design ../../agents/canonical/ARTIFACT_PLACEMENT.md artifact placement contract
@dependency-end
-->

{{>reader_map}}
{{>review_contract}}

{{>findings_required_change_table}}

## Review Focus（確認点）

平均や集約で失敗を隠さず、評価指標の妥当性と再実行の要否を判断します。

## Critical Questions（重要な問い）

- conclusion が平均値だけに依存していないか。
- headline metric の横に success rate と failure kind があるか。
- baseline comparison が同じ case と condition で行われたか。
- abstract が主要結果を数値と対象範囲付きで述べるか。
- Results が explanation より先に observation を報告するか。
- Discussion に Results に置くべき新しい evidence が混入していないか。
- 主要な図表は本文なしで読めるか。軸名・単位・線形／対数の区別があるか。
- 各 major conclusion が supporting figure/table を指すか。
- dimension/level sweep が連続しているか、例外があれば正当化されているか。
- interpretation が観測 data に支えられるか、それとも speculative か。
- 次の code change または claim の前に不足している evidence は何か。
