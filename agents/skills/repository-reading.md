# repository-reading

<!--
@dependency-start
contract skill
responsibility Defines dependency-aware whole-repository reading and accounts for unread content.
upstream design ./README.md public skill maintenance
upstream design repo-onboarding.md repository entry and continuation evidence
upstream design ../../ROOT_AGENTS.md task scope and authority
downstream implementation ../../.codex/personal/skills/repository-reading/SKILL.md generated discovery adapter
@dependency-end
-->

## 読む順序

1. 対象のルートと適用指示、依頼、関連Issueを確認します。
2. README、索引、ファイル一覧、ビルド設定から主要機能と入口を把握します。
   全体調査では隠し設定や索引外のファイルも含めます。
3. 公開仕様、利用例、テストと呼び出し元から、期待する挙動を把握します。
4. 共通の型、用語、データの有効域、状態の所有者と失敗時の保証を読みます。
5. 入力から出力まで各経路をたどり、共通実装と経路ごとの差を確認します。
6. 内部実装と依存先を読み、提供側の保証が利用側の仮定を満たすか照合します。
7. テスト、CI、実行環境が確認する性質を仕様と照らします。
8. 残りの本文を読み、当初の理解と照合します。食い違いは
   [原因調査](dependency-analysis.md)に従って確認します。

## 再開と引き継ぎ

判断に必要な契約本文、根拠の版・場所、依存関係、読了範囲を現在の会話に保ちます。
圧縮や引き継ぎの後は、必要な契約を対応する正本から復元し、追加・変更された
ファイルと読み残した本文から続けます。ファイル一覧と本文の読了範囲を照合し、
主要経路、根拠、残る制約を報告します。
