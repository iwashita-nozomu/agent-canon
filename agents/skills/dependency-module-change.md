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

採用する commit と実際の入力の管理は [依存モジュール変更規約](../../documents/rule/dependency-module-changes.md) が正本です。

1. manifest・lock・gitlink と実 checkout を照合します。`.gitmodules` は `git config -f .gitmodules --get-regexp '^submodule\..*\.(path|url)$'`、初期化や相対 URL 解決は `git submodule update --init -- <path>`、実 URL は checkout の `git remote get-url origin`。
2. 公開済み revision の採用は commit 確認のみで、依存側の branch・base 取込み・PR は不要。依存側を直す場合だけ [標準Git](../../documents/rule/repository-topic-clone.md)で作業し、正しい PR base を取り込んで検証・公開します。利用者差分と pin 用 detached checkout を保持します。
3. 採用 commit を既存 pin に反映し、consumer の実入力・検証を照合。既存 Issue/PR に commit、path、実入力、結果、該当する依存 PR を記録し、不要になった作業 clone を片付けます。専用 URL parser・marker・cleanup proof は不要です。
