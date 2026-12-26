# dependency-analysis

<!--
@dependency-start
contract skill
responsibility Documents dependency-analysis for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design ../canonical/CODEX_WORKFLOW.md defines workflow gate usage
upstream design ./catalog.yaml registers this public skill
@dependency-end
-->

## Method

指定の入口で実際の入力・状態・出力と期待挙動を比較します。利用側と正常経路の違いから原因を分け、担当の式、分岐、欠落した操作を突き止めます。説明できない症状や成果が残れば前提を見直し、修正後は元の入口で確認します。

必要時は通常入口で再現します。複数条件を依頼された場合は一回のシェル呼出しにまとめ、各終了コードをその場で取得して（`rc=0; command || rc=$?`）条件と出力し、後続条件も確認します。

## Conditional evidence routes

- Use `git diff --name-status -M` to trace both sides of a rename. Search hits
  identify candidates. Confirm behavior in definitions and callers, using
  [project navigation](../../documents/tools/scip_index.md) for unresolved links.
- For declared dependencies, use the [manifest rules](../../documents/design/dependency-manifest-design.md)
  and `tools/analysis/dependencies/run_repo_dependency_review.sh` when expanding
  the graph. Use `--fail-missing` where manifests are required.

## Guided debugging

利用者が一件ずつ進めるよう指定した場合は、[診断結果](../../documents/design/runtime-debugging.md#tool-selection)からその問題の原因と修正方針を編集前に伝えます。合意した挙動を確認し、指定された区切りを守って残りへ進みます。

## Conditional cross-module resolution

Follow API and build dependencies to affected consumers. Distinguish their
execution order from the order of repository pin updates.

## Interpretation

観測した入力・担当処理・影響を結びます。検索や部分インデックスだけでは到達は未確認。引用するファイルと行を現在の版で確認します。

## Conditional review

Use [change-review](change-review.md) for findings on the resulting diff.
