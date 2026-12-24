<!--
@dependency-start
contract policy
responsibility Documents 実験運用規約 for this repository.
upstream design README.md durable document index
upstream design ../runtime/runtime-profiles-and-check-matrix.md experiment profile and validation route
@dependency-end
-->

# 実験運用規約

[固定実験テンプレート](../design/experiment-topic-template.md) を使い、研究目的・設定・実行・出力を topic に置きます。研究上の判断は [研究ワークフロー](../../agents/skills/research-workflow.md)、実行の方針は [実験 lifecycle](../../agents/skills/experiment-lifecycle.md) を参照します。

実行はプロジェクトの Make/Compose、CMake、既存ジョブスケジューラが所有します。AgentCanon を実行入口に置かず、独自の GPU 割当や実行の多重化を追加しません。[実験識別・移行](../experiments/experiment-registry.md) を参照してください。

設定の正本、実コマンド、ソース revision、必要な環境と exit status を run と対応付けます。生の結果は Git に含めず、`result/<run-id>/raw/` と compact summary の役割を分けます。report は Results と Discussion を分け、研究上の解釈を記録します。
