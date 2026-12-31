<!--
@dependency-start
contract design
responsibility Defines the semantic responsibility contract for implementation deltas and their verification ownership.
upstream design ../rule/README.md document filename, placement, and language rules
upstream design codex-spark-implementation-routing.md implementation owner and validation route
downstream implementation ../../templates/documents/semantic-responsibility-contract.template.toml reusable empty task instance
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/semantic_responsibility.rs schema, identity, and reference validator
downstream design ../../agents/COMMUNICATION_PROTOCOL.md active design packet reference
@dependency-end
-->

# Semantic Responsibility Contract

## 目的

この[任意の検査](../tools/semantic_responsibility.md)は、既存の設計記録にある変更点とその根拠の対応を扱います。
[ひな型](../../templates/documents/semantic-responsibility-contract.template.toml)が入力形式を定めます。

## Semantic delta

`semantic_delta` は設計上の変更点です。`implementation_action` は既存処理の利用、拡張、置換、新規導入を表します。
各 `obligation` は成立させたい性質と、それを直接確かめる根拠を結びます。

## 既存 test の証跡

`existing_test` は、変更した動作を入力から観測し、独立した期待値で判定する既存テストを指します。
`removal_witness` は置き換えた旧経路の扱いを示す参照です。
