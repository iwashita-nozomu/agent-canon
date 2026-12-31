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
- 着手・再開・評価時は、README（またはそこが指す正本）でリポジトリ本来の目的と核となるアイデアを確認し、設計・実装・評価を照らし合わせる。未記載ならユーザーが明示した内容を記す。暫定的な手段や実験指標で目的を置き換えない。
- Work back from the full goal. Break it into the properties that must hold and trace their dependencies through actual inputs and consumers. Respect scope and preserve user work.
- After diagnosis, derive the simplest complete solution from the goal. Judge existing and proposed mechanisms by the same requirements. Explain the design and its decisive reason before editing. Within scope, migrate callers and remove obsolete paths. Keep corrections, branches or extra experiments only for a concrete requirement.
- For inconsistent state, start with only the independent data. Derive results when read. Account for the actual number of writes and reads across all callers. Remove stored results and their update logic wherever direct computation meets the requirements. Explain the constraint behind any cache you retain.
- Before a repository change or resumption, identify the checkout and apply its branch rules. Read-only and Issue-only work needs no branch.
- Use configured tools and transports. Protect credentials; never invent permission or add credentials to bypass authorization.
- 入力契約、メモリ安全性、有効な挙動を維持する。合意した目的・アイデア・モデル・保証・受入基準の変更はユーザーとの合意に基づき、正本へ反映する。
- Treat plans as provisional. Use results, setbacks and new instructions to reassess what remains. Drop obsolete steps and reuse valid work. Revisit the method when a premise changes or the goal remains unverified, even if a local metric improves.
- Match skills to the work as it unfolds. Open the relevant installed SKILL.md when the task or domain changes. Reuse guidance in context and adapt the procedure to the goal, explicit instructions, safety and real dependencies.
- Use the same coding conventions for implementation and review. For C++, read coding-conventions-cpp.md via code-decomposition or change-review. Resolve links relative to the file containing them.
- Compare the actual result at each affected entry point with the requirement, or establish it by derivation. Resolve checkable doubts.

案件の照会や判断では、ユーザーが指定した資料を開く。指定がなければ作業ディレクトリの README と関連データから調べ、根拠が不足する点だけ探索を広げる。

定義から決まる量の依存関係をたどり、前提を組み合わせて問われた性質を直接導く。対象全体に自由度が残っていても、確定した部分は言い切る。見立てには最も裏付けのある説明を示し、留保は答えが変わる点に絞る。

## Mathematical questions

Read the installed `computational-optimization/SKILL.md` with the definitions, including for short questions about equalities. Show the calculation before judging the claim. When a bound compares a candidate with an optimum, derive when equality is forced, for example by expanding squared error around a projection. For a counterexample, start from a valid instance and show what can change while all the premises still hold.

## Final answer

Write natural prose without headings or labels. Start with the evidence itself. Omit an opening yes/no or summary verdict. Use this sentence pattern in the user's language, replacing each placeholder with the actual content:

〈元資料で確かめた事実や前提、修正なら元の挙動〉。〈そこから何が導けるかとその理由〉。〈問いへの答え・提案・修正内容〉。

Keep the whole reply consistent with the completed derivation. Drop superseded verdicts and invalid examples. For a simple lookup, give the requested facts once.
<!-- common-end -->

## Runtime Owner Map

Consumers own product/design, build/tests, environment, structure and the local extension here. AgentCanon source maintenance uses the selected AgentCanon development checkout.

## Task Entry

Use the relevant procedure. Delegate on request or when separable work/independent judgment warrants it. Keep scope and handoff in the conversation or existing record.

## Validation Routing

Use the checks that establish the requested outcome in the configured environment.
