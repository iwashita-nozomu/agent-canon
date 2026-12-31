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

# Static Seed Export Contract

## 目的

AgentCanon maintainer は committed snapshot を一度 export します。Template maintainer は出力した
regular files を確認して commit します。Clone、bootstrap、CI、runtime は AgentCanon source、resolver、
updater、credential、network に依存せずその file を使います。Live integration は別の判断です。

## 正本

[`static-seed-allowlist.toml`](static-seed-allowlist.toml) が export できる全 path を定めます。
Exporter は同じ相対 path へ出力し、`agent-canon-static-seed.json` を添えます。Directory copy や
未登録 file の追加はしません。Consumer `AGENTS.md` の composition は別の owner に従います。

## Consumer-static role projection

Exporter は `agents/model_profiles.toml` を `consumer-static` mode で materialize します。生成 role
TOML では producer-specific path を閉じた `ConsumerStaticClauseProjection` に置換し、live instruction
と execution field は保持します。Parse と validation の細則は tool contract が所有します。

## 生成規則

Export は一つの local Git commit の tracked blob を読みます。書き込み前に allowlist 内の file と role
reference を検証します。Dirty worktree、remote、timestamp、environment path、random value は出力に影響しません。

## 出力

出力は allowlisted regular files と provenance file に限ります。File mode は `0644` です。Provenance
には schema、canonical repository identity、source commit を記録し、branch、remote、timestamp、sync
state は含めません。

## Source-free Consumer Validation

AgentCanon source を見せずに export または consumer root へ checker を実行します。

```bash
tools/bin/agent-canon docs check-bootstrap \
  --root <export-or-consumer-root> \
  --static-seed-consumer
```

Checker は出力 tree のみを読みます。Provenance と role reference を検証し、symlink、source import、
runtime tool、update state、network access、credential を seed から拒否します。

## 禁止 Surface

Allowlist 外は全て除外します。Source mirror、gitlink、updater state、test、report、note、hook、network
設定、credential、executable file を含めません。Path 追加には allowlist と consumer contract の変更が必要です。

## Consumer 取り込み境界

Review と commit 後は consumer が file を所有します。Clone、bootstrap、CI、runtime は再生成しません。
Live AgentCanon source または runtime integration には別の architecture decision が必要です。
Maintainer command は [Static Seed Export](../tools/export_static_seed.md) を参照します。
