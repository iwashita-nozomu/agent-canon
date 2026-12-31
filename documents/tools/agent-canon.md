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

[コマンド一覧](README.md)から用途別の説明を参照できます。
`agent-canon <command> --help` が各コマンドの引数を示します。

## Agent loop trace export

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

## 下流リポジトリの検査

`agent-canon docs links --consumer` は追跡中の Markdown とリンク先を検査します。
`agent-canon docs check-bootstrap --source-policy PATH` はリポジトリ内の TOML をもとに Git のインデックスを照合します。
`source_name_pattern` はサブモジュールやリンク、`forbidden_paths` はパス全体、
`forbidden_path_fragments` はパスの一部、`references` はファイル内の参照を扱います。

[静的な配布物](export_static_seed.md)の検査には `--static-seed-consumer` を使います。
[Markdown の書式とリンク](../design/formatting.md#markdown-execution)はプロジェクトの設定に従います。
