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

1. 確認するルート、適用指示、依頼、関連Issueを特定します。
2. README、索引、ビルド・ファイル一覧から入口を見つけます。全体調査では隠し設定や索引外も含めます。
3. 公開仕様、利用例、テスト、利用側から期待挙動と型・用語・有効域・状態・失敗時の保証を確認します。
4. 入出力をたどり共通実装と経路差を照合し、依存先の保証が利用側の仮定を満たすか、CI・テスト・環境が契約の何を確認するかを見ます。
5. 残る本文を読み、食い違いは [原因調査](dependency-analysis.md)で確かめます。

## 再開と引き継ぎ

会話に必要な契約、根拠の版・場所、依存と読了範囲を残します。圧縮・引継ぎ後は必要な正本を復元し、追加・変更・未読ファイルから続けます。ファイル一覧と本文の読了範囲を照合し、主要経路・根拠・制約を報告します。
