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

本文の正本は `experiments/<topic>/report/<run-id>.md` またはプロジェクトが既に定めた `experiments/report/<run-id>.md`。同じ報告を両方に置きません。実行単位の raw は
`experiments/<topic>/result/<run-id>/raw/`、compact JSON/JSONL と HTML/SVG は
同じ run の `summary/`、可視化の入口は topic の `visualization.py` に置きます。
本文から artifact manifest・summary・case 一覧・主要図を辿れるようにします。
採用する複数 run の比較は既存報告に統合します。短い試行は会話・PR に留め、長期に再利用する独立した知見だけ [記録の選択](../operations/notes-lifecycle.md) に従います。
保管・公開の条件は
[結果ログと可視化の正本](result-log-retention-and-visualization.md) に従い、
生の出力を本文や Git に写しません。

| 見出し | 書くこと |
| --- | --- |
| Title / Abstract | 題名は topic と比較または結論。要旨は最後に書き、問い・方法・主要数値・結論・限界を先頭で示す。 |
| Question and Context | 問い、数式・変数・仮定、[モデルと方法](../../agents/skills/report-writing.md#method-and-data)、比較対象、指標、先行研究との違い。 |
| Protocol | [データと学習・評価条件](../../agents/skills/report-writing.md#method-and-data)、case の範囲、対照の共通条件、乱数、停止・欠測・失敗・除外の定義。 |
| Results | 観測事実。主要指標と同じ箇所に件数、ばらつき、成功/失敗とその種別、比較範囲。数値結果を実行時間・実行状態と区別し、例外や負の結果も残す。 |
| Discussion / Limitations | 図表を根拠に問いへ答える。別解釈と未検証範囲を明示し、観測範囲を越えて一般化しない。 |
| Reproducibility Record | commit、実行コマンド、環境、入力と設定、結果の所在。 |
| AI Assistance | 使用した場合に役割、確認した人間の判断、未検証箇所。 |
| Artifacts and Carry-Over / Critical Review | manifest 等へのリンク、次回へ持ち越す判断、選択したレビューの結論と残る検証。 |

## 図表と sweep

[図表規約](../../agents/skills/result-visualize.md#chart-families) に従い、主要主張を番号付き
図表へつなぎます。caption に軸、単位、範囲、尺度、比較条件、読みどころと例外。差は線形、
対数は理由とゼロ/負値の扱いを示し、正確な数値には表も使います。難度軸は原則連続整数、
粗く測るなら理由と結論範囲を Protocol へ。

独立レビューを選んだ run だけ [批判的レビュー](experiment-critical-review.md) を行い、
[報告スキル](../../agents/skills/report-writing.md) の判定まで draft とします。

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
