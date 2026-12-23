# Agent Communication Protocol
<!--
@dependency-start
contract agent-runtime
responsibility Documents Agent Communication Protocol for this repository.
upstream design ../README.md repository entrypoints
upstream design ../documents/design/request-intent-and-update-relation.md compact active-context and handoff projection
downstream design skills/agent-orchestration.md routes pre-edit investigation before path selection
downstream design skills/codex-task-workflow.md consumes pre-edit investigation and context capsules
downstream design skills/subagent-bootstrap.md consumes fresh subagent context capsules
downstream design TASK_WORKFLOWS.md routes active design packet ownership
downstream design skills/codex-task-workflow.md consumes the active design packet contract
@dependency-end
-->


## Native Collaboration

[構成済みの役割](canonical/CODEX_SUBAGENTS.md)とホストの native collaboration を使います。権限は利用者、担当・統合・検証・公開は親が調整し、判断は会話または既存のプロジェクト記録に残します。

## Pre-Edit Repository Investigation

分担前に[依頼の入口](canonical/CODEX_INTAKE.md#1-intake)で依存と競合する説明を調べ、境界を変える前提と根拠を共有します。実装判断は[設計の照合](canonical/CODEX_IMPLEMENTATION.md#design-integrity-gate)。

## Handoff Packet

Give the recipient the desired result, relevant source and assumptions,
allowed actions, protected paths, expected evidence and any explicit limits.
For writers, include the checkout and assigned paths. Preserve read-only roles.
Use [Luna settings](skills/direct-luna-communication.md) for Luna-specific fields.
Keep private data in its authorized environment.

### Checkout Identity Readback

Use the assigned checkout identity (directory, Git root, branch or detached
head, commit and repository). Refresh it after a checkout change or when
an operation depends on current state. Follow the [branch rules](../documents/operations/BRANCH_SCOPE.md)
for integration, publication and cleanup.

### Fresh Subagent Context Capsule

Include the full goal and the child's contribution, current decisions,
necessary contract excerpts, completed work, open dependencies and evidence
locations. On resumption, reconcile changes against the original request.
Preserve the user's latest corrections and compatible earlier requirements.

Return each Agent’s actual work, results and evidence in the existing handback; use the [contribution guidance](skills/academic-writing.md#ai-assistance).

## Review Decision Boundary

[レビュー](skills/change-review.md#review-and-recheck)は重要な指摘と根拠・影響した保証を返し、実装側が採用した指摘を修正し、親が全成果とコンポーネント間の影響を確認します。
