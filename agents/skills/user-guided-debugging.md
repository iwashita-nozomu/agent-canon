# user-guided-debugging
<!--
@dependency-start
contract skill
responsibility Documents user-guided-debugging for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../ROOT_AGENTS.md shared parent-executed debugging boundary
upstream design ../../documents/design/runtime-debugging.md conditional standard diagnostic selection
downstream implementation ../../.codex/personal/skills/user-guided-debugging/SKILL.md exposes this workflow as a runtime skill
@dependency-end
-->

## Use When

ユーザーが一件ずつのデバッグを明示した場合に使います。

## Core Loop

依頼全体と保留条件を引き継ぎ、現在の問題を[原因調査](dependency-analysis.md#method)
で切り分けます。実行時の観測には[標準診断](../../documents/design/runtime-debugging.md#tool-selection)
と既存の実行環境を使います。

編集前に対象、根拠、修正方針を伝え、原因を持つ箇所を直します。
合意した範囲で性質を確認し、結果から仮定を見直します。
修正内容と確認結果を伝え、明示された停止点を守りながら残りの依頼を進めます。
