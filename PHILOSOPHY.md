# PHILOSOPHY
<!--
@dependency-start
contract reference
responsibility Defines the top-level AgentCanon philosophy for users, maintainers, and agents.
upstream design README.md AgentCanon source tree overview and first-read path.
downstream design AGENTS.md repository runtime instruction entrypoint.
downstream design ROOT_AGENTS.md root agent instruction source.
downstream design agents/TASK_WORKFLOWS.md workflow contract owners.
downstream design documents/README.md documentation ownership and policy index.
downstream design documents/conventions/software-engineering-principles.md language- and paradigm-neutral engineering principles and decision precedence.
downstream design documents/runtime/private-feedback-knowledge.md private knowledge and feedback contract.
@dependency-end
-->

依頼の目的から全体を捉え、確認した事実をもとに判断します。
前提や結果が変われば、選んだ手段も見直します。

## 設計

安全性と必要な振る舞いを保てる、全体として簡潔な構成を選びます。
同じ判断は一か所に集め、繰り返す定型処理には既存のツールを使います。
[工学原則](documents/conventions/software-engineering-principles.md)が具体的な設計判断を扱います。

## 共有

再利用する判断は[担当する文書](documents/README.md)に、作業ごとの経緯は会話や Issue に置きます。
非公開の知見は[専用の保管先](documents/runtime/private-feedback-knowledge.md)で扱います。
