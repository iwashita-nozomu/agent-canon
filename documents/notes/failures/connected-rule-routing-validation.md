# Connected-session rule-routing validation

## Scope

2026-10-03、[Issue #1331](https://github.com/iwashita-nozomu/agent-canon/issues/1331)。
Base `85cbe467a75185be5b9acfad23f73f10dbda0439`、branch
`fix/1331-point-of-use-rule-routing`。このセッション外の障害は未確認。

## Failure Kind and Trigger

GitHub接続はsourceの読取とGit objectの公開を利用できます。一方、ローカルの
完全checkout・正規tool runtimeを必要とする操作は次の結果でした。

| 操作 | 期待 | 実際 |
| --- | --- | --- |
| `git clone --filter=blob:none --no-checkout https://github.com/iwashita-nozomu/agent-canon.git /mnt/data/agent-canon` | 基準sourceを取得する | `Could not resolve host: github.com`、exit 128 |
| `pyright-langserver --stdio </dev/null` | 関連定義・参照をLSPで取得する | executable未検出、exit 127。LSP解析は開始していない |
| `ruff format` に変更対象Python 3ファイルを渡す | `ruff.toml`によるformat | `ruff: command not found`、exit 127 |
| 部分sourceで `tools/bin/agent-canon docs format` に変更Markdownを渡す | 正規Markdown formatterで書式を揃える | entrypointが部分sourceに存在せず、exit 127 |
| 部分sourceで `python -m unittest discover -s tests/agent_tools -p test_point_of_use_skill_routes.py -v` | production loaderによる候補投影を確認する | `ModuleNotFoundError: No module named 'tools.agent'`、exit 1。assertionは未実行 |

Python対象は `tools/validation/semantic/entrypoint/check_entrypoint_owner_map.py`、
`tests/agent_tools/test_check_entrypoint_owner_map.py`、
`tests/agent_tools/test_point_of_use_skill_routes.py`。接続作業のsourceは
`/mnt/data/rule-routing-1331/after` に組み立てた部分コピーで、Git checkoutや
AgentCanon tool containerではありません。Markdownの正確な対象は本PRの変更した
`.md`一覧です。未実施・未検出を検証成功や対象機能の不具合に変換しません。

## Why It Matters

`skill_shim_materializer.py::build_record` が catalog・依存辞書・Skill digest を含むため、
当時の全70 adapter に影響。参照解決だけでは整合しません。既存 materializer/graph owner の
生成・readback まで draft とし、digest の手置換はしません。

## Current Understanding

GitHub での読取・公開と checkout/runtime は別経路。DNS の原因は未確定。
Python 3.13 の `ast.parse` と部分 source・合成 marker・owner stub による入口回帰17件は成功。
本番候補投影、全参照、Skill 生成、agent 読取、正規 format の検証ではありません。

## Safe Alternative and Recheck Conditions

[接続経路](../../../agents/internal-routines/github-connected-work.md) で base/head・部分検証・
残件を記録。当時は完全 checkout で materializer・graph・[formatter](../../design/formatting.md) と
入口/2回帰/生成物/docs/依存を検証する方針でした。現行では Skill 入口を Git で直接編集・配布するため、materializer は不要です。独自 CI/formatter/generator や新環境は不要。
Source、executable、runtime、head の等価性が変わった項目だけ再検証し、別 revision の
CI 結果は流用しません。後続結果は [Issue #1331](https://github.com/iwashita-nozomu/agent-canon/issues/1331)。
