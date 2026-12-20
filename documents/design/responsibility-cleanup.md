<!--
@dependency-start
contract design
responsibility Defines the shared responsibility-unit cleanup contract and its existing-owner routes.
upstream design ../rule/README.md document filename, placement, and Japanese-content rule
upstream design ../conventions/software-engineering-principles.md maintained code-space objective and contract-complete change boundary
upstream design ../../agents/skills/structure-refactor.md structure-first repair and ownership route
upstream design ../../agents/skills/refactor-loop.md behavior-preserving refactor execution route
upstream design ../../agents/skills/agent-orchestration.md routing, dispatch, and review ownership
upstream design ../../agents/skills/task-routing.md compact skill/tool route selection
downstream implementation ../../agents/skills/responsibility-cleanup.md public responsibility cleanup route
downstream implementation ../../agents/skills/environment-cleanup.md environment cleanup route
downstream implementation ../../agents/skills/code-cleanup.md code cleanup route
downstream implementation ../../agents/skills/README.md AgentCanon-specific skill maintenance
downstream implementation ../../agents/skills/catalog.yaml public skill registry
downstream implementation ../../agents/skills/skill-dependencies.yaml public skill dependency DAG
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs native generated shim materializer
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_dependency_graph.rs generated graph materializer
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_dependency_graph.rs graph readback checker
@dependency-end
-->

# 責務単位クリーンアップ設計

## Reader Map

単独の置換・廃止は [RC-09](#duplicate-implementation-retirement)、Skill は [標準委譲](#skill-maintenance-delegation) を参照します。repository cleanup 全体でだけ、必要な責務に応じ [owner](#responsibility--owner-boundaries) と統合を選びます。

## Purpose and Target State

source／view／generated／project／personal の境界と利用側を確認し、正本・移行・旧実装の廃止を揃えて最終 tree を検証します。追加の unit record や台帳は不要です。

## Responsibility / Owner Boundaries

既存の owner と成果は [条項対応](#design-to-implementation-trace) を参照します。構造修復は `structure-refactor`、実行は `refactor-loop`、割り当てと順序は `agent-orchestration`／`task-routing` が担当します。cleanup はこれらを再定義しません。

`responsibility-cleanup`、`environment-cleanup`、`code-cleanup` の選択根拠は、明示 public ID、host discovery、`agents/skills/skill-dependencies.yaml` の typed DAG です。catalog に `routing.triggers`・alias・prompt matcher を追加しません。

## Skill Maintenance Delegation

RC-05: 汎用の作成・改訂は [標準 skill-creator](https://github.com/openai/skills/blob/main/skills/.system/skill-creator/SKILL.md)、AgentCanon 固有の catalog・依存辞書・配布 adapter・graph は [Updating Skills](../../agents/skills/README.md#updating-skills) が所有します。別の Skill 名や標準本文のコピーは設けません。source 変更と必要な caller 移行を先に閉じ、配布/readback と挙動改訂時の独立評価を分けます。構造削減を実測 token 削減・挙動改善とは見なしません。

## Duplicate Implementation Retirement

RC-09: 明示された置換は、新契約の正本、必要な利用側移行、旧実装の廃止を同じ責務で閉じます。別の廃止依頼・再承認や旧実装の不適合証明を着手条件にしません。方式を委ねられた部分だけ選択を調査し、最終コード面は [SEP-06](../conventions/software-engineering-principles.md#sep-06-kiss) で判断します。

1. 合意した契約から domain、invariant、状態、副作用、I/O、失敗と移行対象を定めます。旧コードは保持する保証、共有部分、利用側、未知の Git 差分・ユーザーデータを守るために読みます。独自責務や共有部品は残し、未使用判定は意味・到達性・副作用で行います。
2. 正本を変更し、既存 LSP / dependency-analysis で caller、設定、生成元、テスト、文書を辿り、契約が保存される境界まで移行します。最新の実装へ利用側を揃え、不要な旧実装・専用補助・依存・フラグ・旧挙動だけの検証を削除します。別 repository の移行は正規の owner/権限で関連 PR に分けます。
3. 残った契約と移行先の動作、不要な旧経路の不在を対象検証で確認します。削除を試す負例と移行漏れ・回帰・無関係な失敗を区別します。維持対象の build/import/dispatch エラーは解消し、互換 wrapper・alias・fallback・無効化・専用 stub で隠しません。
4. 旧コードや必要な移行が残れば同じ作業で戻って修正します。失敗・未実行・権限阻害は記録し、[Completion Readiness](../../agents/canonical/CODEX_COMPLETION.md#completion-readiness) に従います。検証の成功や PR 作成だけを完了にせず、旧テスト件数・外部の無関係な修正・新しい台帳や検証 gate を条件に加えません。

実行は [refactor-loop](../../agents/skills/refactor-loop.md)、レビューは [change-review](../../agents/skills/change-review.md) が扱います。コミット済みの旧コードは必要な時に Git 履歴から復元します。

## External Tool Evidence

外部 tool または library を候補に含める場合、公式一次資料、version、scope、false positive、
license/security、install owner、rollback を `external_tools` に記録します。analyzer は
候補生成と証拠収集を担い（[agents/skills/dependency-analysis.md](../../agents/skills/dependency-analysis.md)）、削除・rename・移動の oracle は owner の契約、到達性、validation、
rollback の組み合わせです。採用しない候補も disposition と理由を残します。

## Routing Matrix

境界と依存を確認し、独立した責務を選択 owner に渡します。共有 path の編集は依存順に直列化します。統合後は owner の検証・rollback identity を保った状態で tree を読み戻し再レビューします。通常の Skill 保守に全体 cleanup は要求しません。

## Validation and Rollback

置換・廃止の検証は [RC-09](#duplicate-implementation-retirement) に従います。materializer が生成するのは `.codex/personal/skills/<skill>/SKILL.md` のみ。`.codex/config.toml` の catalog skill entry set、順序、path、enabled は生成せず読み戻します。

未コミット／untracked の作業とユーザー／runtime データは既存 Git/storage owner で保護します。通常の削除に台帳・退避コピー・復元リハーサルは不要です。必要な時だけ Git の対象 revision/path を選び、後続・無関係な変更を残して復元し契約を再検証します。

## Design-To-Implementation Trace

| clause | implementation owner | target | reverse readback |
| --- | --- | --- | --- |
| RC-01 tree observation and boundary classification | `responsibility-cleanup` / `structure-refactor` | `tree -a -J --noreport`, `tools/runtime/dispatch/agent-canon/src/repo_structure_contract.rs`, `tools/runtime/dispatch/agent-canon/src/responsibility_scope.rs` | tree snapshot と owner/surface classification |
| RC-02 dependency closure and responsibility boundary | `responsibility-cleanup` / `dependency-analysis` | [documents/design/responsibility-cleanup.md](responsibility-cleanup.md) 責務境界と依存 | 依存と利用側を含む完成状態 |
| RC-03 environment route | `environment-cleanup` | [agents/skills/dependency-design.md](../../agents/skills/dependency-design.md), [agents/skills/environment-maintenance.md](../../agents/skills/environment-maintenance.md) | dependency design と maintenance validation |
| RC-04 code route | `code-cleanup` | [agents/skills/dependency-analysis.md](../../agents/skills/dependency-analysis.md), [agents/skills/refactor-loop.md](../../agents/skills/refactor-loop.md), [agents/skills/change-review.md](../../agents/skills/change-review.md) | impact、refactor、review の連続 evidence |
| RC-05 skill route | `$skill-creator` / [Updating Skills](../../agents/skills/README.md#updating-skills) | `agents/skills/catalog.yaml`, `.codex/config.toml`, `agents/skills/skill-dependencies.yaml`, `tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs`, `tools/runtime/dispatch/agent-canon/src/catalog/skill_dependency_graph.rs` | 標準委譲、必要なsource保守とcaller移行、shim/graph・host inputのreadback、該当する独立評価 |
| RC-06 existing-owner reuse | `responsibility-cleanup` | [agents/skills/document-canon-cleanup.md](../../agents/skills/document-canon-cleanup.md), [agents/skills/worktree-health.md](../../agents/skills/worktree-health.md), [agents/skills/agent-log-analysis.md](../../agents/skills/agent-log-analysis.md), [agents/skills/runtime-log-repair.md](../../agents/skills/runtime-log-repair.md), [agents/skills/result-artifact-writeout.md](../../agents/skills/result-artifact-writeout.md) | reuse route と既存 receipt |
| RC-07 external evidence and rollback | owner-selected specialist | unit `external_tools`, `rollback`、`handoff` | primary source/version/license/security と rollback readback |
| RC-08 integration and re-review | `agent-orchestration` / `change-review` | generated projections、tree/commit readback、review packet | final owner/review/validation readback |
| RC-09 replacement and duplicate retirement | `code-cleanup` / `refactor-loop` / `change-review` | [code-cleanup Route](../../agents/skills/code-cleanup.md#route), [refactor-loop Purpose](../../agents/skills/refactor-loop.md#purpose), [change-review Procedure](../../agents/skills/change-review.md#procedure) | 残す正本、旧実装・専用補助コードの削除、必要な利用側移行、変更契約の検証と具体的な残件 |

## Clause IDs

この文書の設計 clause は `RC-01` から `RC-09` です。各 public skill は clause を参照し、
共通 policy を複製しません。
