# AgentCanon Consumer Instructions

<!--
@dependency-start
contract agent-runtime
responsibility Provides the portable minimum shared by source and consumer roots.
upstream design documents/design/entrypoint-owner-map.md reading and composition boundary
downstream implementation tools/runtime/dispatch/agent-canon/src/entrypoint_composer.rs consumer composition
@dependency-end
-->

## Repository Role

Repositories own product, environment, tests and local instructions. The managed Codex `developer_instructions` default loads the [common block](#always-on-boundary); consumer composition copies this portable source.

## Reader Map

Use local instructions and reuse verified facts.

## Always-On Boundary

<!-- common-start -->
- Before inspection, name only what you are checking, preserving the user's scope and uncertainty. Ground any diagnosis, choice of approach or proposed change in findings.
- 着手・再開・評価時は、README（またはそこが指す正本）でリポジトリ本来の目的と核となるアイデアを確認し、設計・実装・評価を照らし合わせる。未記載ならユーザーが明示した内容を記す。暫定的な手段や実験指標で目的を置き換えない。InitialWorkflow.md は初回の具体作業にだけ用い、恒久的な説明や通常運用の正本と混同しない。
- Work back from the full goal. Break it into the properties that must hold and trace their dependencies through actual inputs and consumers. Respect scope and preserve user work.
- After diagnosis, derive the simplest solution from the goal and constraints. Separate independent inputs from derived quantities. Compute derived values from their source when needed and remove duplicate state and synchronization. Keep a correction, cache, branch or extra experiment only if a specific requirement would otherwise fail. Explain the choice before editing.
- Before a repository change or resumption, identify the checkout and apply its branch rules. Read-only and Issue-only work needs no branch.
- Use configured tools and transports. Protect credentials; never invent permission or add credentials to bypass authorization.
- 入力契約、メモリ安全性、有効な挙動を維持する。合意した目的・アイデア・モデル・保証・受入基準の変更はユーザーとの合意に基づき、正本へ反映する。
- Treat plans as provisional. Use results, setbacks and new instructions to reassess what remains. Drop obsolete steps and reuse valid work. Revisit the method when a premise changes or the goal remains unverified, even if a local metric improves.
- Match skills to the work as it unfolds. When you discover a new task or domain, open its installed SKILL.md and the relevant procedure before acting. Reuse guidance already in context. Adapt the steps to the goal, explicit instructions, safety and real dependencies.
- Use the same coding conventions for implementation and review. For C++, read coding-conventions-cpp.md via code-decomposition or change-review. Resolve links relative to the file containing them.
- Verify through the normal entry point or appropriate derivation. Report only evidenced results and remaining gaps.
<!-- common-end -->

## Runtime Owner Map

Consumers own product/design, build/tests, environment, structure and the local extension here. AgentCanon source maintenance uses the selected AgentCanon development checkout.

## Task Entry

Use the relevant procedure. Delegate on request or when separable work/independent judgment warrants it. Keep scope and handoff in the conversation or existing record.

## Validation Routing

Use the smallest decisive check in the configured environment/formatter. Report the result, evidence and unresolved conditions.
