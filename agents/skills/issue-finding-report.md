# issue-finding-report

<!--
@dependency-start
contract skill
responsibility Turns AgentCanon-owned defect evidence into investigative Issues and preserves clauses during Issue reorganization.
upstream design ../canonical/skills.md public Skill registry
upstream design ./agent-log-analysis.md structured runtime evidence
upstream design ./dependency-analysis.md cause and mechanism investigation
upstream design ./responsibility-cleanup.md responsibility and boundary units
upstream design ./pr-processing.md repository-qualified Issue identity and publication
upstream design ../../documents/runtime/private-feedback-knowledge.md private pending-Issue route
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs runtime archive state
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/issue_sync.rs Issue clause projection
downstream design ../../.codex/personal/skills/issue-finding-report/SKILL.md runtime discovery adapter
@dependency-end
-->

## Record a finding

Read the related Issues, PRs and current code. Connect the observed input,
expected behavior and actual result to the responsible component through
[diagnosis](dependency-analysis.md#method). Distinguish confirmed causes
from hypotheses and exclude private data.

## Reorganize Issues

Reuse the Issue that owns the same outcome. Split work with independent
owners or acceptance criteria. Keep every requested change traceable to
its destination and link dependencies.

## Publish and close

Use [PR processing](pr-processing.md#publication-boundary) for authorized
writes. Describe scope, cause, decision, revision, evidence and remaining
work. Link the branch or PR, including partial work. Verify the fix through
a controlled example or the public interface. Require deployment-specific
evidence only for an explicitly requested deployment. Close on the agreed
result and confirm the updated Issue.
