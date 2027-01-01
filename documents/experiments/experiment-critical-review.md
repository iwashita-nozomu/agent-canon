# 実験の批判的レビュー手順
<!--
@dependency-start
contract policy
responsibility Documents 実験の批判的レビュー手順 for this repository.
upstream design README.md durable document index
downstream design ../design/algorithm-implementation-boundary.md algorithm boundary review reference
@dependency-end
-->

研究の問いに対して結論を変えうる点を見ます。[実装と式の対応](../design/algorithm-implementation-boundary.md)を実行結果と照合し、
主張が成り立つ範囲を示します。

## 数値性能

数値上の違いはまず計算内容から説明します。実行環境に原因を求めるときは、同じ仕事をした記録の中で差が生じた箇所を示します。
総時間から分かるのは全体の差です。

## レビュー結果

[見直した判断](../../agents/internal-routines/experiment-change-loop.md)を[実験レポート](experiment-report-style.md)に反映します。
[誤りに依存する結果](result-log-retention-and-visualization.md#withdraw-experiment-code-and-results)は取り下げます。

## 参考文献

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
