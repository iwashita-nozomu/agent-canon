<!--
@dependency-start
contract policy
responsibility Documents ベンチマーク方針 for this repository.
upstream design ../README.md convention index
@dependency-end
-->

# ベンチマーク方針

この章は、このリポジトリで行う短時間の性能計測を対象にします。
研究目的、定式化、比較対象、記録方法の正本は [agents/skills/research-workflow.md](../../../agents/skills/research-workflow.md) を参照します。

## 規約

### 1. 位置づけ

benchmark は単一環境で再現できる短い前後比較・scale・退行検知。多数条件、逐次 JSONL、失敗分類は experiment。

### 2. 配置

短時間の一度限りの計測は既存コマンドや一時領域で行います。繰り返し使う benchmark のみ既存 `experiments/<topic>/{benchmarks/,benchmark_*.py}` または `experiments/<area>/<topic>/benchmarks/` に置きます。複数 topic の実需要なしに `python/benchmark/` を新設せず、process/GPU scheduling は既存外部 runner が担当。

### 3. 実装スタイル

`benchmark_*.py` / `run_*_benchmark*.py` は比較対象・問い・metric を既存の依頼・設定・コードで明確にし、timestamp、対象、条件、計測値、単位を JSON serializable な dict で返します。JAX warmup/compile を含むか明記し、異常を握り潰さず早く失敗させます。

### 4. 中断

timeout 回復・partial 保存は必須でなく、停止後は同じ出力に継ぎ足さず fresh run。

### 5. 出力

短い計測は結果と判断を会話・PRで伝えます。採用する正式比較は既存報告にまとめ、生の繰返し結果は必要時に外部保管します。個別のメモや JSON ファイルは要求しません。

### 更新手順

変更時は [配置](30_experiment_directory_structure.md) と [実験運用](../coding-conventions-experiments.md) の該当境界を合わせます。
