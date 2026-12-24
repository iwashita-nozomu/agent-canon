<!--
@dependency-start
contract reference
responsibility Defines AgentCanon issue templates and label taxonomy.
upstream design ../runtime/private-feedback-knowledge.md defines GitHub Issue authority and private packet transport.
downstream implementation ../../templates/documents/github/issue/agentcanon-maintenance.yml captures maintenance issues.
downstream implementation ../../templates/documents/github/issue/eval-capture.yml captures eval issues.
downstream implementation ../../templates/documents/github/pull-request/agent_canon.md links issue/eval closeout evidence.
@dependency-end
-->

# AgentCanon Issue Label Taxonomy

[The taxonomy TOML](issue-label-taxonomy.toml) owns lifecycle labels and remote catalog verification. Forms expose runtime profile, affected path/surface, validation/eval decision, rollback and closeout. A maintenance snapshot names the observation, reason, completed/ongoing/remaining work and any blocked operation plus evidence/unblock condition. Use `none` with reason for no blocker. This is evidence, not another status machine. Backfill existing issues when otherwise editing them; no history rewrite.

| Label | Meaning |
| --- | --- |
| `agent-canon` / `maintenance` | Shared source/runtime policy or operational maintenance |
| `agent-quality` / `eval` | Agent/role/route quality or eval case (or explicit rationale not evaluable) |
| `workflow` / `tooling` | Task/closeout workflow or tool/hook/checker/CLI/CI/catalog |
| `docs` / `github` / `mcp` / `submodule` | Documentation, GitHub automation, MCP, or pin/update/view propagation |
