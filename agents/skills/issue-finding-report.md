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

Read related Issues, PRs and code. Use [diagnosis](dependency-analysis.md#method) to link observed input, expected and actual behavior, and owner. Distinguish causes from hypotheses; exclude private data.

## Reorganize Issues

Reuse the Issue for the same outcome. Split independent work with different owners or acceptance criteria; preserve every clause and dependency link.

## Publish and close

Publish only by the authorized [PR route](pr-processing.md#publication-boundary). Record scope, cause, decision, revision, evidence and remaining work; link progress.
Verify through a controlled example or public interface. Add deployment evidence only if requested, and read back the agreed closeout.
