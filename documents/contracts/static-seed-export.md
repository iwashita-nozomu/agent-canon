<!--
@dependency-start
contract reference
responsibility Defines static-seed ownership, producer input/output, source-free consumer validation, and forbidden surfaces.
upstream design ../../README.md AgentCanon source tree and consumer distribution boundary
upstream design ./README.md parent-repository contract index
upstream design ./static-seed-allowlist.toml sole exact-path allowlist for default consumers
downstream design ./template-bootstrap.md default source-free bootstrap contract
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/template_bundle.rs committed-tree static-seed exporter and tree reader
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/docs.rs `docs check-bootstrap` source-free consumer structure checker
downstream design ../tools/export_static_seed.md maintainer commands and failure semantics
downstream implementation ../../tests/agent_tools/test_export_static_seed.py producer determinism and exclusion tests
downstream implementation ../../tests/tools/test_check_bootstrap_docs.py source-hidden consumer and bootstrap regression tests
@dependency-end
-->

# Static Seed Export Contract

## 目的

AgentCanon maintainer は committed snapshot を one-way export し、template maintainer
は provenance 付き regular file をレビュー・commit します。Clone、bootstrap、CI と runtime
はそこを直接読み、source、CLI、resolver、updater、認証や network を要求しません。
Live integration は別の明示契約です。

## 正本

[Allowlist](static-seed-allowlist.toml) の exact path（`.codex/config.toml` と role TOML）
を [template-bundle export](../tools/agent-canon.md) で同じ path に出力。glob、directory copy、
fallback、暗黙追加は不可。消費側 [AGENTS.md](../../AGENTS.md) は
[ROOT_AGENTS.md](../../ROOT_AGENTS.md) と固有指示を別に合成した tracked file。Source、
symlink、runtime 参照と共に seed に含めません。

## Consumer-static role projection

`agents/model_profiles.toml` を `consumer-static` mode で materialize し、
`generated_role_view_v2` の TOML だけで producer path を source-neutral な
`ConsumerStaticClauseProjection` の閉じた obligation へ置換します。Live instructions、
実行 field、`agents/agents_config.json` は不変。コメントは schema/digest のみ。

Exporter/checker は parsed TOML key/value を case-normalized exact prefix で検査し、
`agents/skills/`、`agents/model_profiles.toml`、`tools/agent_tools/`、`../../agents/`、
`../../tools/` を除外（comment は runtime 値ではありません）。Prose keyword 判定なし。
secret/network/updater byte と禁止 key の検査は維持。
実行は [Static Seed Commands](../tools/export_static_seed.md)。

## 生成規則

[Export command](../tools/export_static_seed.md) に source commit と新規出力 directory を
指定します。Local Git の単一 commit から allowlist と mode `100644` の tracked blob を
読み、全 file と role reference を検証後に regular file を書きます。Dirty worktree、
remote、時刻、環境固有 path、乱数は plan、出力や provenance に入りません。

## 出力

Allowlist と `agent-canon-static-seed.json` のみ。全て mode `0644` の regular file。
Provenance は schema、canonical repository identity、source commit のみで、時刻、
branch、remote、latest、同期状態、履歴を記録しません。

## Source-free Consumer Validation

export 後または consumer migration fixture では、AgentCanon source を不可視化して次を実行します。

```bash
tools/bin/agent-canon docs check-bootstrap \
  --root <export-or-consumer-root> \
  --static-seed-consumer
```

checker は AgentCanon module や source resolver を import せず、出力 tree だけから次を確認します。

- provenance key、repository identity、source commit object ID
- `.codex/config.toml` と全 role file が non-symlink regular file であること
- role reference が `.codex/agents/<same-role>.toml` へ閉じ、未参照 role がないこと
- live checkout、runtime tool、update/sync state が存在しないこと
- seed payload に resolver、updater、network、source path marker がないこと

## 禁止 Surface

allowlist、exporter、consumer checker は次を拒否します。

- live AgentCanon checkout、gitlink、symlink、source mirror
- AgentCanon CLI、dispatcher、source resolver、updater、latest checker
- update/sync transaction state と source manifest
- AgentCanon 内部の tests、notes、memory、evidence、reports、issues
- hook、MCP、command、URL、network access を構成する TOML key または内容
- token、credential、private key、checkout secret を示す path または内容
- allowlist にない tracked file、重複 path、非正規相対 path、実行可能 file

## Consumer 取り込み境界

Consumer がレビュー・commit 後の file を所有し、上流への link/runtime import は持ちません。
自動 publish/同期、registry、package manager、bot は対象外。明示的な root composition
では base/specific/output、source commit と入力 byte digest を marker に記録し、無印・
partial marker・symlink を上書きしません。

Migration 順: producer と consumer contract の確定 → live source/投影を外し seed を regular
file 化 → project 所有の Makefile/CI/Docker へ → source-hidden bootstrap/fresh-clone
acceptance。途中の互換 symlink、vendor runtime、updater は不可。
