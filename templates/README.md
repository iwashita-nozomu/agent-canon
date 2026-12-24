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
@dependency-end
-->

# Centralized Templates

ここは AgentCanon の template 正本です。配布先は
[Static Seed Export Contract](../documents/contracts/static-seed-export.md) に従う regular file を直接所有し、
AgentCanon の source や runtime を参照しません。

## Reader Map

保守担当は下表から正本を選び、配布先の担当は確定した source commit の one-way export をレビューします。
live integration は別の opt-in 契約です。

## Source-view index

Profile path ownership is defined by
`documents/contracts/template-bundle-manifest.toml`. The exporter writes only
to a fresh external directory and records the source commit and bundle digest.

| Source view | Responsibility | Materialization rule |
| --- | --- | --- |
| [templates/agents/](agents/README.md) | 選択した調査・報告・レビューの様式 | 必要な欄だけ再利用する |
| [templates/documents/](documents/README.md) | README、design、experiment、host、remote execution、GitHub source | standalone AgentCanon target と source を同時に更新する |
| [templates/code/](code/README.md) | parse-valid module/class/function と Docstring の materializable source | 確定した Git コミットから取得する |
| [templates/experiments/_template/](experiments/_template/README.md) | 既存Python experiment scaffold の frozen source | selected Python topic が新規 topic へ copy する |
| [templates/experiments/_cpp_template/](experiments/_cpp_template/README.md) | profile-selected C++-first experiment package | selected C++ topic がCMake profileに応じたfilesをcopyする |
| `templates/agents/_partials/` | reader map、review contract、finding/decision の再利用部品 | 必要なときだけ展開する |

## Default Consumer Export Boundary

[静的 seed の allowlist と禁止事項](../documents/contracts/static-seed-export.md) が配布範囲の正本です。
現在の seed は `.codex/config.toml` と `.codex/agents/<role>.toml`、最小 provenance の
`agent-canon-static-seed.json` のみです。配布先の bootstrap・CI・runtime は取り込んだ regular file を読み、
再生成や上流探索はしません。

## Experiment Copy Boundary

[新規 topic の作成](../documents/design/experiment-topic-template.md#materialization) に従い、選択した言語の
固定 package をコピーします。生成後は AgentCanon の source・runtime・network に依存しません。
数値処理、起動、描画、複数 case の責務は [module responsibility](../documents/design/experiment-topic-template.md#module-responsibility) に従います。

## Consumer Migration Packet

[静的 seed の取り込み境界](../documents/contracts/static-seed-export.md#consumer-取り込み境界) と
[source-free 検証](../documents/contracts/static-seed-export.md#source-free-consumer-validation) に従い、
既存 project の設定、topic、テスト、Docker/CI を保持し、旧 source checkout・runtime projection・同期状態を撤去します。
親の AGENTS.md は [ROOT_AGENTS.md](../ROOT_AGENTS.md) と固有文書を合成した regular file とし、
checkout、symlink、vendor、submodule、単数形 AGENT.md を追加しません。

## Docstring Projection

Template Docstring の semantic owner は
[Docstring Semantic Contract](../documents/conventions/DOCSTRING_GUIDE.md) です。各 source consumer は
responsibility region と selected semantic delta だけを記録し、固定 section や signature、type、
namespace、field の事実を繰り返しません。

`templates/documents/semantic-responsibility-contract.template.toml` は空の instance shape を提供します。
値を埋めた semantic responsibility contract は run-local artifact として active design packet から参照し、
template source へ戻しません。

## Required Document and Artifact Fields

各 template の利用者は、必要性を判断できる最小の field を埋めます。reader map は文書の冒頭に置き、
設計・実装・review・experiment・PR の選択がある場合は次を相互参照します。

- owner / responsibility と OOP/type boundary
- design-to-implementation trace と dependency / side-effect map
- tests より前の algorithm contract
- necessary-and-sufficient oracle/test boundary
- failure-cause classification、accepted failure、conflict intent
- 複数の viable alternatives と独立 reviewer / selection evidence
- Markdown/math/Mermaid formatter、post-format readback、targeted validation
- artifact retention、再構築、lifecycle cleanup owner

Markdown の整形・リンク・数式・Mermaid は [既存の標準ツール](../documents/design/formatting.md#markdown-execution) を使い、formatter
後は同じ source path を read back します。examples は適応可能な placeholder にし、単一 repository の
path、GPU 番号、serial throttle、固有 API を template の意味として固定しません。
