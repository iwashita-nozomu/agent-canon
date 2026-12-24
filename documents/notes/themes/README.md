# Theme Notes
<!--
@dependency-start
contract reference
responsibility Documents Theme Notes for this repository.
upstream design ../README.md notes lifecycle index
@dependency-end
-->


複数の調査・実験をまたぐ topic 知見の置き場です。対話由来の private knowledge と
feedback の正本は `agent-canon-log` とします。

## 役割

再利用できる知見、うまくいった工夫、失敗とその理由をテーマ単位でまとめます。

## 形式

原則 1 theme 1 file。確度（`Known` / `Likely` / `Open`）と
観測・文献の別を示し、worktree の時系列や branch 名は本文の主題にしません。
内部履歴を参照するなら `References` や `diary/` へ。

## Template

[THEME_NOTE_TEMPLATE.md](./THEME_NOTE_TEMPLATE.md)。再発知見は private log を
`agent-canon k search` / `k read` で確認し、恒久ルール・好みは担当正本へ反映します。
