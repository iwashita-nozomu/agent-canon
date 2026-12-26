<!--
@dependency-start
contract reference
responsibility Documents the unified Rust CLI surface and selected command contracts.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/docs.rs implements source-free bootstrap and consumer link checks.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/docs.rs implements the native exact duplicate-design route.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/config.rs implements the lifecycle-only TOML context projection
downstream design ../../agents/skills/md-style-check.md routes Markdown style work to this tool.
@dependency-end
-->

# agent-canon CLI

The native CLI covers deterministic tools; see `tools/bin/agent-canon docs -h` for documentation options. Host lifecycle uses `codex-config` to project two context defaults, preserving TOML format through stdin/stdout and host atomic replacement; it is not a separate configuration route.

## Reader Map

[Task routing](route.md) owns prompt selection; the commands here cover native documentation, adopted roles and evidence projections.

## Commands

```bash
tools/bin/agent-canon docs -h
tools/bin/agent-canon docs links --consumer [--root <path>]
tools/bin/agent-canon docs check-bootstrap [--root <path>] [--static-seed-consumer | --source-policy PATH]
tools/bin/agent-canon template-bundle export --source-root <root> --source-ref <commit-ish> --profile static-seed --output <directory>
tools/bin/agent-canon template-bundle committed-tree --source-root <root> --source-ref <commit-ish>
tools/bin/agent-canon evaluate-codex-agent-roles --root <root> --runtime-root <external-root> --run-id <id> --accumulate
tools/bin/agent-canon evaluate-codex-agent-roles --root <root> --generate-role-views [--projection live|consumer-static]
tools/bin/agent-canon evaluate-codex-agent-roles --root <root> --check-role-views [--projection live|consumer-static]
tools/bin/agent-canon skill-shim-materializer {materialize,readback} --root <root> --all
agent-canon codex-config --source-config <read-only-source-config>
```

Templates print canonical bytes to stdout; role/workflow evals capture only to the external runtime. Skill shim operations use catalog-backed native v3 materialization, scoped write/readback only.

### Agent loop trace export

For a selected historical trace comparison, read only explicitly selected regular local archived hook event files from that task's authorized runtime, never a global session glob. Project completed invocations only (canonical UTC timestamps); repeated identical event IDs contribute once. Keep conflicts or absent trace data unmeasured. Output only the three analysis fields:

```bash
jq -c -s --arg key "$trace_key" --arg trace "$trace_id" '
  [.[] | select(.schema=="agent-canon.behavior-event.v1" and
    .record_kind=="behavior_event" and .hook_event_name=="PostToolUse" and
    .subagent_invoked==true and .codex_trace_key==$key and ($key|length)>0) |
    {id:.event_id, ts:.timestamp, agents:(if (.subagent_targets // [] | length)>0
      then .subagent_targets else [.subagent_target // .subagent_agent_type] end | unique)} |
    if (.id|type=="string" and length>0) and (.ts|type=="string" and endswith("Z"))
      and (.agents|length>0 and all(.[];type=="string" and length>0))
    then . else error("incomplete selected event") end] |
  group_by(.id) | map(unique | if length==1 then .[0] else error("conflicting event identity") end) |
  sort_by((.ts | sub("Z$";"")), .id)[] | . as $e | .agents[] |
  {trace_id:$trace, agent:., ts:$e.ts}' "$event_file" # add selected files explicitly
```

Compare the recorded agent names with the baseline `by_agent` labels. An empty projection leaves coverage unknown.

Ordinary Markdown checks, formatting and link repairs use [native tools](../design/formatting.md#markdown-execution) directly.

`docs check-bootstrap --static-seed-consumer` checks the selected exported/source-hidden tree without resolving AgentCanon source. See [static seed](export_static_seed.md#validate-a-source-free-consumer).

## 下流リポジトリの検査

製品のビルド環境から独立して、インストール済みのネイティブCLIを対象リポジトリに向けます。
`docs links --consumer` はGit管理下のMarkdownを確認します。ローカルリンクが
リポジトリ内に解決することを既存のMarkdown解析で確かめ、`lychee` で確認します。
実験の CMake 登録と検証はプロジェクトが所有します。

GitHub Actions は対象リポジトリの設定を使って `actionlint` を直接実行します。

`--source-policy` は対象リポジトリ内のTOMLを読み、Gitインデックス内の持ち込みを検査します。
`source_name_pattern` はsubmodule記述、gitlinkの名前、symlinkの名前と指す先を照合する正規表現です。
`forbidden_paths` は exact file/directory、`forbidden_path_fragments` は部分文字列。`references` に対象 path・許可する個別 file・禁止文字列を置きます。書式の例は `source-policy.toml` の owner に従います。実験と製品の実行は対象プロジェクトが担当します。

`template-bundle export --profile static-seed` は許可リストの committed bytes、`committed-tree` は解決した commit と全 tree entries を返します。[検証の設計](../../agents/skills/test-design.md) と [routing](route.md) は各 owner を参照してください。

## Link repair and source mutation

Use `git grep` or `rg` to find the intended target, edit only authorized paths and inspect the diff. Run the relevant native [Markdown/link checks](../design/formatting.md#markdown-execution) afterward. Never guess a target from a filename or mutate files outside the approved scope.
