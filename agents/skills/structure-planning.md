# structure-planning
<!--
@dependency-start
contract skill
responsibility Establishes necessary content structure before prose and resolves unsettled document/artifact topology.
upstream design ../../documents/design/responsibility-rationale.md structure and visualization activation rationale
upstream design ../../documents/rule/README.md document rule canon
upstream design ../../documents/conventions/common/05_docs.md document responsibility and reading-activation boundary
upstream design ../../documents/design/README.md design canon reader route
upstream design code-visualization.md sole public visualization owner and typed projection contract
upstream design long-form-writing.md specification input classification and meaning preservation
downstream implementation ../../.codex/personal/skills/structure-planning/SKILL.md exposes this workflow as a runtime skill
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_headers.rs validates this adapter dependency header
@dependency-end
-->

## Before prose

読者の問い、必要な根拠、節ごとの役割と順序を本文の前に決めます。
既存の構成で足りる部分は再利用し、根拠が不足する箇所は構成に戻って直します。
入力が仕様書なら[要求と例の区別](long-form-writing.md#specification-input)を保ちます。

## Minimal structure decision

読む目的と責務が同じ説明はまとめ、別の場面から参照します。
章立てに沿って[図にする関係](code-visualization.md)と
[見せたい結果](result-visualize.md#chart-families)を決め、必要な図を作ってから本文を執筆します。
