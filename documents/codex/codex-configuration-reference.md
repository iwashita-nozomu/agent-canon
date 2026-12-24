<!--
@dependency-start
contract reference
responsibility Documents Codex Configuration Reference for this repository.
upstream design ../../ROOT_AGENTS.md template-root Codex runtime entrypoint
upstream implementation ../../.codex/config.toml shared project-scoped Codex config
upstream implementation ../../.codex/hooks.json hook-based runtime startup context
@dependency-end
-->

# Codex Configuration Reference

Project roles/settings: [config](../../.codex/config.toml); hooks: [registration](../../.codex/hooks.json) and [execution](../../.codex/README.md). Common instructions: [source](../../AGENTS.md) and [portable](../../ROOT_AGENTS.md); Skills: [discovery paths](../../agents/canonical/skills.md#skill-paths). CLI keys, precedence and flags: `$openai-docs` or the installed CLI help.

Keep user/device settings outside project configuration. Verify only changed behavior in its normal Codex route; `tools/bin/agent-canon codex-hook --contract` reports hook events and failure behavior.

## Hook Severity Policy

- Reserve `block` for deterministic, actionable high-confidence accident prevention where stopping is safer (e.g. obvious private/API keys). Dispatcher failure fails open except high-confidence secret and unauthorized destructive-Git decisions; local spool failure changes neither.
- Treat process/search/reuse/planning/review/style/structure/log/notebook/closeout findings as warning/evidence: address before closeout without disabling hooks. Publication, retired analyzers and workflow findings stay with their explicit tools/Skills/gates, not active hooks.
- Before adding prompt-only policy, choose the applicable checklist owner: checker, warning hook, closeout/PR gate, role TOML, or workflow eval.

Deprecated forwarders emit `*_FORWARDER=deprecated`, `*_FORWARDER_SEVERITY=fix-now`, caller chain and canonical route. The implementation owns detailed evidence fields.
