# adaptive-improvement-loop
<!--
@dependency-start
contract skill
responsibility Documents adaptive-improvement-loop for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/design/responsibility-rationale.md existing-evidence reuse and validation-selection boundaries
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/workflow_selection_eval.rs current prompt-level route evaluation
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/compare_agent_run_paths.rs current monitoring-path summary comparator
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/token_footprints.rs current Codex token comparison
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/export_agent_loop_traces.rs read-only selected-run hook trace projection
@dependency-end
-->


## Purpose

実験、調査、チューニング、比較検証をまとめて回しながら、改善 backlog を iteration 単位で
扱う outer loop を定めます。各変更はその責務を持つ owner の実装・検証 route に委譲します。

## Use When

- benchmark を見ながら複数回の改善 iteration を回したい
- 1 回の change で終わらず、調査、run、report、次の tuning を継続させたい
- 「どれが効くか未確定」の探索的改善を、decision state 付きで進めたい
- tuning、protocol refinement、code change を同じ umbrella loop で扱いたい

## Core References

- [agents/skills/research-workflow.md](research-workflow.md)
- [agents/skills/experiment-lifecycle.md](experiment-lifecycle.md)
- [agents/skills/comprehensive-development.md](comprehensive-development.md)
- [agents/skills/codex-task-workflow.md](codex-task-workflow.md)

## Procedure

対象の改善目標と、合意済みの終了条件を確認します。探索の停止条件は各試行の判断に使い、
未確定の原因は実装前に調べます。`dependency-analysis`
または `change-review` は、依存や実装責務が選択に影響するときに使います。

数値の改善では、[Before optional changes](computational-optimization.md#before-optional-changes)
に従って、合意済みの基本実装の数値・失敗を先に確認します。最初の結果前に任意策を混ぜず、
有効な既存baselineは再利用し、実行保留・不能なら未観測と残して推測のtuningを足しません。
直前のrunやreviewが次の判断を支える場合は再利用します。追加実行やreviewは、既存結果にない観測が
次のactionを変え得る場合だけ選びます。

各意味のある変更・比較は、解釈可能な単位と run identity で記録し、選択された owner
route で実行します。結果から改善、反証、追加調査、
report 更新、次の変更、または停止を選び、未解決事項を残す場合は理由を記録します。
iteration 数や run status だけでは完了を示しません。

次の反復が必要なときは、直前の検証・review・closeout を読み返し、再利用できる証拠を
引き継ぎます。commit / push は各 owner の task scope が要求するときにだけ扱います。

## Iteration Record

同じ record で反復を追う場合は、objective、変更/run identity、evidence、decision、次の action
または stop reason が後から読み取れるようにします。task に backlog がない場合は新しく作らず、
behavior/eval/path/token evidence とその command/schema は各 owner に委譲します。

## Agent-path comparisons

When a selected change merges, folds, or turns a subagent into a tool, use the
upstream [single-agent-loop kit](https://github.com/anthropics/single-agent-loop-kit/tree/c437962)
as an optional comparator at its pinned reference commit `c437962`. It has no
versioned release and is described by its authors as a reference implementation;
use its scripts as supplied, without vendoring a second evaluator.
[`compare.py`](https://github.com/anthropics/single-agent-loop-kit/blob/c437962/skill/scripts/compare.py)
reads one `results.jsonl` row per task/repetition: task ID, `rep`, `grade`, and
optional latency, model-call, input/output-token, `by_agent`, and `actions`
fields. The grade is the selected quality measure, `by_agent` reports which
agents ran, and `actions` reports writes. Use identical frozen task conditions
across variants; treat missing fields as not measured, review tasks present in
only one variant, and do not infer cost without supplied prices. The existing
[`compare-agent-run-paths`](../../tools/runtime/dispatch/agent-canon/src/compare_agent_run_paths.rs)
reads the `workflow_monitoring.md` route summary and does not replace this
task-level trace comparison. Use
[`compare-codex-token-footprints`](../../tools/runtime/dispatch/agent-canon/src/token_footprints.rs)
for the existing Codex-session token measurements when those are the selected
source.

The native [`workflow_selection_eval`](../../tools/runtime/dispatch/agent-canon/src/workflow_selection_eval.rs)
checks route selection against expected and forbidden workflow/Skill/tool
signals. It remains useful for routing, but it does not measure live handoffs,
final writes, or the result at the end of an agent chain.

[`chain_coverage.py`](https://github.com/anthropics/single-agent-loop-kit/blob/c437962/skill/scripts/chain_coverage.py)
compares production traces with `by_agent` sets in the baseline results. A
covered chain means only that an evaluation task called every agent in that
trace's set; it does not establish call order, handoff contents, or final side
effects. Read each covering task's independent oracle to ensure it checks the
last agent's result and every fact that needed to survive the handoff. A
missing chain, missing `by_agent`, or incomplete task remains a gap, not a
passing comparison.

Project a selected run's existing hook events with the native read-only adapter
and redirect its JSONL stdout into the external runtime before calling
`chain_coverage.py`:

```bash
agent-canon export-agent-loop-traces \
  --root <agent-canon-source> \
  --runtime-root <external-runtime-root> \
  --events-dir <runtime-relative-posttooluse-dir> \
  --trace-id <task-id-and-repetition> \
  --codex-trace-key <key-from-that-run> \
  > <external-runtime-root>/traces.jsonl
```

Select one task/repetition's event directory at a time and retain its stable
run ID. The adapter accepts only completed `PostToolUse` invocations; missing
trace keys or agent identities fail closed. If the selected run has no completed
subagent event, the export is unmeasured for chain coverage. Never group a
whole multi-task session under one trace ID, since that would make unrelated
agents appear in the same chain.

## Boundary

- 外部調査そのものは `literature-survey` を追加します。
- 単一 run の実行と rerun 分岐は `experiment-lifecycle` を使います。
- repo-wide な feature delivery には使わず、`comprehensive-development` と
  `codex-task-workflow` の implementation route を使います。
- role selection と applicable role guidance は `$agent-orchestration` と
  `agents/task_catalog.yaml` が所有します。実際の concurrent runtime limits は
  configured native runtime が所有し、この skill は workflow capacity budget を導出しません。
  この skill は選択済み role を利用し、role list や重複判定を再定義しません。
- behavior event / calibration は `$agent-learning`、登録済み eval と duplicate audit は
  `$agent-eval-accumulation`、token / path comparison は `$tokens` に委譲します。
  この skill は返された evidence の iteration 解釈と
  next action だけを所有します。

## Iteration Closeout

反復を閉じるときは、改善・未改善、得た学び、未解決事項、次の backlog item または
stop reason を既存の decision/next-action record に残します。role、評価 producer、runtime
feedback、artifact 配置は各 owner に委譲します。
