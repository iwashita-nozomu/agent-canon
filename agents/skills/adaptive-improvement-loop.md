# adaptive-improvement-loop
<!--
@dependency-start
contract skill
responsibility Documents adaptive-improvement-loop for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/design/responsibility-rationale.md existing-evidence reuse and validation-selection boundaries
@dependency-end
-->

## Procedure

全成果と採否条件を保ち、既存結果・前提と現在挙動から競合する説明を調べます。[数値手法](computational-optimization.md#method-choice)を確認し、[判断に必要な測定](experiment-lifecycle.md#method)だけ一変更ずつ追加します。説明と合わない結果が出たら再検討し、不要になった変更を除き、依頼した成果を確立したら終えます。

## Agent-path comparisons

版と実際の記録を照合し、挙動は[同条件の評価](empirical-prompt-tuning.md#workflow)、費用は[トークン計測](tokens.md)で比較します。判断と根拠は既存記録へ。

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

Do not count rows missing an event ID, timestamp or agent as evidence; these fields must come from the selected records. An empty projection does not establish coverage.
