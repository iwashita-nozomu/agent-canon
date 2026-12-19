<!--
@dependency-start
contract policy
responsibility Documents レビュー文書の運用規約 for this repository.
@dependency-end
-->

# レビュー文書の運用規約

この文書は、コードレビュー報告、実装進捗報告、静的解析メモなどのレビュー成果物を対象にします。
レビュー文書を散在させず、Git 管理された補助資料として保つことを目的にします。

## この文書の読み方

- この文書は、レビュー文書の置き場所、命名、Git 管理、粒度、更新方針、
  禁止事項を定めます。
- 主な順路は、置き場所、ファイル名、Git 管理、文書の種類、内容の書き方、
  レビュー対象、粒度、更新方針、関連文書、禁止事項、検証です。
- review artifact を作る、移動する、またはレビュー対象を決めるときに読みます。
- 境界: レビュー文書の運用規約であり、個別レビューの判断内容そのものは
  各 review artifact が持ちます。

## 1. 置き場所

- レビュー文書はリポジトリ root の `./reviews/` に置きます。
- レビュー文書をリポジトリの root に直置きしません。
- `./reviews/README.md` を入口にし、深い階層へ入れません。
- 新規のレビュー文書は `./reviews/` に置きます。`./reviews/` 以外へ置くことを禁止します。

## 2. ファイル名

- 新規のレビュー文書ファイル名には、作成したエージェントまたはツールの識別子を必ず入れます。
- 新規のファイル名は `<TOPIC>__<agent>.md` に固定します。
- 現在有効なレビューであることを前面に出す場合に限り、`CURRENT_<TOPIC>__<agent>.md` を許可します。
- 例:
  - `LINEAROPERATOR_REVIEW__codex.md`
  - `TEST_GAP_ANALYSIS__codex.md`
  - `STATIC_ANALYSIS_NOTE__codex.md`
  - `CURRENT_REVIEW__codex.md`
  - `CURRENT_TEST_REVIEW__codex.md`
- 既存の歴史的文書は直ちに改名しません。今後追加する文書はこの規則に従います。

## 3. Git 管理

- レビュー文書は Git 管理します。
- 実装を伴うレビューでは、レビュー文書とコード修正を同じ branch 上で管理できます。
- ただし、レビュー文書だけでなく、対応した実コードの commit も別途残します。
- 過去のレビュー時点そのものは Git 履歴で追うことを前提にし、`reviews/` を履歴保管庫として使いません。

## 4. 文書の種類

- レビュー文書は次のいずれかの状態を先頭で明記します。
  - `Verified`: 現在のリポジトリ状態と整合している確認済み文書
  - `Working Note`: 作業途中のメモや provisional な所見を含む文書
- AI や外部ツールを使って作成した場合は、作成日と生成元を明記します。
- 新しい `Historical Artifact` は作りません。
- 過去時点のレビューを残したい場合でも、通常は別ファイルを増やさず Git 履歴で追います。

## 5. 内容の書き方

- レビュー文書は「何を見たか」「何を見つけたか」「何を修正したか」を分けて書きます。
- 実装済みと未実装を混ぜる場合は、状態を箇条書きで明示します。
- 現在の実装と一致しない可能性がある所見は、断定せず `Working Note` として扱います。
- レビュー文書から実装パスを参照できます。ただし、文書自体が単独でも読めるように保ちます。
- レビュー文書には対象の revision、範囲、判断とその根拠を記載します。
- 置換関係は、旧版も読まれる場合に示します。統合リスクや他の worktree の指摘は、対象 revision の所見と分けます。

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

- `reviews/` には、その時点で有効なレビューだけを残します。
- 再レビューしたら、既存のレビュー文書を更新して最新状態に合わせます。
- 役目を終えたレビュー文書は削除してよく、過去版は Git 履歴で追います。
- review directory 内に過去版を増やしません。
- `main` のコードが変わってレビュー結果が古くなったら、レビュー文書もそれに合わせて更新します。
- 更新時は、古い文章を抱えたまま追記して膨らませません。本文を整理して現在有効な状態だけを残します。
- 複数のレビュー文書を統合する場合は、残す側の文書に `Supersedes` / `Replaces` を書き、統合後に不要な文書は削除します。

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
