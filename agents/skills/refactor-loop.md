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

公開挙動を保ち、変更の原因になっている責務・依存の単位を簡単にする。
変更する責務、残す API・失敗時の挙動・状態遷移、利用側が必要とする保証を先に特定する。
機能追加や公開 API の変更は、合意された範囲でのみ行う。

## 既存機能で置き換える

- 改名は、既存の言語サーバーやエディタの意味を区別できる rename を選ぶ。
  移動や大量変換も、既存の言語・ビルドツールが処理できる範囲はそれに委ねる。
  適用前に対象を絞り、差分と呼び出し元を確認する。対応しない言語や設定ファイルは個別に編集する。
- 既存ライブラリや標準ツールが同じ挙動を満たすなら、専用実装を残さず置換する。
  [RC-09](../../documents/design/responsibility-cleanup.md#duplicate-implementation-retirement)
  に従い、実際の利用側を移してから旧経路を消す。新しい解析器、ラッパー、検査を
  機械的な置換だけのために追加しない。
- 責務・配置は [code-decomposition](code-decomposition.md) に従う。
  C++では[選択中のビルド構成](../../documents/design/cpp-build-layout.md)と実際の
  CMakeターゲットを確認し、ディレクトリ配置から依存方向を推定しない。

## 移行と確認

- 共有ソースと利用側を変える場合は、既存の[依存順](dependency-analysis.md#conditional-cross-module-resolution)に従う。
  公開済みのソースを必要とする利用側は、ソース検証・公開後に更新する。
  同時でないと互換性を保てない同一リポジトリ内の変更は、一つの検証可能な単位にする。
- [共通の実装手順](../canonical/CODEX_IMPLEMENTATION.md#5-implementation)を使い、
  生成物は正本から更新する。変更した経路を通常の入口で実行し、残す保証と利用側を
  [既存のレビュー](change-review.md#review-and-recheck)で確認する。
  追加の工程、専門家、全体検査は、変更した保証や未解決のリスクが必要とするときだけ選ぶ。
