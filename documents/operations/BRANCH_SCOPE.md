<!--
@dependency-start
contract workflow
responsibility Documents AgentCanon branch scope, commit scope, and publication decisions.
upstream design README.md durable document index
upstream design ../../agents/canonical/CODEX_COMPLETION.md selected completion route
upstream design ../rule/repository-topic-clone.md standard Git checkout operations
upstream design ../rule/dependency-module-changes.md dependency source and consumer adoption
downstream design ../../agents/canonical/CODEX_WORKFLOW.md consumes commit correctness closeout contract
downstream design ../../agents/skills/agent-canon-update.md consumes branch and publication scope
downstream design ../../agents/skills/pr-processing.md exposes PR merge scope review
@dependency-end
-->

# Branch Scope と Git ワークフロー

作業の目的と範囲は会話または Issue を基準にします。
Issue の修正には、最新の `main` を起点とする新しいブランチか、関連する作業中のブランチを使います。
ブランチ名に Issue 番号を含め、着手時と PR 公開前に最新の `main` を取り込みます。

## Git 状態の保全と整合性

対象のブランチと差分を確認し、利用者や他の作業の変更、由来が不明な作業を保護します。
削除と更新が競合した場合は削除を維持し、必要な修正を移行先に反映します。

## 公開

変更理由ごとにコミットし、一つの目的に必要な変更を一つの [PR](../../agents/skills/pr-processing.md) にまとめます。
独立して採否を決められる変更や、[別リポジトリの依存更新](../rule/dependency-module-changes.md)は分けます。
競合の解消で結果に影響があれば、該当する動作を確認します。

### Experiment topic branch scope

実験ブランチの起点、研究の目的、そこから変えた内容を明らかにします。
完了時は[論文形式のレポート](../../agents/skills/report-writing.md)を実行したコードと[結果の保存先](../experiments/result-log-retention-and-visualization.md)に結び付けます。

## 片付け

[標準 Git の操作](../rule/repository-topic-clone.md#クリーンアップ)で、必要な変更と結果を保存した作業場所を整理します。
