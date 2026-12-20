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

Choose the record by its purpose. Use [log analysis](agent-log-analysis.md)
for observed behavior, private feedback for a correction and private knowledge
for a reusable finding. Keep private text out of public sources and handoffs.
The [private log contract](../../documents/runtime/private-feedback-knowledge.md)
owns storage and retention. A preference requires user evidence.

## Operating Route

Search existing topics with `agent-canon k search --query <topic>`.
Check the locator, storage state, revision and applicable conditions.
Use `k read <locator>` with `--show` only when the body is needed.
For local content search use `--content`, adding `--history` for earlier versions.
For a retrieval comparison, use `k search --compare --query <text>` on one
snapshot and check both raw and derived evidence against the underlying claims.

Capture the finding once using `f add <topic> --stdin` or `k add <topic> --stdin`.
Include its source, conditions, observation, conclusion and reuse limits.
Use a new record with `--supersedes` or `--retracts` for corrections.
Record actual use through `k use <topic>`. A private skill candidate requires
the same digest applied in two distinct task scopes.

## Derived pages

Use `k wiki lint` to find stale pages and `k wiki read` for their sources.
Use `k wiki revise <page> --allow-source <locator>=sha256:<digest> --stdin`
with each cited source and the current `--base-revision` for updates.
Check the exact source span and whether it supports each claim. Retrieve
historical versions by `--revision` or `--as-of`.

Read back the saved record. For authorized delivery, confirm that record's
sync receipt. Promote reusable guidance through its canonical owner using
publishable evidence.
