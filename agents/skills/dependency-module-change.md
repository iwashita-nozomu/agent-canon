# dependency-module-change

<!--
@dependency-start
contract workflow
responsibility Uses Git dependency declarations and standard checkout operations for dependency changes.
upstream design ../../documents/rule/dependency-module-changes.md dependency and pin owner
upstream design ../../documents/rule/repository-topic-clone.md standard Git checkout procedure
downstream implementation ./catalog.yaml public skill discovery
@dependency-end
-->

## 手順

利用側が実際に読む checkout と依存宣言を照合します。既存の差分と pin 用の detached checkout は保持します。

- 公開済みの版で足りる場合は採用する commit を確認します。依存側の変更が必要なら[標準 Git](../../documents/rule/repository-topic-clone.md)で作業ブランチに PR base を取り込み、検証して公開します。
- submodule は `git config -f .gitmodules --get-regexp '^submodule\..*\.(path|url)$'` で確認し、初期化と相対 URL の解決には `git submodule update --init -- <path>` を使います。
- 版の固定がある場合は採用 commit を既存の manifest・lock・gitlink に反映します。

[利用側の検証](../../documents/rule/dependency-module-changes.md)を行い、採用 commit・変更箇所・実入力・結果と該当する依存 PR を既存の Issue/PR に残します。利用を終えた作業用 clone は片付けます。
