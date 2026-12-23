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

依頼全体と保留条件を保ち、[原因調査](dependency-analysis.md#method)と[標準診断](../../documents/design/runtime-debugging.md#tool-selection)で現在の問題を切り分けます。編集前に対象・根拠・方針を伝え、原因を直し、合意した性質を確認します。仮定を見直し、結果を伝え、明示の停止点を守って残りへ進みます。
