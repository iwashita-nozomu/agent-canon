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

[判断手順](agent-orchestration.md#decision-order)で担当を選び、正本と対象に進みます。他のスキルは必要な節だけを参照します。

## Skill Visibility Naming

公開名はハイフン区切り、内部アダプターは `_` 始まり。個別レビューと補助手順は[内部ルーチン](../internal-routines/README.md)、名前解決は[Skill Paths](../canonical/skills.md#skill-paths)。

## Public Skill Surface

公開・検出・選択の正本は [`catalog.yaml`](catalog.yaml)、依存と実行順は [`skill-dependencies.yaml`](skill-dependencies.yaml)、選択結果は [task-routing](task-routing.md)。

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

対象ホストの `CODEX_HOME` を選び、ソース版Bootstrapを明示実行して配布元の既定ブランチの最新を導入・更新します。通常起動では通信せず、同名の別経路や編集済みの取得元は上書きしません。

```bash
bash bootstrap.sh --control-parent-root "$HOME" codex external-skills <provider>
```

| `<provider>` | 配布元・登録対象 |
| --- | --- |
| `lean`（既存の `codex lean-skills` でも可） | [Lean公式](https://github.com/leanprover/skills)。証明。セットアップも必要なら `--with-setup` |
| `imozuru` | [MaryCache/imozuru](https://github.com/MaryCache/imozuru)。`imozuru` と `imogui` |
| `yomiyasu` | [nanaism/yomiyasu](https://github.com/nanaism/yomiyasu)。明示された日本語推敲 |
| `officecli` | [iOfficeAI/OfficeCLI](https://github.com/iOfficeAI/OfficeCLI/tree/main/skills/officecli)。Skillのみ。CLI本体は下記の既存経路 |
| `mcp-builder`、`frontend-design`、`webapp-testing`、`theme-factory` | [Anthropic公式の例示スキル](https://github.com/anthropics/skills/tree/main/skills)から指定した一つ。実行依存は利用環境で確認 |

取得revisionと、対象の新規セッションで登録名・有効状態を確認します。内蔵スキルは再導入せず、プラグインは各ホストの導入・認可経路を、Nessaは登録済みの場合だけ使います。Spec Kitは選択済みプロジェクトで[上流のCodex統合](https://github.github.com/spec-kit/integrations/codex.html)。他の外部候補は配布元を確認し、明示された場合だけ導入します。

### OfficeCLI

[配布元Skill](https://github.com/iOfficeAI/OfficeCLI/tree/main/skills/officecli) は上記の `codex external-skills officecli` で導入。CLIは共有imageの [依存manifest](../../bootstrap/container/image/dependencies.toml) で配置し、[既存のexec経路](agent-canon-bootstrap.md#command-shape) と `officecli --version` で確認します。

共有image・既存host CLIとも `OFFICECLI_NO_AUTO_INSTALL=1` と `OFFICECLI_SKIP_UPDATE=1` を設定。Bootstrapと競合する `officecli install` / `officecli skills install` は使わず、専門Skillは必要時に `officecli load_skill` で読みます（[Installer](https://github.com/iOfficeAI/OfficeCLI/blob/v1.0.158/src/officecli/Core/Installer.cs)、[更新仕様](https://github.com/iOfficeAI/OfficeCLI/tree/v1.0.158#installation)）。

PowerPointコメントは [slides](slides.md#powerpoint-comments) の手順を使います。
対象CodexでのSkill検出と、CLIでの文書操作をそれぞれ確認します。

## Updating Skills

### Improvement cycle

変更前に実際の作業や出力から問題を特定します。各節がどの判断や保証を支えるか、
他の担当が同じ内容を持つかを確認し、重複する説明と根拠の薄い制約を整理します。
[手順の根拠](../../documents/design/responsibility-rationale.md#skill-procedure-derivation)
は判断の分かれる箇所に残します。

変更した正本と参照元を照合し、登録情報を変更したときは
[配布用ファイル](../../README.md#source-and-artifact-boundary)を再生成します。
スキルの検査は Markdown の整形に限ります。
