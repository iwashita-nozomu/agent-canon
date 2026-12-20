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

AgentCanonが管理する外部スキルは、対象のホストCodexの `CODEX_HOME` を選び、
ソース版Bootstrapで取得・リンクします。明示実行時のみ配布元の既定ブランチの最新を取り、
再実行で更新します。通常の起動では通信しません。別経路の同名スキルや編集済みの取得元は上書きしません。

```bash
bash bootstrap.sh --control-parent-root "$HOME" codex external-skills <provider>
```

| `<provider>` | 配布元・登録対象 |
| --- | --- |
| `lean`（既存の `codex lean-skills` でも可） | [Lean公式](https://github.com/leanprover/skills)。証明。セットアップも必要なら `--with-setup` |
| `imozuru` | [MaryCache/imozuru](https://github.com/MaryCache/imozuru)。`imozuru` と `imogui` |
| `yomiyasu` | [nanaism/yomiyasu](https://github.com/nanaism/yomiyasu)。明示された日本語推敲 |
| `nature-figure` | [Nature Skills](https://github.com/Yuan1z0825/nature-skills/tree/main/skills/nature-figure)。論文向けの図・組図・投稿前確認。必要な共有参照 `nature-shared` もリンクする |
| `officecli` | [iOfficeAI/OfficeCLI](https://github.com/iOfficeAI/OfficeCLI/tree/main/skills/officecli)。Skillのみ。CLI本体は下記の既存経路 |
| `mcp-builder`、`frontend-design`、`webapp-testing`、`theme-factory` | [Anthropic公式の例示スキル](https://github.com/anthropics/skills/tree/main/skills)から指定した一つ |

導入処理がリンクを確認し、登録名と取得したリビジョンを出力します。
内蔵スキルは再導入せず、Google Drive、Sites、Visualize、Notionなどのプラグインは
各ホストの導入・認可経路を使います。Nessaは登録済みの場合だけ利用します。
Spec Kitはユーザーが選んだプロジェクトで[上流のCodex統合](https://github.github.com/spec-kit/integrations/codex.html)
を使用します。ここにない任意の外部候補は、配布元の手順を確認し、導入は別途明示された場合だけ行います。

### OfficeCLI

[共有環境](agent-canon-bootstrap.md#command-shape)の `tool run --root <project-root> officecli -- <args>` を使います。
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
