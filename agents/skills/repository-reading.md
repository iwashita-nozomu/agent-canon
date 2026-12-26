# repository-reading

<!--
@dependency-start
contract skill
responsibility Traces repository entry points, contracts and consumers for local and whole-repository requests.
upstream design ./README.md public skill maintenance
upstream design ../../documents/operations/BRANCH_SCOPE.md compatible work and branch selection
upstream design ../../ROOT_AGENTS.md task scope and authority
downstream implementation ../../.codex/personal/skills/repository-reading/SKILL.md generated discovery adapter
@dependency-end
-->

## 読む順序

指定先の指示と README から目的と入口をつかみます。関連 Issue の最新の判断から PR と作業中の差分をたどり、[同じ目的の作業](../../documents/operations/BRANCH_SCOPE.md)を引き継ぎます。

公開仕様と利用例から期待する結果を読み、入力、共通実装、出力、利用側をつなぎます。経路が分かれる箇所では、依存先の保証と利用側の仮定を実装やテストで照合します。食い違いは[原因調査](dependency-analysis.md#method)で追います。

全体調査では、索引と追跡ファイルを照合し、隠し設定や索引外の本文まで読みます。ビルドや CI から、各入口が共有する依存と検証範囲を確かめます。

## 再開と引き継ぎ

引き継ぐのは判断に必要な契約、根拠の版と場所、依存、読了範囲です。圧縮後は必要な正本を復元し、変更箇所と残りから続けます。Issue への進捗共有は [PR 処理](pr-processing.md)に従います。
