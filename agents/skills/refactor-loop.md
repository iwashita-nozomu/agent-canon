# refactor-loop
<!--
@dependency-start
contract skill
responsibility Documents refactor-loop for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design dependency-analysis.md unified change-impact and repair-planning packet
upstream design ../../documents/design/semantic-responsibility-contract.md semantic delta and verification-owner contract
upstream design ../../documents/design/responsibility-cleanup.md replacement retirement and necessary consumer migration
upstream design ../../documents/conventions/software-engineering-principles.md contract-first refactor precedence and abstraction admission
upstream design ./agent-orchestration.md write-capable handoff validation trust boundary and work-conservation owner
upstream design ../../documents/design/cpp-build-layout.md C++ owner and active CMake target
upstream design code-decomposition.md placement of implementation responsibilities
upstream design change-review.md evidence-driven review and recheck
@dependency-end
-->

## Purpose

公開 API、失敗時の挙動、状態遷移、利用側の保証を押さえ、責務ごと簡単にする。
機能や公開 API の変更は合意した範囲に限る。

## 既存機能で置き換える

- 行数は候補探しに使い、削る単位は機能・経路で決める。実際の入口から登録・実装・利用側を辿る。
  指示は実際に読み込まれる経路から見て、同じ判断を変える説明は正本に寄せる。観測がないだけでは未使用としない。
- 不要なら経路ごと削除し、必要なら既存機能を直接使う。改名や移動は既存の言語・ビルドツールを優先する。
  標準ツールに置き換えられる表示と、維持すべき判定を分ける。テスト専用の処理は本番から外し、独立した判定根拠は残す。
- [RC-09](../../documents/design/responsibility-cleanup.md#duplicate-implementation-retirement) に従い、利用側を移し、
  旧実装・登録・専用テスト・文書を揃えて除く。機械的な置換のためにラッパーや検査を増やさない。
- 配置は [code-decomposition](code-decomposition.md) に従う。C++ の依存は
  [選択中のビルド構成](../../documents/design/cpp-build-layout.md)と実際の CMake ターゲットで確認する。

## 移行と確認

- [共通の実装手順](../canonical/CODEX_IMPLEMENTATION.md#5-implementation)と[依存順](dependency-analysis.md#conditional-cross-module-resolution)に従う。
  同時変更が必要な利用側は同じ差分に含め、生成物は正本から更新する。
- 変更した入口で残す保証だけを確認する。追加検査は未解決のリスクに合わせ、未確認は[レビュー](change-review.md#review-and-recheck)に残す。
- 削減を並行するなら、担当する責務を分け、同じ起点から重複・積み上げを除いた純減を数える。
  次の候補に使える判断と保留理由を短く残し、同じ手で進まなければ探索方法を変える。厳密な比較実験は不要。
