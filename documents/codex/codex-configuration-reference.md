<!--
@dependency-start
contract reference
responsibility Documents Codex Configuration Reference for this repository.
upstream design ../../ROOT_AGENTS.md template-root Codex runtime entrypoint
upstream implementation ../../.codex/config.toml shared project-scoped Codex config
@dependency-end
-->

# Codex Configuration Reference

Project roles/settings: [config](../../.codex/config.toml); [Hook廃止と移行](../../.codex/README.md). Common instructions: [source](../../AGENTS.md) and [portable](../../ROOT_AGENTS.md); Skills: [discovery paths](../../agents/canonical/skills.md#skill-paths). CLI keys, precedence and flags: `$openai-docs` or the installed CLI help.

Keep user/device settings outside project configuration. AgentCanon独自Hookは登録しない。Codex標準の権限・サンドボックスとRTKは従来どおり使用する。

Deprecated forwarders emit `*_FORWARDER=deprecated`, `*_FORWARDER_SEVERITY=fix-now`, caller chain and canonical route. The implementation owns detailed evidence fields.
