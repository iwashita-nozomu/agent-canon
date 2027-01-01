# 設計・実装の対応

<!--
@dependency-start
contract agent-runtime
responsibility Gives concise guidance for comparing an explicitly selected design with repository changes.
upstream design ../canonical/CODEX_IMPLEMENTATION.md implementation and retirement sequence
upstream design ../../ROOT_AGENTS.md user authority, scope, and validation boundaries
downstream design ../skills/change-review.md reviews the current diff and selected evidence
downstream design ../../documents/design/semantic-responsibility-contract.md owns mathematical and semantic obligations when selected
upstream design ../skills/long-form-writing.md source specification classification and locators
@dependency-end
-->

## 目的

選択した設計の要求と実際の挙動を照合します。実装の正しさは[独立した期待値](../skills/test-design.md)に基づきます。

## Related document closure

[変更した設計](../canonical/CODEX_IMPLEMENTATION.md#design-integrity-gate)の影響が読者に届くよう、該当する正本と参照を更新します。
