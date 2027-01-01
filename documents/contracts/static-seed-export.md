<!--
@dependency-start
contract reference
responsibility Defines static-seed contents, provenance, source-free consumer validation, and exclusions.
upstream design ../../README.md AgentCanon source and consumer distribution boundary
upstream design ./README.md parent-repository contract index
upstream design ./static-seed-allowlist.toml sole exact-path allowlist
downstream design ./template-bootstrap.md default source-free bootstrap contract
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/template_bundle.rs exporter and tree reader
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/docs.rs source-free consumer checker
downstream design ../tools/export_static_seed.md maintainer command and failure semantics
@dependency-end
-->

# Static Seed Export

`static-seed` は、[許可リスト](static-seed-allowlist.toml)にある通常ファイルを一つの Git コミットから取り出します。
出力先には同じ相対パスのファイルと、取得元を示す `agent-canon-static-seed.json` が入ります。
取り込んだ後は、利用側のリポジトリがその内容を管理します。

## Consumer-static role projection

[出力コマンド](../tools/export_static_seed.md)が読むのはコミットに保存されたロール設定です。
利用側専用の設定が必要な場合は、対象のコミットを作る前に `consumer-static` で生成します。

## Source-free Consumer Validation

```bash
agent-canon docs check-bootstrap --root <export-or-consumer-root> --static-seed-consumer
```

この検査は出力に含まれるファイルだけで、取得元とロールの参照を確認します。
配布対象は利用側で単独で読める設定に限定されます。
リンク、実行ファイル、更新用の状態、接続情報などを含む出力は検査でエラーになります。
