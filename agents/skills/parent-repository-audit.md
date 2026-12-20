# parent-repository-audit
<!--
@dependency-start
contract skill
responsibility Audits a parent repository by semantic unit and routes every finding through repair, readback, and closure.
upstream design ../../documents/design/parent-repository-audit.md owns semantic unit selection and failure semantics
upstream design ../../documents/parent-repository-audit/README.md owns the canonical reader route
upstream design ../../responsibility-scope.toml owns the tracked-path owner/class relation
upstream design ../skills/catalog.yaml owns public capability and command metadata
upstream design ../skills/skill-dependencies.yaml owns prerequisite and routing relations
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/parent_repository_audit.rs owns deterministic unit selection and evidence receipts
downstream implementation ../../.codex/personal/skills/parent-repository-audit/SKILL.md exposes this source skill as a generated runtime adapter
@dependency-end
-->

## Capability And Routing

Use the explicit `parent_repository_audit` capability for a consumer repository.
Identify every requested surface before selecting units. Read the
[audit definitions](../../documents/parent-repository-audit/README.md) and
the consumer's own contracts.

## Deterministic Unit Selection

```bash
agent-canon parent-repository-audit list \
  --root <parent-root> --format text
agent-canon parent-repository-audit list \
  --root <parent-root> --surface <stable-surface> \
  --scope <tracked-evidence-path> --format text
```

`--surface` selects units. `--scope` limits tracked evidence. Follow actual
dependencies and write boundaries when ordering work.

## Audit And Repair Loop

Compare each unit's evidence with its guarantee. Trace shared causes across
units, repair the responsible implementation when authorized, and recheck
the affected consumers. Retain the observed status for each requested unit.

```bash
agent-canon parent-repository-audit check \
  --root <parent-root> \
  --unit-status <pass|closed|failed|deferred|blocked> \
  --format text
```

Report coverage, confirmed findings and remaining gaps. Use
[AgentCanon updates](agent-canon-update.md) for shared-source changes.
