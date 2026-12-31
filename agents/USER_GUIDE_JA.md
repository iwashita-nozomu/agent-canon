<!--
@dependency-start
contract reference
responsibility Documents the Japanese user journey for the standalone AgentCanon runtime.
upstream design ../documents/runtime/bootstrap-runtime.md shared runtime guide
upstream implementation ../bootstrap.sh Host lifecycle entrypoint
downstream design ../documents/runtime/runtime-log-archive.md eval archive route
@dependency-end
-->

# AgentCanon 利用ガイド

[個人導入](../README.md#quick-install)で、Codex の共通指示とスキルを利用できます。
設定の参照先は[導入先一覧](../README.md#source-and-artifact-boundary)にあります。

## ツールの利用

```bash
agent-canon --version
agent-canon --help
```

[用途別のツール](../documents/tools/README.md)は担当する環境で実行します。
プロジェクトのビルドや実験はそのプロジェクトの入口を使います。

## 更新と削除

```bash
./bootstrap.sh --control-parent-root "$HOME" update
./bootstrap.sh --control-parent-root "$HOME" status
./bootstrap.sh --control-parent-root "$HOME" uninstall
```

[自動更新](../documents/runtime/bootstrap-runtime.md)と [Eval の保存](../documents/runtime/runtime-log-archive.md)はホストが担当します。
`uninstall` は AgentCanon 管理のリンクと定期実行設定を外します。

開発時は [AgentCanon の変更手順](skills/agent-canon-update.md)を参照してください。
