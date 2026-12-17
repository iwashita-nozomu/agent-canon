@ROOT_AGENTS.md
# AgentCanon Repository Instructions

共通指示は先頭の `@ROOT_AGENTS.md` で案内します。自動展開しない環境では [共通指示](ROOT_AGENTS.md) を読んでから、本体固有の指示を適用します。

AgentCanon 本体のコード変更には [共通指示](ROOT_AGENTS.md#always-on-boundary) の
Implementation approach を読み、対象の設計と呼び出し元に基づいて編集前に基本方針を伝えます。
不具合には[原因調査](agents/skills/dependency-analysis.md#method)、数理の問いには
[数理の確認](agents/skills/computational-optimization.md#mathematical-fidelity)を使います。

<!--
@dependency-start
contract agent-runtime
responsibility Provides the AgentCanon source-editing scope and conditional owner route.
upstream design documents/design/entrypoint-owner-map.md reading boundary
upstream design ROOT_AGENTS.md portable common constraints
upstream design documents/operations/BRANCH_SCOPE.md branch operating contract
upstream design documents/conventions/coding-conventions-testing.md test responsibility contract
upstream design documents/design/rust-agent-tool-migration.md AgentCanon tool migration owner
upstream design agents/skills/empirical-prompt-tuning.md evidence-based Skill revision
upstream design agents/skills/report-writing.md report outline and figure workflow
upstream design agents/skills/dependency-analysis.md reported problem diagnosis
upstream design agents/skills/computational-optimization.md mathematical fidelity
upstream design agents/internal-routines/verification-result-structuring.md replies and reports
downstream design agents/canonical/SOURCE_ROUTING.md optional source owner index
@dependency-end
-->

## Repository Role

These source-only rules extend `@ROOT_AGENTS.md`. Apply the row for the selected
operation.

返答は確認した事実から判断へ進め、判断に必要な補足を添えます。
[数値と根拠の示し方](agents/internal-routines/verification-result-structuring.md#structure-before-writeout)

## Runtime Owner Map

| Operation | Canonical owner | Required action / reader route |
| --- | --- | --- |
| Branch lifecycle | [branch contract](documents/operations/BRANCH_SCOPE.md), [standard Git checkouts](documents/rule/repository-topic-clone.md) | ブランチを作成・公開・統合・削除する前に該当箇所を適用する。AgentCanon 本体の変更は Issue 番号入りの作業ブランチで扱う。 |
| Skill improvement cycle | [empirical revision](agents/skills/empirical-prompt-tuning.md), [source delivery](agents/skills/agent-canon-update.md) | Define outcome/evidence, revise the canonical Skill, validate/review/evaluate as selected, and record adoption/rejection. Selected delivery includes publication/readback; static checks cannot prove improved agent behavior. |
| Report writing | [report-writing](agents/skills/report-writing.md) | Follow the report owner: outline → figure decision → necessary figure creation/reuse → body with the selected writing Skill. |
| Specification or mathematical claim | [Mathematical fidelity](agents/skills/computational-optimization.md#mathematical-fidelity) | Check the governing premises and the implication being decided. |
| Failure or causal-source citation | [Cause localization](agents/skills/dependency-analysis.md#method), [evidence interpretation](agents/skills/dependency-analysis.md#interpretation) | Use the target and its reproduction; verify the cited source location before reporting. |
| Test responsibility | [test-role contract](documents/conventions/coding-conventions-testing.md#3-unit-test-contract) | Setup supplies inputs, the product API performs the action, and an independent oracle checks the result. Repair the owning failure; do not implement the product in tests, weaken the oracle, or infer defects from unrun tests. Changes to input assumptions, scope, required properties, or major approach need prior agreement. |
| AgentCanon tool migration | [tool migration](documents/design/rust-agent-tool-migration.md) | Follow the ROOT tool-authoring rule. Migrate all AgentCanon-owned Python tool implementations, including orchestration, to Rust through the existing owner in bounded units. Preserve command/output contracts and retire replaced implementations. Consumer product and test code keep their own language choices. |
| unresolved source owner | [source map](agents/canonical/SOURCE_ROUTING.md) | selected row only |

When a selected Skill's adapter or command context is unresolved, use
[Skill Paths](agents/canonical/skills.md#skill-paths). For formatting AgentCanon
files, use [formatter settings](documents/design/formatting.md#ownership-and-purpose).
