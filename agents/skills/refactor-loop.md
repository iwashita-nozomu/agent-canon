# refactor-loop
<!--
@dependency-start
contract skill
responsibility Consolidates implementations and migrates consumers while preserving required behavior.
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

依頼の成果を起点に、公開入口から実際の利用側までをたどります。全体整理では
`git ls-files` と指定されたローカル状態から、正本、生成物、設定、利用側を照合します。
同じ判断が複数箇所にあるときは、変更後に全体の依存と保守箇所がどう変わるかで統合先を決めます。

## 既存機能で置き換える

残す API、状態遷移、副作用、失敗時の挙動を既存の実装や標準ツールが満たすか確かめます。
[責務と依存](code-decomposition.md)で統合と分割を選び、独立に変わる判断や共通の意味を持つ抽象は保ちます。
公開機能の変更は合意した範囲に限ります。

改名や移動には言語サーバーやビルドツールを使い、設定と呼び出し元まで追います。
C++ の依存は[有効な CMake ターゲット](../../documents/design/cpp-build-layout.md)、
数値補正は[元の式と保証](computational-optimization.md#remove-unsupported-stabilization)が根拠です。

## 移行と確認

[依存順](dependency-analysis.md#conditional-cross-module-resolution)に利用側を移し、
[旧実装と専用の補助を一緒に除きます](../../documents/design/responsibility-cleanup.md#duplicate-implementation-retirement)。
同時に変える必要がある箇所は一つの変更にまとめ、生成物を正本から更新します。
関連する移行には[文書の整理](document-canon-cleanup.md)、[環境の片付け](environment-maintenance.md#retiring-resources)、
[スキルの更新](README.md#updating-skills)を使います。

元の入口から組み合わせた結果を確かめ、[利用側から見直します](change-review.md#review-and-recheck)。
移行漏れや同じ判断の重複が残れば、統合先と依存関係を再検討します。
