<!--
@dependency-start
contract agent-runtime
responsibility Documents Codex Subagents for this repository.
upstream design ../task_catalog.yaml task routing catalog
upstream design ../skills/agent-orchestration.md canonical validation trust boundary owner
upstream design ../skills/subagent-bootstrap.md selected model and assignment continuation
upstream design ../../documents/codex/prompt-skill-evaluation-checklist.md empirical evaluation packet and report contract
upstream design ../../documents/design/request-intent-and-update-relation.md compact reuse, parallel handoff, and cleanup projection
downstream design CODEX_WORKFLOW.md workflow consumes subagent routing contract
downstream implementation ../../.codex/config.toml Codex runtime config consumes subagent routing
@dependency-end
-->

# Codex Subagents

[委譲の判断](../skills/agent-orchestration.md#delegation-selection)は依頼全体と
必要な専門性に基づきます。[Codex の登録](../../.codex/config.toml)には各役割の説明と同時実行の上限、
[モデル設定](../model_profiles.toml)にはモデル、推論強度と役割ごとの指示があります。
権限は現在の実行環境と利用者の許可に従います。レビュー担当は読み取りに徹し、
実装、統合、公開はそれぞれ委ねられた範囲で行います。

## Role selection by need

レビュー対象から必要な視点を選びます。担当範囲が重なる場合は、
同じ証拠を利用し、判断が分かれる箇所を独立に検討します。

- raw checker/stat artifacts -> artifact_reviewer
- reader-facing narrative interpretation -> report_reviewer
- repo-wide drift and integration risk -> project_reviewer

コードは[変更レビュー](../skills/change-review.md)、指示の実行評価は
[同条件の評価](../skills/empirical-prompt-tuning.md#workflow)が担当します。
役割を追加・変更するときは登録元から配布設定を生成し、
`agent-canon evaluate-codex-agent-roles --root . --check-role-views` で照合します。

## Capacity And Lifecycle

[引き継ぎ](../COMMUNICATION_PROTOCOL.md#handoff-packet)に、作業目的、
他の担当との依存、必要な根拠と権限を含めます。
[起動と再利用](../skills/subagent-bootstrap.md)は現在の実行環境の機能を使います。
起動結果と完了結果を区別し、親が返された成果を依頼と照合して統合します。
同じ担当への追加依頼は変更点を伝え、判断に使える既存結果を引き継ぎます。
