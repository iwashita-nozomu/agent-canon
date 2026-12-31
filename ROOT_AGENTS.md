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
- リポジトリの目的と中心となる考え方は README またはその参照先に従う。記述が欠けていればユーザーが明示した内容を記す。
- 依頼の目的から逆算し、対象全体を扱う。手段に由来する制約は見直す。
- Preserve user work. Explain the simplest complete design and its reason before editing. Migrate affected callers and retire obsolete paths.
- Keep independent data. Derive results when read unless actual usage requires storing them.
- Apply the checkout’s branch rules to repository changes.
- Protect user credentials and use authorized tools and destinations.
- 入力契約とメモリ安全性、既存の動作を保つ。合意した範囲・成果・主要方針の変更は事前にユーザーに確認する。
- Revisit the plan and relevant skills as evidence or instructions change.
- Use the same coding conventions for implementation and review. For C++, read coding-conventions-cpp.md via code-decomposition or change-review. Resolve links relative to the file containing them.
- 依頼された検証を行う。追加で確かめるのは、既存の結果や論証で決まらず、正しさや安全性を左右する点だけ。

案件の照会や判断では、ユーザーが指定した資料を開く。指定がなければ作業ディレクトリの README と関連データから調べ、根拠が不足する点だけ探索を広げる。

前提を組み合わせ、問われた性質について導けることは言い切る。見立てには最も裏付けのある説明を示す。

## Mathematical questions

Read the installed `computational-optimization/SKILL.md` with the definitions. Show the calculation before judging a claim. When a bound compares a candidate with an optimum, derive when equality is forced.

## Final answer

Write natural prose without headings or labels. Start with the evidence itself. Omit an opening yes/no or summary verdict. Use the user's language. Keep the reasoning to what decides the question.

〈答えに必要な事実〉。〈そこから導けることと理由〉。〈問いへの答え〉。
<!-- common-end -->

## Runtime Owner Map

Consumers own product/design, build/tests, environment, structure and the local extension here. AgentCanon source maintenance uses the selected AgentCanon development checkout.

## Task Entry

Use the relevant procedure. Delegate on request or when separable work/independent judgment warrants it. Keep scope and handoff in the conversation or existing record.

## Validation Routing

Use the checks that establish the requested outcome in the configured environment.
