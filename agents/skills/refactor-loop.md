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

公開API、失敗時の挙動、状態遷移、利用側が依存する保証を保ち、変更の原因となる責務・依存を簡単にします。機能追加・公開API変更は合意の範囲内。

## 既存機能で置き換える

- 改名・移動・一括変換は既存の言語・ビルドツールを使います。意味を区別できる rename を選び、対象・差分・呼び出し元を確認します。非対応の言語・設定は個別に編集します。
- 同じ保証を標準ツールや既存機能が満たすなら、[RC-09](../../documents/design/responsibility-cleanup.md#duplicate-implementation-retirement) に従い、利用側を移行して専用経路を削除します。置換だけのための独自解析器・ラッパー・検査は増やしません。
- [責務と配置](code-decomposition.md)を確認します。C++ は[ビルド構成](../../documents/design/cpp-build-layout.md)と実際の CMake target で依存を確認し、ディレクトリ配置から推定しません。

## 移行と確認

[依存順](dependency-analysis.md#conditional-cross-module-resolution)を見て、公開ソースを必要とする利用側は source の検証・公開後に更新します。同時でなければ互換でない同じリポジトリの変更は検証可能な一単位にします。

[共通実装手順](../canonical/CODEX_IMPLEMENTATION.md#5-implementation)で生成物と利用側を更新し、通常入口と [既存レビュー](change-review.md#review-and-recheck)で保証を確認します。追加工程・専門家・全体検査は変更した保証または未解決のリスクが要求するときだけ。
