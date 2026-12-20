# agent-learning

<!--
@dependency-start
contract skill
responsibility Routes private knowledge and feedback to the external log owner and applies selected behavior-learning decisions.
upstream design ../../documents/runtime/private-feedback-knowledge.md private log command and storage contract
upstream design ../../documents/operations/notes-lifecycle.md public failed verification and topic reuse
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/private_feedback.rs native private knowledge and feedback commands
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/behavior_event_assembly.rs runtime behavior evidence
@dependency-end
-->

## Reader Map

Use [log analysis](agent-log-analysis.md) for observed behavior, private feedback for corrections and private knowledge for reusable findings. User preferences require user evidence. Keep private text out of public sources/handoffs; [private log contract](../../documents/runtime/private-feedback-knowledge.md) owns storage and retention.

## Operating Route

- Find: `agent-canon k search --query <topic>`; check locator, storage state, revision and applicability. Use `k read <locator>` with `--show` only when necessary. Local content search uses `--content`; add `--history` for earlier versions. `k search --compare --query <text>` compares on one snapshot; check both routes' evidence against the claims.
- Save once: `f add <topic> --stdin` or `k add <topic> --stdin`, recording source, conditions, observation, conclusion and limits. Correct by new record with `--supersedes` or `--retracts`. Log actual use with `k use <topic>`; private skill candidates need the same digest applied in two distinct task scopes.

## Derived pages

Detect stale pages with `k wiki lint`, inspect sources with `k wiki read`. Update with `k wiki revise <page> --allow-source <locator>=sha256:<digest> --stdin` for each cited source and current `--base-revision`; check exact spans support claims. Read history via `--revision` or `--as-of`.

Read back the record and, for authorized delivery, its sync receipt. Promote using publishable evidence through the canonical owner.
