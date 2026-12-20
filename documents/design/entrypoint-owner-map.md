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
downstream implementation ../../tools/validation/semantic/convention/convention_compliance_contracts.toml canonical marker ownership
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

## Purpose

[AGENTS.md](../../AGENTS.md) is the source entrypoint; [ROOT_AGENTS.md](../../ROOT_AGENTS.md) owns portable common constraints. Route a needed decision at its point of use, not every link on startup.

## Model

An entrypoint has exactly its ordered level-2 headings and no fenced commands, recipe, nested procedures or duplicated owner policy. An actionable route has a source section, a condition resolvable before the dependent action and a reachable existing owner section. A link or dependency header alone activates nothing; reuse unchanged context. Task reading stops at sufficient facts; code dependency analysis still follows affected consumers. No new include, registry or reading ledger.

## Allowed information architecture

The ordered headings follow each surface's responsibility:

| Surface | Ordered level-2 headings |
| --- | --- |
| source `AGENTS.md` | `Repository Role`, `Runtime Owner Map` |
| common `ROOT_AGENTS.md` and optional `SOURCE_ROUTING.md` | `Repository Role`, `Reader Map`, `Always-On Boundary`, `Runtime Owner Map`, `Task Entry`, `Validation Routing` |

AgentCanon supplies the common section of `ROOT_AGENTS.md` as the user-level
`developer_instructions` default. Codex reads personal and repository
`AGENTS.md` files independently.

`CODEX_WORKFLOW.md` owns phase selection and active auxiliary routes, not a second
common policy or repository-entry description. The phase map owns the `Reader Map`;
[Completion Readiness](../../agents/canonical/CODEX_COMPLETION.md#completion-readiness) belongs to the closeout owner. A changed
context or observed failure selects its existing owner without copying that
owner's procedure or ROOT's shared constraints into the phase map.

The source map contains short conditional starting points. Known owners bypass it.
Its required document rows use ordinary inline Markdown links to their canonical
repository paths; displayed path text or a code span is not a usable replacement.
Relative destinations are resolved from the containing document, not the product cwd.

## Ownership and distribution boundary

[AGENTS.md](../../AGENTS.md) is source-specific and automatically discovered; [ROOT_AGENTS.md](../../ROOT_AGENTS.md) is self-contained portable common rules. Optional `SOURCE_ROUTING.md` handles unresolved local ownership; `CODEX_WORKFLOW.md` selects a phase. Consumer fragments own product/build/test/placement. A referencing consumer's file can rely on the installed common guidance; a generated consumer file is one exact base+specific tracked regular file without live dependency. Never replace common input/authority/safety/root-fix/verification/reporting/formatting/cleanup constraints with source-only Skill links.

## Responsibility migration

ROOT_IMPLEMENTATION, ROOT_EXECUTION and ROOT_DELIVERY select their existing implementation/execution/delivery procedures. CODEX_WORKFLOW chooses the phase; CODEX_ROUTING resolves ambiguity; CODEX_IMPLEMENTATION chooses design/dependency context; CODEX_COMPLETION chooses validation and closeout. The DIC routine owns design correspondence. `codex-task-workflow` is transport for those results and retains named anchors, not duplicate checklists or clauses.

## Consumer root composition

The native `compose-consumer-entrypoint` command preserves exact base/specific byte
handling. It atomically publishes only a coherent regular-file output with managed
source-commit, byte-count, digest and separator markers. New outputs or valid managed
replacements are allowed; unmarked/corrupt output, directories and symlinks are
preserved as typed failures. No recursive expansion, source AGENTS import, new loader,
live projection, or alternate singular `AGENT.md` alias is added.

## Template boundary

The [consumer template](https://github.com/iwashita-nozomu/project_template/blob/main/AGENTS.md) owns its local file. An optional ROOT pointer is navigation, not a delivered rule. Consumer migration is explicit; the source-free composer does not depend on the template.

## Responsibility-based document split

Details live in ROOT_IMPLEMENTATION / ROOT_EXECUTION / ROOT_DELIVERY; keep the established five Codex phase anchors, including `4. Run Bootstrap` and `5. Implementation`. Operational markers stay with actual owners. Code collaboration uses native Codex tools; Git and the conversation hold scope/handoff. Failures use Notes Lifecycle, while document creation, movement or retirement uses artifact placement and consumer-reference rules.

## Codex automatic loading and on-demand reading

[Codex AGENTS discovery](https://developers.openai.com/codex/guides/agents-md/) reads root through the working directory, not a target file's ancestors automatically. `@` is not a native include. Root-launched work under `.github/` uses only that local overlay for its subtree. [Skill disclosure](https://developers.openai.com/codex/skills/) and [Skill Paths](../../agents/canonical/skills.md#skill-paths) keep adapter pointers thin, selected reads bounded and paths relative to real files. Reading volume is initial bytes plus selected un-read sections; this is not measured token/performance evidence.

Commands use the existing CLI owner. Materializer validates catalog provenance and rewrites only changed adapter bytes; verify affected projections/contracts with their owners. No hidden replacement of full-reading obligations, setup probes, generation schema, all-profile/empirical gates, template deployment or unrelated Issue close work.
