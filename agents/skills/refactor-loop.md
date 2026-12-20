# refactor-loop
<!--
@dependency-start
contract skill
responsibility Documents refactor-loop for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design structure-planning.md reusable refactor structure contract
upstream design dependency-analysis.md unified change-impact and repair-planning packet
upstream design tool-finding-report.md tool-based finding packet and prompt feedback loop
upstream design ../../documents/design/semantic-responsibility-contract.md semantic delta and verification-owner contract
upstream design ../../documents/design/responsibility-cleanup.md replacement retirement and necessary consumer migration
upstream design ../../documents/conventions/software-engineering-principles.md contract-first refactor precedence and abstraction admission
upstream design ./agent-orchestration.md write-capable handoff validation trust boundary and work-conservation owner
upstream design ../internal-routines/design-implementation-correspondence.md design read, clause fingerprint, and drift-block route
upstream design change-review.md evidence-driven review and recheck
@dependency-end
-->

## Purpose

利用者から見た挙動を保ちながら、呼び出し元を含む全体を単純にします。
変更前に、公開API、失敗時の挙動、状態の所有者と寿命を調べ、
[責務と依存関係](code-decomposition.md)から統合・分割・現状維持の根拠を示します。

## Procedure

1. 依頼全体に関係する実装と利用側を対応させ、既存の機能で満たせる部分を特定します。
2. [実装の共通手順](../canonical/CODEX_IMPLEMENTATION.md#5-implementation)で
   呼び出し元の移行と旧経路の削除をまとめます。生成物は正本から更新します。
3. [レビュー](change-review.md#review-and-recheck)では利用側の使いやすさ、
   依存方向、残った重複を見直します。想定と異なる影響や説明できない分岐が
   残れば、責務の置き方に戻ります。
4. 最終状態で保持する性質をまとめて検証します。結果が合わない場合と
   検証が届かない場合は、仮定と方法を見直します。

## Shared dependencies

公開版を参照する利用側は[依存モジュールの更新](dependency-module-change.md)に従います。
C++ は[ビルド構成](../../documents/design/cpp-build-layout.md)と実際の CMake
ターゲットから依存方向を確認し、テストと実験で製品のターゲットを共有します。
