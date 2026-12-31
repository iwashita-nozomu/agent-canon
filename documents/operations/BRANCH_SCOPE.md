<!--
@dependency-start
contract workflow
responsibility Documents AgentCanon branch scope, commit scope, and publication decisions.
upstream design README.md durable document index
upstream design ../../agents/canonical/CODEX_COMPLETION.md selected completion route
upstream design ../rule/repository-topic-clone.md standard Git checkout operations
upstream design ../rule/dependency-module-changes.md dependency source and consumer adoption
downstream design ../../agents/canonical/CODEX_WORKFLOW.md consumes commit correctness closeout contract
downstream design ../../agents/skills/agent-canon-update.md consumes branch and publication scope
downstream design ../../agents/skills/pr-processing.md exposes PR merge scope review
@dependency-end
-->

# Branch Scope と Git ワークフロー

この文書は AgentCanon の branch、commit、PR の scope と公開判断を定めます。
checkout の作成・再利用・統合・片付けは[標準 Git 手順](../rule/repository-topic-clone.md)、
依存 checkout の扱いは[依存変更手順](../rule/dependency-module-changes.md)、完了は
[所定の完了経路](../../agents/canonical/CODEX_COMPLETION.md#completion-readiness)に従います。

## 1. 基本方針

独立した設計目的は別の branch / PR にします。作業中に scope が広がったら、追加編集前に
会話または Issue の範囲を更新するか、変更を分けます。main は統合先です。既存の差分、
commit、生成物、実験結果は所有者と保存先を確かめて保持します。

## Git 状態の保全と整合性

開始・再開・統合・公開前に、対象 checkout の branch、HEAD、変更、未解決 index と進行中の
Git 操作を確認します。clean でないことだけを異常とみなしません。作業者、他者、由来不明の
変更を区別し、由来不明の変更や履歴を reset、restore、clean、stash、force push で隠しません。
自分が作った不整合は担当範囲で修復し、他者の未解決操作や不明な変更は保持して owner に渡します。

提出時は合意した scope、最終 tree、残す差分、検証結果、公開先を照合します。未解決事項が
あれば対象、観測、保存先、次の担当を報告します。GitHub の読戻しだけで手元の状態を保証しません。

## 2. branch 名

AgentCanon の作業 branch は Issue 番号を含む、目的の分かる名前にします。結果 branch は
`results/<topic>` とします。branch 名を変える既存の owner 契約がある場合はそちらを保ちます。

## 3. Scope の固定

作業の目的と範囲は会話または Issue に置きます。`WORKTREE_SCOPE.md` と旧 `scope_file` は
権限源ではありません。継続実験は既存の experiment owner が定める registry と topic note を
使い、source、実験結果、論文、archive の保持は[実験結果保持](../experiments/result-log-retention-and-visualization.md)に従います。

### Experiment topic branch scope

実験 topic の base、結果、archive の扱いは[実験結果保持](../experiments/result-log-retention-and-visualization.md)に従います。

### Workspace と依存 checkout の確認

依存を使う作業では、consumer が宣言し実際に読む入力を確認します。開発用 clone と consumer
checkout を区別し、exact pin を使う consumer は[依存モジュール変更手順](../rule/dependency-module-changes.md)
に従います。依存宣言のない consumer に pin、validator、台帳を追加しません。

## 4. コミット・プッシュ

同じ目的に必要な実装、呼出元、旧経路の削除、文書、選択した検証を一つの PR に揃えます。
独立して採否できる変更や別 owner の公開先は分けます。小さな commit を作るためだけの互換層や
仮実装は残さず、関連する退役処理を同じ変更に含めます。

### 範囲分割契約

[調査から導いた変更方針](../../agents/canonical/CODEX_IMPLEMENTATION.md#design-integrity-gate)に沿い、
レビュー可能な scope で commit します。AgentCanon と親レポは owner と公開先ごとに分けます。

### 依存から決めるコミット計画

完成状態と公開契約から変更順を決め、実装、利用側、宣言依存、生成物、検証、文書を一緒に扱います。
移行の途中だけに必要な API や経路は最終状態に残しません。

### Commit Correctness Contract

最終 tree と宣言された入力に対する検証結果を報告します。未実行・失敗を成功扱いせず、
競合解消などで意味が変わった範囲だけを再検証します。中間 commit や SHA だけの変化を理由に
同じ検証を繰り返しません。

公開が許可されている場合は `git push -u origin <branch>` を使い、remote の branch、head、
実差分を読み戻します。push に失敗しても commit は保持し、失敗した操作を報告します。

## 5. Conflict 解決と merge / rebase

必要な統合だけ行い、状態と文脈を保つ merge を基本とします。削除との modify/delete では
意図した削除を維持し、必要な修正を移行先へ反映します。統合後は構成と旧経路が戻っていない
ことを対象の diff と tree で確認します。main の履歴だけを合わせる統合は行いません。

## 6. 削除前チェック

checkout、branch、結果をそれぞれ別の保存先と利用状況で判断します。exact path / ref が不要で、
必要な変更と結果を保持できた場合に限り、[標準 Git 手順](../rule/repository-topic-clone.md#クリーンアップ)
で片付けます。legacy scope や note の知見は既存の作業結果へ移します。
