<!--
@dependency-start
contract design
responsibility Defines root instruction ownership, conditional reader routes, and the finite entrypoint grammar.
upstream design ../conventions/software-engineering-principles.md single-owner and contract-complete change policy
downstream design ../../AGENTS.md source entrypoint
downstream design ../../ROOT_AGENTS.md portable common base
downstream design ../../agents/canonical/SOURCE_ROUTING.md source owner selection
downstream design ../../.github/AGENTS.md GitHub subtree overlay
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/entrypoint_composer.rs consumer root composition
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/catalog_native.rs conditional candidate regression
downstream design ../../agents/canonical/ROOT_DELIVERY.md source delivery detail
downstream design ../../agents/canonical/ROOT_EXECUTION.md source execution detail
downstream design ../../agents/canonical/ROOT_IMPLEMENTATION.md source implementation detail
downstream design ../../agents/canonical/CODEX_WORKFLOW.md phase selection
downstream design ../../agents/canonical/CODEX_BOOTSTRAP.md selected run bootstrap
downstream design ../../agents/canonical/CODEX_COMPLETION.md selected validation and closeout
downstream design ../../agents/canonical/CODEX_IMPLEMENTATION.md selected implementation procedure
downstream design ../../agents/canonical/CODEX_INTAKE.md intake and context continuity
downstream design ../../agents/canonical/CODEX_ROUTING.md unresolved routing decisions
@dependency-end
-->

# Root entrypoint owner-map contract

[AGENTS.md](../../AGENTS.md) covers work on AgentCanon source. [ROOT_AGENTS.md](../../ROOT_AGENTS.md)
provides the portable instructions. The installer supplies the common section through
`developer_instructions` and preserves personal settings.

Codex reads the [installed skills](../../agents/canonical/skills.md) on demand.
The [source map](../../agents/canonical/SOURCE_ROUTING.md) resolves ownership questions
and the [workflow](../../agents/canonical/CODEX_WORKFLOW.md) identifies the relevant phase.

## Consumer root composition

Project instructions describe the project's own behavior and environment. Follow the [file responsibilities](../rule/directory-structure.md#正本の境界); do not duplicate installed common guidance.
The [composer](../tools/entrypoint_composer.md) can combine the portable base and project text
into a standalone file. It preserves their bytes and publishes the result atomically
at a new destination or a verified managed file. User files and symlinks stay intact.

## Agent coordination boundary

Codex manages collaboration. [Registered roles](../../.codex/config.toml) and
[model profiles](../../agents/model_profiles.toml) define the available roles.
Git and the conversation carry the scope and the results.
