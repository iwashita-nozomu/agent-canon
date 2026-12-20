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

一般的な作成は `$skill-creator`、外部導入は `$skill-installer`、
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

利用するCodexで、導入するSkill名または配布元URLを `$skill-installer` へ渡します。
候補を探す場合は同じSkillへ一覧を依頼します。

```text
$skill-installer <Skill名または配布元URL> を、このCodex環境へ導入して。
```

取得・導入先の解決はinstallerに委譲し、版指定がなければ配布元の既定・最新経路を使います。
配布元の必要な同梱物も、同じ取得revisionから保全します。

導入済みの同一内容は保持します。更新時は差分とlocal変更への影響を示し、置換前にユーザーへ確認します。
回答までは既存内容を使います。local変更を保全し、承認した内容と一致するものを適用します。

対象Codexで導入物の登録名と有効状態を確認し、出典・取得revision・導入先・結果を既存taskに残して完了とします。
AgentCanon自身のsource・生成adapterの変更は [Updating Skills](#updating-skills) で扱います。

### OfficeCLI

[配布元Skill](https://github.com/iOfficeAI/OfficeCLI/tree/main/skills/officecli) は、
上記の `$skill-installer` で対象Codexへ導入します。
本体は共有imageの [依存manifest](../../bootstrap/container/image/dependencies.toml) が管理し、
配置と `officecli --version` の実行を検証します。
共有runtimeでの呼び出しは [既存のexec経路](agent-canon-bootstrap.md#command-shape) を使います。

共有imageは `OFFICECLI_NO_AUTO_INSTALL=1` と `OFFICECLI_SKIP_UPDATE=1` を設定します。
既存host CLIを使う場合も、この2変数を呼出しに適用します。
Skill配置やMCP登録を行う `officecli install` / `officecli skills install` は、
対象Codexのinstaller管理と競合するため使いません。
専門Skillは必要時に配布元の `officecli load_skill` で読みます。
根拠は配布元の [Installer](https://github.com/iOfficeAI/OfficeCLI/blob/v1.0.158/src/officecli/Core/Installer.cs) と
[更新仕様](https://github.com/iOfficeAI/OfficeCLI/tree/v1.0.158#installation) にあります。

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
