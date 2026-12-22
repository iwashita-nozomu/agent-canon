<!--
@dependency-start
contract policy
responsibility Documents レビュー文書の運用規約 for this repository.
@dependency-end
-->

# レビュー文書の運用規約

この文書は、コードレビュー報告、実装進捗報告、静的解析メモなどのレビュー成果物を対象にします。
レビュー文書を散在させず、Git 管理された補助資料として保つことを目的にします。

## 1. 置き場所

レビュー文書は root の `./reviews/` に置き、`./reviews/README.md` を入口にします。root 直置き・深い階層・他の置き場を使いません。

## 2. ファイル名

新規ファイルは作成エージェント/ツールを含む `<TOPIC>__<agent>.md` とします。有効なレビューの強調時のみ `CURRENT_<TOPIC>__<agent>.md` を許可します。既存の歴史的ファイルを直ちに改名しません。

## 3. Git 管理

Git 管理し、同じ branch でレビュー結果と実装を扱う場合もコードの commit を残します。過去版は Git 履歴で追います。

## 4. 文書の種類

現在の revision で確認済みなら `Verified`、暫定所見なら `Working Note` を先頭に記載。AI/外部ツールを使った場合は日付と生成元を明記し、新しい `Historical Artifact` は作りません。

## 5. 内容の書き方

対象 revision、範囲、調査、所見、修正、判断根拠を分け、実装済みと未実装を明示します。必要なコードを参照しながら文書単体でも読めるようにします。旧版も読まれる場合は置換関係を書き、統合リスク・別 worktree の所見を対象 revision の事実と混同しません。

## 6. レビュー対象の基準

- 依頼された対象 revision と差分から始めます。別 worktree は統合判断や回帰に関係する場合だけ確認します。
- 未統合の worktree の状態を、対象 revision の事実として扱いません。

## 6.5 Full-Repo Review と Diff-Check 独立性

- 検証範囲と独立レビューは [検証の指針](../../agents/canonical/CODEX_COMPLETION.md#6-validation) と依頼から選びます。
- 全体監査は依頼された場合か、変更契約や統合リスクが対象をまたぐ場合に行います。
- 修正後は [対象を絞って再確認](../../agents/skills/change-review.md#review-and-recheck) します。

## 7. 粒度

- 所見を判断するのに必要な箇所だけ同じ粒度で確認します。重なる書込み、API、検証結果の不一致は実際に関係する範囲で扱います。

## 8. 更新方針

最新の有効な所見だけを残し、再レビューや main 変更時には既存文書を更新します。統合時は残す文書に `Supersedes` / `Replaces` を示し、不要な履歴文書は削除します。

## 9. 関連文書

- 実験結果のような生成物は `./reviews/` ではなく `experiments/.../results/` で管理します。
- 実験環境の運用ルールは [coding-conventions-experiments.md](coding-conventions-experiments.md) に書きます。
- プロジェクト全体の branch / worktree 運用は [coding-conventions-project.md](coding-conventions-project.md) に書きます。

## 10. 禁止事項

- `reviews/` 以外へ新規レビュー文書を置くことを禁止します。
- `main` と worktree の指摘を同じ事実として混ぜることを禁止します。
- review directory を履歴保管庫として使うことを禁止します。

## 11. 検証

- この文書の規範表現、禁止表現、検証経路は `agent-canon check-convention-compliance` で確認します。
