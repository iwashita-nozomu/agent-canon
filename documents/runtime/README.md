<!--
@dependency-start
contract reference
responsibility runtime surface、profile、log archive の文書と機械可読契約の入口。
upstream design ../README.md documents 索引と正本境界。
@dependency-end
-->

# Runtime

この directory は AgentCanon の shared bootstrap runtime、profile、validation route、log
archive を扱います。親の root view、submodule、`.devcontainer/` projection は現行の
runtime surface ではありません。hooks、tools の実装は各 source directory が所有し、ここ
にはその責務を複製しません。

## 構成

- [bootstrap-runtime.md](bootstrap-runtime.md): shared tool runtime の人間向け規約。
- [runtime-profiles-and-check-matrix.md](runtime-profiles-and-check-matrix.md): profile と validation route。選択した検査の実行境界は [static-check](../../agents/internal-routines/static-check.md) を参照します。
- [runtime-log-archive.md](runtime-log-archive.md)、[runtime-log-archive-migration.md](runtime-log-archive-migration.md): log archive の契約。
- ログ項目を調べるときは、送出元の source に対象を絞って `rg -n --fixed-strings -- FIELD PATH` で項目を検索し、必要に応じて `git diff BASE HEAD -- PATH` で変更を確認します。別の一覧や基準ファイルは保存しません。

機械可読ファイルを編集した場合は、対応する runtime checker の所有範囲を確認します。
Private feedback and reusable knowledge are defined in
[`private-feedback-knowledge.md`](private-feedback-knowledge.md). Their body
and receipts belong to the private `agent-canon-log` remote, not this source
checkout.
