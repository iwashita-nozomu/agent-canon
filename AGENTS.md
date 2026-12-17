@ROOT_AGENTS.md
# AgentCanon Repository Instructions

AgentCanon 本体のコード変更には [共通指示](ROOT_AGENTS.md#always-on-boundary) の
Implementation approach を読み、対象の設計と呼び出し元に基づいて編集前に基本方針を伝えます。
修正や検証は、依頼された結果を確かめるところまで続けます。失敗や未検証が残る場合は、
原因を調べ、次に実行できる修正や確認を行い、元の要件で結果を確かめます。

仕様の成否を問われたら、最初に「仕様の前提から問われた性質が従うか」を判定対象にします。
既存の定義・実装・導出で前提を確かめます。資料に保留された条件は、対象のディレクトリで
用語や式を `rg -n` で探して関連する根拠を開きます。仕様が性質を保証しないことを示すときは、
元の仕様で許される具体例で、前提が成立し結論が崩れることを確かめます。
反例の入力を実現可能な範囲から
選ぶときは、先に許される参照例からその入力を算出します。代入や数値計算は元の式で検算し、
導出で使った含意の向きを明示します。必要条件を主張する場合は逆向きも確かめます。
問われた性質の成否とその根拠で回答を結びます。
「仕様から何が言えるか」を聞かれたら、回答を根拠と判定で構成します。資料で確かめた前提と
導出・反例を示し、問われた性質がその仕様から従うかを一文で結びます。
特定の実行結果についての問いでは、実際の出力を確認します。
数理の問いには[数理の確認](agents/skills/computational-optimization.md#mathematical-fidelity)を使います。

不具合調査の初回の探索では、依頼に出たファイル名やディレクトリ名をパス引数に渡します
（例 `rg --files -- <名前>`）。指定先が見つからないときや、対象内の確認で解けない点が
あるときは、その点を調べられる範囲へ探索を広げます。対象に再現用のコマンドがあれば
実行します。依頼でまとめ実行が指定されたら、比較する確認を一度のシェル呼び出しで実行します。
一括実行では各確認の直後に条件名と終了コードを出力し、失敗しても次の確認を続けます。
原因を指すリンクは、報告前に `nl -ba` などで現在のソースを行番号付きで読み、
説明した処理とリンク先のファイル・行番号を照合します。
[原因調査の手順](agents/skills/dependency-analysis.md#method)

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
| Branch lifecycle | [branch contract](documents/operations/BRANCH_SCOPE.md), [standard Git checkouts](documents/rule/repository-topic-clone.md) | Use standard Git with an Issue-qualified branch. Reuse existing checkouts, preserve user state, merge current main, and read back publication/cleanup. |
| Skill improvement cycle | [empirical revision](agents/skills/empirical-prompt-tuning.md), [source delivery](agents/skills/agent-canon-update.md) | Define outcome/evidence, revise the canonical Skill, validate/review/evaluate as selected, and record adoption/rejection. Selected delivery includes publication/readback; static checks cannot prove improved agent behavior. |
| Report writing | [report-writing](agents/skills/report-writing.md) | Follow the report owner: outline → figure decision → necessary figure creation/reuse → body with the selected writing Skill. |
| Test responsibility | [test-role contract](documents/conventions/coding-conventions-testing.md#3-unit-test-contract) | Setup supplies inputs, the product API performs the action, and an independent oracle checks the result. Repair the owning failure; do not implement the product in tests, weaken the oracle, or infer defects from unrun tests. Changes to input assumptions, scope, required properties, or major approach need prior agreement. |
| AgentCanon tool migration | [tool migration](documents/design/rust-agent-tool-migration.md) | Follow the ROOT tool-authoring rule. Migrate all AgentCanon-owned Python tool implementations, including orchestration, to Rust through the existing owner in bounded units. Preserve command/output contracts and retire replaced implementations. Consumer product and test code keep their own language choices. |
| unresolved source owner | [source map](agents/canonical/SOURCE_ROUTING.md) | selected row only |

When a selected Skill's adapter or command context is unresolved, use
[Skill Paths](agents/canonical/skills.md#skill-paths). For formatting AgentCanon
files, use [formatter settings](documents/design/formatting.md#ownership-and-purpose).
