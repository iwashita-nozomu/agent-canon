# docs-consistency-review
<!--
@dependency-start
contract agent-runtime
responsibility Documents docs-consistency-review for this repository.
upstream design ../canonical/skills.md skill canon registry
@dependency-end
-->


## Purpose

入口、正本、生成物の矛盾・古い参照・重複定義を確認します。

## Use When

複数文書、手順、README と詳細文書の変更を照合するとき。

## Core References

- [documents/README.md](../../documents/README.md)
- [documents/codex/AGENTS_COORDINATION.md](../../documents/codex/AGENTS_COORDINATION.md)
- [AgentCanon overview](../../README.md#目的別の入口)

## Expected Outcome

矛盾や古いパス・コマンドごとに差異と修正する正本を示します。

## Review criteria

変更や報告されたずれに関係する入口・正本・生成ビュー・実際のコマンドだけを照合します。

## Boundary

単一文書の不足は [docs-completeness-review](docs-completeness-review.md)、体裁は [md-style-check](../skills/md-style-check.md)。
