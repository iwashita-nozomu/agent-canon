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

公開 API・失敗時の挙動・状態遷移・利用側の保証を保ち、責務を簡単にする。機能や公開 API の変更は合意範囲に限る。

## 既存機能で置き換える

- 行数は優先度の目安。実際の入口と指示の読み込み先を辿り、CI や内部の呼び出し元だけで未使用と判断せず、置換前に Issue で定めた入出力契約と確認済みの下流利用を照合する。
- 不要な経路は削除し、必要な機能には既存ツールを直接使う。表示と判定を分け、テスト専用処理は独立した判定根拠を保って本番から外す。
- 改名・移動は既存の言語・ビルドツールを優先し、影響範囲と差分を確認する。[責務と配置](code-decomposition.md)に従い、C++ は[ビルド構成](../../documents/design/cpp-build-layout.md)と実際の CMake ターゲットで依存を確認する。
- [RC-09](../../documents/design/responsibility-cleanup.md#duplicate-implementation-retirement) に従い、利用側を移して旧実装・登録・専用テスト・文書を揃えて除く。代替ラッパーや検査は増やさない。

## 移行と確認

- [依存順](dependency-analysis.md#conditional-cross-module-resolution)に従い、公開ソースを使う下流は検証・公開後に更新。同時変更が必要な利用側は同じ差分に含める。
- [共通実装手順](../canonical/CODEX_IMPLEMENTATION.md#5-implementation)で生成物を正本から更新。通常の入口で残す保証を確認し、未確認を[レビュー](change-review.md#review-and-recheck)に残す。追加検査は具体的なリスクに絞る。
- 並行作業は責務を分け、同じ起点から重複・積み上げを除いた純減を数える。判断の根拠と保留理由を短く残し、進まなければ探索方法を変える。厳密な比較実験は不要。
