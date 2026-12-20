# Implementation Waterfall Literature Note
<!--
@dependency-start
contract workflow
responsibility Documents Implementation Waterfall Literature Note for agent workflow canon.
upstream design ../../agents/workflows/workflow-references.md workflow reference index
downstream design ../../agents/skills/codex-task-workflow.md task execution owner
@dependency-end
-->

## Reader Map

要件・設計・実装・レビューの段階分けを検討した文献メモ。運用の正本は `codex-task-workflow`。

## Question

agent を使う repo の実装プロセスを、どのような段階ゲート付きウォーターフォールとして定義すべきか。

## Scope

対象は研究探索全体ではなく、repo のコード・文書・環境変更の実装 pass（security、検証、移行を含む）。単発実験・runtime prompt は対象外。

## Search Log

- 2026-04-07
  - `Managing the Development of Large Software Systems waterfall Royce`
  - `NIST SP 800-218 SSDF final`
  - `NASA systems engineering handbook requirements design verification validation`
  - `SEBoK sequential development approach decision gates`

## Primary Sources

### Winston W. Royce, 1970

Managing the Development of Large Software Systems: 要件→分析→設計→実装→テスト→運用を示すが、単純な一方向移行を警戒し、先行設計・記録・pilot・テスト計画を重視。

### NASA Systems Engineering Handbook Rev 2, 2017

期待と技術要件、論理分解と設計、実装・統合・検証・妥当性確認・移行を分け、技術レビューで次段への readiness を判断。

### NIST SP 800-218, 2022

SSDF は方法論に依存せず、各 SDLC に secure practice を統合する。

### NIST SP 800-218A, 2024

SSDF を AI model development に拡張し、全 lifecycle を通じて AI 固有のリスクを扱う。

## Supporting Sources

### SEBoK Sequential Development Approach

段階方式は大規模・安全重要・複数組織に適し、Royce 同様に初期反復を認める。

### SEBoK Technical Reviews and Audits

各段階の readiness を技術レビュー・監査で判断。

### Google Engineering Practices

コードの局所整合と関係文書の更新をレビュー。

### NASA Software Engineering Handbook

設計・レビューで既存ソフトウェアの再利用を先に検討。

## Contrary Or Narrowing Evidence

Royce も SEBoK も手戻りを無視する単線型ではない。後段の高コストな戻りを抑えるため、限定的な初期反復を残した段階制を採用。

## Known

要件・設計の凍結を分け、各 gate に reviewer を割り当てる。設計で再利用・局所整合を、closeout で検証・妥当性確認・移行を分ける。

## Contested

研究探索まで単線化すると探索速度が落ちるため、段階制は実装 pass に限定。

## Open

- 将来、agent security 専用 review gate を独立させるべきか
- multi-agent handoff packet を gate artifact として定型化するか

## Implications For Local Canon

- workflow family 自体は維持し、implementation pass の共通ルールを追加する
- `Research-Driven Change` は iteration を禁じず、1 change = 1 waterfall pass に制約する
- `Large Delivery` は chunk ごとに waterfall pass を閉じる
- `Platform And Environment` は design gate と acceptance gate で rollout / rollback を強化する
