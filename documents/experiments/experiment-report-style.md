# 実験レポートの書き方
<!--
@dependency-start
contract reference
responsibility Documents 実験レポートの書き方 for this repository.
upstream design README.md durable document index
upstream design result-log-retention-and-visualization.md defines artifact retention
upstream design ../../agents/skills/report-writing.md numerical and runtime result presentation order
upstream design ../../agents/skills/result-visualize.md results presentation format and chart selection
@dependency-end
-->

読者が「何を比べ、何が分かり、何が未確認か」を判断できる文書にします。
実行順はログに残し、ここでは問いと根拠の順に組み直します。

## 保存先と構成

本文の正本は `experiments/<topic>/report/<run-id>.md`。実行単位の raw は
`experiments/<topic>/result/<run-id>/raw/`、compact JSON/JSONL と HTML/SVG は
同じ run の `summary/`、可視化の入口は topic の `visualization.py` に置きます。
本文から artifact manifest・summary・case 一覧・主要図を辿れるようにします。
複数 run の考察は `documents/notes/experiments/` またはテーマノートへ。
保管・公開の条件は
[結果ログと可視化の正本](result-log-retention-and-visualization.md) に従い、
生の出力を本文や Git に写しません。

| 見出し | 書くこと |
| --- | --- |
| Title / Abstract | 題名は topic と比較または結論。要旨は最後に書き、問い・方法・主要数値・結論・限界を先頭で示す。 |
| Question and Context | 問い、数式・変数・仮定、比較対象、指標、先行研究との違い。 |
| Protocol | 入力、case の範囲、対照の共通条件、乱数、停止・欠測・失敗・除外の定義。 |
| Results | 観測事実。主要指標と同じ箇所に件数、ばらつき、成功/失敗とその種別、比較範囲。数値結果を実行時間・実行状態と区別し、例外や負の結果も残す。 |
| Discussion / Limitations | 図表を根拠に問いへ答える。別解釈と未検証範囲を明示し、観測範囲を越えて一般化しない。 |
| Reproducibility Record | commit、実行コマンド、環境、入力と設定、結果の所在。 |
| AI Assistance | 使用した場合に役割、確認した人間の判断、未検証箇所。 |
| Artifacts and Carry-Over / Critical Review | manifest 等へのリンク、次回へ持ち越す判断、選択したレビューの結論と残る検証。 |

## 図表と sweep

[図表の選び方](../../agents/skills/result-visualize.md#chart-families) に従い、
本文の各主要主張を根拠図表につなぎます。図表は本文順に番号を振り、軸・単位・
集計範囲・線形/対数を示し、caption 単体で比較条件、見る場所、主要結果と例外が
分かるようにします。差は線形、桁差や比率は理由があるときだけ対数。0 や負値の
扱いは明記し、正確な数字が必要なら表を併用します。
次元・level・problem size のような難度軸は原則連続した整数で測り、破綻点や
非単調性を飛ばしません。予備探索や費用制約で粗い sweep を使うなら、その理由と
結論の範囲を Protocol に書きます。

独立した report review を選択した場合は、
[report-writing](../../agents/skills/report-writing.md) の判定まで draft とし、
[批判的レビュー](experiment-critical-review.md) で根拠を点検します。
選択していない run に独立レビューを追加しません。

## 6. 参考にしたソース

以下を参考にしました。repo 固有の `IMRaD+` 構成や `carry-over` 節は、これらをこの repo に合わせて再構成したものです。

ローカルの入口は次です。

- [references/README.md](../../references/README.md)
- [workflow-references.md](../../agents/workflows/workflow-references.md)

- George Mason University Writing Center, [Writing an IMRaD Report](https://www.stat.cmu.edu/~brian/valerie/617-2022/week01/imrad%20advice/Writing_an_IMRAD_report.pdf)
- George Mason University Writing Center, [Scientific (IMRaD) Research Reports — Results and Discussion Section](https://writingcenter.gmu.edu/writing-resources/imrad/imrad-results-discussion)
- Mississippi University for Women, [Writing Style for Research Reports](https://www.muw.edu/scimath/writing/reports/)
- PLOS, [How to Write Discussions and Conclusions](https://plos.org/resource/how-to-write-conclusions/)
- [Nature, Guidance on Reproducibility for Papers Using Computational Tools](https://www.nature.com/articles/d41586-022-00563-z)
- [Rougier et al., Ten Simple Rules for Better Figures](https://doi.org/10.1371/journal.pcbi.1003833)
- [NeurIPS, Paper Checklist Guidelines](https://nips.cc/public/guides/PaperChecklist)
- Tiwari et al., Reproducibility in Systems Biology Modelling
- EQUATOR Network, [Reporting guidelines and journals: fact & fiction](https://www.equator-network.org/toolkits/using-guidelines-in-journals/reporting-guidelines-and-journals-fact-fiction/)
