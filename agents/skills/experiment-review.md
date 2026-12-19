# experiment-review
<!--
@dependency-start
contract skill
responsibility Documents experiment-review for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design experiment-lifecycle.md experiment lifecycle workflow
upstream design research-workflow.md research claim and comparison boundary
upstream design report-writing.md numerical and runtime result presentation order
upstream design ../../documents/experiments/experiment-critical-review.md critical evidence review
@dependency-end
-->

## Purpose

既存の実験結果を比較するときは比較条件、実行証拠、claim の範囲を確認します。topic や
runner 自体が対象なら、選択された runner の entrypoint、環境所有、artifact と renderer の
契約も確認します。

## Use When

- 既存結果の比較条件、実行証拠、結果からの claim を review する
- `experiments/<topic>/run.py`、`config.yaml`、`visualization.py`、README など runner/topic 実装を review する
- managed runner route と topic runner の責務、実験結果 artifact と renderer の整合を確認する
- 選択した実装が GPU/JAX を使う場合に、その環境所有や worker 並列度を確認する

## Review Procedure

採否を問われたら、依頼と仕様が要求する観測を先に確定します。試験が追加で測れる項目を
採否に含めるには、採用条件側の根拠が要ります。対象や時点が省略され、解釈により
結論が変わるときは、既存の証拠と質問を返します。追加実行は条件の確定後に
[experiment-lifecycle](experiment-lifecycle.md#method) で選びます。

既存結果のレビューでは、保存済みの比較条件、実行証拠、claim を照合します。既存の
evidence で判断できる場合、run の再実行やファイル作成を求めません。CMake 等の native
runner ではその project の既存 build、command、log、結果を読み、managed Python の成果物を
要求しません。

runner/topic 実装が対象の場合は、該当する runner の通常入口と設定・artifact 契約を確認します。
AgentCanon managed Python topic が対象の場合は、以下の手順で既存の保証を確認します。

1. `experiments/registry.toml` の registered command が managed runner から topic の
   `run.py` を呼ぶことを確認する。README の標準入口は次の形です。
   `tools/bin/agent-canon run-managed-experiment --topic <topic> --variant <variant> --skip-report-init -- python3 experiments/<topic>/run.py`
2. runner が作る run directory と `EXPERIMENT_RUN_DIR`、topic config、raw/summary artifact の
   境界を確認する。`visualization.py` は reader/renderer であり、launcher や config 正本ではない。
3. topic が GPU/JAX を使う場合、topic code/config に GPU visibility、JAX platform、allocator、
   preallocation、単一 GPU 固定、serial throttle がないことを確認する。child process があれば
   caller environment を継承することも見る。
4. 実験結果を比較するときは、比較対象・case set・denominator・failure pattern・baseline を揃え、correctness、stability、
   performance、解釈、limitation を分けて結果を読む。
   数値計算のreportは [Numerical and runtime results](report-writing.md#numerical-and-runtime-results)
   に沿って数値結果を先に示し、実行時の結果とのrun/case対応と数値結果の欠落を明記しているか確認する。

## Evidence Review

数値が改善していても、次の境界が崩れていれば claim を受理しません。

- 比較対象と case set が一致し、failure を都合よく除外していない
- 平均だけでなく、case 数、success rate、failure kind、代表値、ばらつき、baseline 差分が
  claim の強さに見合っている
- 実験 code が equation、assumptions、parameter、method contract と一致している
- correctness、numerical stability、performance、failure pattern を別々に解釈している
- 改善指標の裏で悪化した指標、case mix、failure-onset、environment noise を見落としていない
- figure / table の軸、単位、scale、denominator、missingness、baseline が読み取れ、計算式と
  source artifact に辿れる
- 観測事実、支持された解釈、推測、missing evidence、overclaim risk、limitation を分けている
- toy-only、単一 difficulty 帯、baseline 未比較から scalability、superiority、広い theorem
  を主張していない

実験コードの削除や数理的な誤りを確認したら、影響する run と集計・図表・報告の主張を確認し、
[実験コードと結果の削除規約](../../documents/experiments/result-log-retention-and-visualization.md#withdraw-experiment-code-and-results)
を適用します。

正式な report をレビューする場合は、`report-writing` が選んだ本文構成と
[documents/experiments/experiment-report-style.md](../../documents/experiments/experiment-report-style.md) を参照します。ここでは reader-facing
文章を再作成せず、結果と claim の対応だけを判定します。

## Static Search

managed Python topic の実装・環境レビューを選んだ場合だけ、確認済みの対象 topic と関連パスを検索します。
既存結果の比較だけなら、この検索は実行しません。

```bash
git grep -n -E "ExperimentRunner|EXPERIMENT_RUN_DIR|JAX_|XLA_|CUDA_VISIBLE|PREALLOC|prealloc|gpu_max_slots|max_workers|subprocess|ProcessPool|multiprocessing|env=" -- \
  "experiments/${topic}" experiments/registry.toml tools/experiments
```

終了コード 1 は、対象パスが実在し検索できた場合に限り、該当する文字列がなかったことを示します。
対象パスが確認できない場合や Git が失敗した場合は、検索範囲やエラーを確認し、未確認として扱います。
文字列が見つからなくても、実装に問題がないことまでは確定しません。

## Findings

- `fix now`: managed runner の inner command が topic `run.py` を呼ばない、
  topic-side environment hard-code、child subprocess environment reset、
  missing registry command、artifact path outside run dir.
- `follow-up`: README / visualization.py renderer explanation gap, optional artifact schema gap,
  weak visualization coverage.
- `no findings`: 残る未確認 surface と formal run を意図的に省略したか、claim が観測範囲に
  限定されているかを記録する。
