# 実験の批判的レビュー手順
<!--
@dependency-start
contract policy
responsibility Documents 実験の批判的レビュー手順 for this repository.
upstream design README.md durable document index
downstream design ../design/algorithm-implementation-boundary.md algorithm boundary review reference
@dependency-end
-->

レビューは「実行したか」ではなく、**この手順と結果で、この結論まで言えるか**
を確かめます。実装差分は change reviewer、比較・プロトコル・結果は experiment
reviewer、選択された読者向け表現の確認は report reviewer が担います。
式と実装の対応は前二者が両方確認します。AI は抽出・要約を補助できますが、
数理、引用、図、結論の最終判断は人間が保持します。

## 判定軸

| 観点 | 見るもの |
| --- | --- |
| As reported | [数理と実装の境界](../design/algorithm-implementation-boundary.md) を見て、式・単位・符号・初期/境界条件・dtype・停止条件・ベースラインが実装と同じか。 |
| Runs | 実際の入口、依存とバージョン、再実行手順。新規 run が一回の呼出しで成立するか。 |
| Reliable | 中間量、解析解または独立参照、対象を押さえる試験。index・shape・dtype・単位を取り違えていないか。 |
| Reproducible | commit・branch・command・保存先・JSON/JSONL の対応。途中結果を完了や resume の正本と混同しない。 |
| Question and comparison | 問いに答える比較か。データ、件数、失敗・除外、比較条件が追え、結論が対象範囲を越えないか。 |
| Literature and equations | 先行研究、baseline と今回の解釈を分ける。核の式、記号の範囲、制約、近似と必要な導出を明記。 |
| Figures | 軸・単位・スケール・凡例・集計範囲を点検する。各主要結論に図表を割り当て、重要数値は本文か表でも確認できるか。 |

## 数値性能

性能は観測後に診断し、実験前に仮定から合否を設定しません。
問題・初期状態・停止条件・dtype・workload・cold/warm・compile cache・backend・
device・compiler をそろえて比較します。総時間だけで原因を決めず、compile/JIT、
反復数、評価・線形求解・matvec の回数とコスト、転送・同期を分離し、残差・
目的値・KKT の軌跡、受理・ステップ幅、終了状態、条件数、非有限値の記録と照合します。
同じ数値活動でないなら `computational-optimization` が原因を判断し、先に
backend を変えません。軌跡許容差は軌跡だけに適用し、条件や作業回数には流用しません。
数値活動が一致し、特定のシステム成分に正の回帰を測定したときだけ
`systems_cost_isolated` として担当に渡します。
内訳不足は `evidence_missing`、総時間だけの差は `unattributed_total`。
非数値 C++ 性能は通常の `cpp-review` で扱います。

## レビュー結果

重大度順に、箇所・根拠・影響を添えて指摘します。未確定事項と不足証拠を分け、
代替説明と次に確認することを一つ示します。根拠は十分で説明だけ弱い場合は
`report_rewrite_required`、条件を変えず証拠を補う場合は
`extra_validation_required`、case 不一致や partial 混入などで比較が成立しない場合は
`rerun_required`、閉じてよいときは `approved`。レビューの選択と分岐の正本は
[report-writing](../../agents/skills/report-writing.md)、本文の構成は
[実験レポートの書き方](experiment-report-style.md) を参照してください。

## 9. 参考文献

ローカルの入口は次です。

- [references/README.md](../../references/README.md)
- [workflow-references.md](../../agents/workflows/workflow-references.md)

### 批判的レビュー・再現性

- [Minocher et al. (2023), Implementing Code Review in the Scientific Workflow](https://doi.org/10.12688/f1000research.27137.2)
- Tiwari et al. (2021), Reproducibility in Systems Biology Modelling
- [Bartz-Beielstein et al. (2020), Benchmarking in Optimization: Best Practice and Open Issues](https://doi.org/10.48550/arXiv.2007.03488)
- [Rougier et al. (2014), Ten Simple Rules for Better Figures](https://doi.org/10.1371/journal.pcbi.1003833)
- [Nature, Guidance on Reproducibility for Papers Using Computational Tools](https://www.nature.com/articles/d41586-022-00563-z)
- [NeurIPS Paper Checklist Guidelines](https://nips.cc/public/guides/PaperChecklist)
- [Sandve et al. (2013), Ten Simple Rules for Reproducible Computational Research](https://doi.org/10.1371/journal.pcbi.1003285)
- [Wilson et al. (2017), Good Enough Practices in Scientific Computing](https://doi.org/10.1371/journal.pcbi.1005510)

### 生成AIによるレビュー・workflow 支援

- Rethinking the AI Scientist: Interactive Multi-Agent Workflows for Scientific Discovery
- Towards Scientific Discovery with Generative AI: Progress, Opportunities and Challenges
- Wu et al. (2025), Automated Literature Research and Review-Generation Method Based on Large Language Models
- OpenReviewer: A Specialized Large Language Model for Generating Critical Scientific Paper Reviews
