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

指定先の指示と README から目的と入口をつかみます。[同じ目的の作業](../../documents/operations/BRANCH_SCOPE.md)があれば、関連する Issue・PR・差分から最新の判断を引き継ぎます。

公開仕様と利用例から期待する結果を読み、入力、共通実装、出力、利用側をつなぎます。経路が分かれる箇所では、依存先の保証と利用側の仮定を実装やテストで照合します。食い違いは[原因調査](dependency-analysis.md#method)で追います。

全体調査では、索引と追跡ファイルを照合し、隠し設定や索引外の本文まで読みます。ビルドや CI から、各入口が共有する依存と検証範囲を確かめます。

## 再開と引き継ぎ

再開・圧縮後は、判断に必要な契約と根拠を復元します。最新の依頼と既存の成果から[残りの作業と参照先](task-routing.md#in-flight-skill-reads)を選びます。
