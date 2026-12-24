# Shared Skill Canon

<!--
@dependency-start
contract skill
responsibility Indexes public skills and owns AgentCanon-specific skill maintenance.
upstream design ../../documents/design/responsibility-rationale.md skill procedure derivation contract
upstream design ./catalog.yaml enumerates public skill families
upstream design ./skill-dependencies.yaml owns the typed public-skill dependency dictionary
upstream design ../../documents/design/responsibility-cleanup.md skill maintenance delegation rationale
downstream design ../canonical/CODEX_WORKFLOW.md consumes the shared skill canon during task routing
upstream design code-visualization.md visualization selection and native renderer delegation
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs validates public skill routing
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_dependency_graph.rs validates the dependency dictionary and generates its graph projections
@dependency-end
-->

## Reader Map

依頼全体に必要な能力を[判断手順](agent-orchestration.md#decision-order)で選び、
該当するスキルと実際の対象を読みます。手順と根拠は担当スキルにまとめ、
他のスキルからは必要な節にリンクします。

## Skill Visibility Naming

公開スキルはハイフン区切りの名前を使います。内部アダプターは先頭に
`_` を付けます。個別のレビュー観点と補助手順は
[内部ルーチン](../internal-routines/README.md)に置きます。
ファイルの解決は[Skill Paths](../canonical/skills.md#skill-paths)に従います。

## Public Skill Surface

[`catalog.yaml`](catalog.yaml) が公開名、目的、正本、検出用の入口と選択条件を、
[`skill-dependencies.yaml`](skill-dependencies.yaml) が依存と実行順を定義します。
[task-routing](task-routing.md) で選択結果を読みます。

## Official System Skill Delegation

一般的な作成は `$skill-creator`、個別の外部導入は `$skill-installer`、
OpenAI製品の案内は `$openai-docs`、画像は `$imagegen` が担当します。
各プロバイダーが操作と権限を管理し、依頼元が結果を確認します。

<a id="installed-external-skill-handoffs"></a>

## Task Skill Sets

| 依頼 | 主な担当と連携先 |
| --- | --- |
| 実装と修正 | [実装](codex-task-workflow.md)、[レビュー](change-review.md)。委譲時は[引き継ぎ](subagent-bootstrap.md) |
| MCP・プラグイン | 利用可能な `$mcp-builder`、`$plugin-creator` |
| UI・Web | `$frontend-design`、`$webapp-testing`、ホスティングは `$sites:sites` |
| 文書 | [構成](structure-planning.md)、[説明文](long-form-writing.md)、[報告](report-writing.md)、[論文](paper-writing.md)。明示された日本語推敲は `$yomiyasu:yomiyasu` |
| Google 文書 | `$google-drive:google-drive` から `$google-drive:google-docs` または既存資料の `$google-drive:google-slides` へ |
| プレゼン | [slides](slides.md)、テーマ指定は `$theme-factory` |
| 文献 | [原典と主張の確認](literature-survey.md)、引用をたどる探索は `$imozuru` |
| 仕様から実装 | [Spec Kit](agent-orchestration.md#optional-spec-kit-feature-route) を選択した場合は既存の仕様・計画・タスクを参照 |
| 可視化 | [構造とフロー](code-visualization.md)、[測定結果](result-visualize.md)、Nessa は `$nessa-docs`、会話内の探索は `$visualize:visualize` |

## External Skill Installation And Updates

通常のBootstrapの `install` / `update` で、登録済みの外部スキルを
対象のホストCodex（`CODEX_HOME`、未設定時は `$HOME/.codex`）にすべて導入・更新します。
個別指定は不要です。別経路の同名スキルや編集済みの取得元を上書きせず、
上流のスクリプトや追加依存は実行・インストールしません。

| 配布元 | 登録対象 |
| --- | --- |
| [Lean公式](https://github.com/leanprover/skills) | `lean-proof`、`lean-setup` |
| [MaryCache/imozuru](https://github.com/MaryCache/imozuru) | `imozuru`、`imogui` |
| [nanaism/yomiyasu](https://github.com/nanaism/yomiyasu) | `yomiyasu` |
| [Nature Skills](https://github.com/Yuan1z0825/nature-skills) | `nature-figure`、`nature-shared` |
| [Research Scholar Agent Skills](https://github.com/Yash-Kavaiya/research-scholar-agent-skills) | 上流の全スキル |
| [iOfficeAI/OfficeCLI](https://github.com/iOfficeAI/OfficeCLI) | `officecli`（CLI本体は下記） |
| [Anthropic Skills](https://github.com/anthropics/skills) | `mcp-builder`、`frontend-design`、`webapp-testing`、`theme-factory` |

導入処理がリンクを確認し、登録名と取得したリビジョンを出力します。
内蔵スキルは再導入せず、Google Drive、Sites、Visualize、Notionなどのプラグインは
各ホストの導入・認可経路を使います。Nessaは登録済みの場合だけ利用します。
Spec Kitはユーザーが選んだプロジェクトで[上流のCodex統合](https://github.github.com/spec-kit/integrations/codex.html)
を使用します。登録外の候補は配布元の手順に従います。

### OfficeCLI

導入済みの `officecli <args>` を直接使います。
専門機能は `officecli load_skill`、コメントの読取は [slides](slides.md#powerpoint-comments) を参照します。

## Updating Skills

### Improvement cycle

変更前に実際の作業や出力から問題を特定します。各節がどの判断や保証を支えるか、
他の担当が同じ内容を持つかを確認し、重複する説明と根拠の薄い制約を整理します。
[手順の根拠](../../documents/design/responsibility-rationale.md#skill-procedure-derivation)
は判断の分かれる箇所に残します。

変更した正本と参照元を照合し、登録情報を変更したときは
[配布用ファイル](../../README.md#source-and-artifact-boundary)を再生成します。
スキルの検査は Markdown の整形に限ります。
