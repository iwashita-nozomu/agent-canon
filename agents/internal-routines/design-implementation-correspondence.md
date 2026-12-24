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

選択済み設計と実装差分の照合。新規 owner、検証 gate、引継ぎスキーマ、作業記録は設けません。

## 選択

依頼・既存ワークフロー・変更対象の仕様が設計を選んだときだけ使用します。設計リンクや変更ファイル数では追加レビュー・証跡は不要です。

## Owner boundary

| 内容 | Owner |
| --- | --- |
| user request、scope、受け入れ条件 | current conversation と request owner |
| design contract、数理・証明上の条件 | 選択された design と domain owner |
| 実際の behavior | product source とその API |
| 独立した expected result | owning tests / oracle |
| 差分と選択済み evidence の review | selected review owner |
| branch、PR、integration、remote readback | Git lifecycle owner |

## 使用方法

1. 依頼と設計を読み、仕様・設計・実装・独立 oracle を対応づけます。外部仕様は要件IDか節・ページで示し、新たな台帳・採番は不要です。例・推奨・未決値を要件として実装しません。
2. 担当 owner で実装し、選択済み検証を行います。設計前提や公開仕様の変更は設計 owner とユーザーの権限に従います。参照や fingerprint だけでは適合を示せません。
3. 判断に必要な参照だけを開きます。差分・検証は会話か既存 Issue/PR に報告し、数学・証明・実験・hook・Eval の成果物は各正本に残します。重複する記録は作りません。

## Related Document Closure

[Codex Implementation](../canonical/CODEX_IMPLEMENTATION.md) と [Change Review](../skills/change-review.md) に従います。領域固有の条件は各担当を参照し、照合自体を成功や権限の証拠にしません。
