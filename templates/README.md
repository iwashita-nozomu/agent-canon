<!--
@dependency-start
contract reference
responsibility Indexes AgentCanon-owned template sources and the one-way static consumer export boundary.
upstream design ../documents/contracts/static-seed-export.md static seed allowlist, provenance, and exclusion contract
upstream design ../documents/rule/README.md document filename, placement, and language rules
upstream design ../documents/conventions/DOCSTRING_GUIDE.md semantic Docstring clauses and projection traces
downstream implementation ./agents/README.md reusable agent artifact template source
downstream implementation ./documents/README.md reader-facing document template source
downstream implementation ./code/README.md materializable code and Docstring template source
downstream implementation ./experiments/_template/run.py runnable experiment scaffold source
downstream design ./experiments/_cpp_template/README.md describes the C++ experiment package
downstream implementation ../tools/runtime/dispatch/agent-canon/src/template_bundle.rs produces the exact default-consumer seed
downstream implementation ../tools/runtime/dispatch/agent-canon/src/code_template_rendering.rs renders AgentCanon-internal code templates through the native CLI
@dependency-end
-->

# Centralized Templates

このディレクトリがテンプレートの正本です。配布先は AgentCanon を参照せず、
[静的シードの契約](../documents/contracts/static-seed-export.md)で受け取った通常ファイルを所有します。

## Reader Map

管理者は下表から対象の正本を選びます。利用側は配布済みファイルだけを読み、
稼働時に AgentCanon を利用する場合は別途 opt-in します。

## Source-view index

Profile path ownership is defined by
`documents/contracts/template-bundle-manifest.toml`. The exporter writes only
to a fresh external directory and records the source commit and bundle digest.

| Source view | Responsibility | Materialization rule |
| --- | --- | --- |
| [templates/agents/](agents/README.md) | 選択した調査・報告・レビューの様式 | 必要な欄だけ再利用する |
| [templates/documents/](documents/README.md) | README、design、experiment、host、remote execution、GitHub source | standalone AgentCanon target と source を同時に更新する |
| [templates/code/](code/README.md) | parse-valid module/class/function と Docstring の materializable source | source-owned renderer が destination owner へ materialize する |
| [templates/experiments/_template/](experiments/_template/README.md) | 既存Python experiment scaffold の frozen source | selected Python topic が新規 topic へ copy する |
| [templates/experiments/_cpp_template/](experiments/_cpp_template/README.md) | profile-selected C++-first experiment package | selected C++ topic がCMake profileに応じたfilesをcopyする |
| `templates/agents/_partials/` | reader map、review contract、finding/decision の再利用部品 | 自動展開を要求しない |

## Default Consumer Export Boundary

配布対象・最小 provenance・除外対象は[静的シードの契約](../documents/contracts/static-seed-export.md#出力)を参照します。
配布先の初期化・CI・実行中に再生成、上流探索、同期は行いません。

## Experiment Copy Boundary

[新規トピックの作成](../documents/design/experiment-topic-template.md#materialization)に従い、選んだ profile だけをコピーします。
コピー先は AgentCanon のソース・実行環境・ネットワークに依存しません。数値処理、起動、描画、任意の複数ケースの境界は
[モジュール責務](../documents/design/experiment-topic-template.md#module-responsibility)を参照します。

## Consumer Migration Packet

[静的シードの導入・検証](../documents/contracts/static-seed-export.md#source-free-consumer-validation)を使用し、
既存の project config・実験・テスト・Docker/CI は保持します。親の AGENTS.md 合成は別工程です。
[ROOT_AGENTS.md](../ROOT_AGENTS.md) と consumer 固有文書から通常ファイルを生成し、
checkout・symlink・vendor・submodule・単数形 AGENT.md を追加しません。

## Docstring Projection

[Docstring の正本](../documents/conventions/DOCSTRING_GUIDE.md)に従い、型・署名・固定欄を複写しません。
`documents/semantic-responsibility-contract.template.toml` は空の様式です。実値は作業固有の設計資料から参照します。

## Required Document and Artifact Fields

必要な証拠・読者・責務だけを、[成果物の配置](../agents/canonical/ARTIFACT_PLACEMENT.md)と
選んだテンプレートに従って記録します。既定の Markdown 整形後は同じソースを読み戻します。
リポジトリ固有のパス・GPU・APIを一般例に固定しません。
