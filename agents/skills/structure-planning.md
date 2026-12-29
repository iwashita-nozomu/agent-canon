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

読者の問いと根拠から各節の役割と順序を決めます。既存の構成を活かし、根拠や結論が変われば関係する節を組み直します。仕様書は[要求と例の区別](long-form-writing.md#specification-input)を保ちます。

## Minimal structure decision

同じ目的・責務の説明は正本にまとめます。章立てに沿い[関係図](code-visualization.md)・[結果の図](result-visualize.md#chart-families)を決め、必要な図を本文より先に作ります。
