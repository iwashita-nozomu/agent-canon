<!--
@dependency-start
contract reference
responsibility Documents の索引と正本境界。
upstream design ./rule/README.md filename、配置、分割規約。
upstream design ./design/README.md target state と実装境界。
upstream design ./runtime/bootstrap-runtime.md shared bootstrap runtime policy。
downstream design ./parent-repository/README.md parent repository structure and projection boundary。
downstream implementation ../tools/runtime/dispatch/agent-canon/src/structured_analysis.rs document inventory。
@dependency-end
-->

# documents/

[documents/README.md](README.md) は、この directory の唯一の直下ファイルであり、文書の入口です。
個別文書は責務 directory に置き、直下へ戻しません。各 directory の README が、その
配下の役割、構造、読者入口を所有します。

## Directory Map

| Directory | 役割 |
| --- | --- |
| [agent-canon/](./agent-canon/) | AgentCanon source、branch、remote、source PR、archive ownership |
| [codex/](./codex/) | Codex 設定、エージェント運用、skill、prompt 評価 |
| [contracts/](./contracts/) | 親レポの bootstrap、host、remote、devcontainer、license 契約 |
| [conventions/](./conventions/) | 言語、レビュー、logging、OOP、docstring の共通規約 |
| [design/](./design/) | 数理・API・依存・build・tooling の設計境界 |
| [experiments/](./experiments/) | 実験、GPU admission、ExperimentRunner、結果保持 |
| [notes/](./notes/) | cross-run insight、experiment/research summary、branch/worktree/failure の補助記録 |
| [operations/](./operations/) | branch、checklist、troubleshooting、legacy cleanup |
| [parent-repository/](./parent-repository/) | parent repository structure と current redirect |
| [parent-repository-audit/](./parent-repository-audit/) | 親 repository の責務別 audit unit と監査資料 |
| [prose-reasoning-graph/](./prose-reasoning-graph/) | 文書推論グラフのDSLと分析 |
| [rule/](./rule/) | 文書配置、命名、依存変更の抽象規約 |
| [runtime/](./runtime/) | bootstrap runtime、profile、log archive の契約 |
| [structure/](./structure/) | repository structure の機械可読契約 |
| [structured-analysis/](./structured-analysis/) | 構造化文書・依存・DB分析 |
| [tools/](./tools/) | 文書・依存・証明・可視化toolの読者向け説明 |

各 directory の詳細は、その directory の README を読みます。root index は内容を
再掲せず、正本と読者経路だけを示します。
契約や設定の生成テンプレートは repository 直下の [templates/](../templates/) にあり、
`documents/templates/` には置きません。

## 所有権

- AgentCanon の共有文書は、この source tree の責任 directory が正本です。
- template / derived repo の active contract は、親レポの `documents/` が所有します。
- 実験結果とログは[結果の保存規約](./experiments/result-log-retention-and-visualization.md#retention-rules)に従い、文書正本の代替にしません。
- 文書の追加・分割・移動・削除では、[参照と到達性](./rule/directory-structure.md#参照と到達性)
  に従って入口と直接の参照元を更新します。直下に互換Symlinkやchecked copyを残しません。

構造は `repo-structure-contract` で確認します。
