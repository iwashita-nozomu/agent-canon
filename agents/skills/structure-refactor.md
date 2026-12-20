# structure-refactor
<!--
@dependency-start
contract skill
responsibility Repairs and reviews repository structure with deterministic drift fast paths and reachability-scoped evidence.
upstream design README.md shared skill canon index
upstream design catalog.yaml public skill family catalog
upstream design ../../documents/design/responsibility-rationale.md drift repair, review scope, and prose-diagnostic rationale
upstream design ../../documents/rule/README.md document rule canon
upstream design ../../documents/design/README.md design canon reader route
upstream design refactor-loop.md behavior-preserving refactor loop
upstream design structure-planning.md unresolved responsibility and reader-route decisions
upstream design ../../documents/conventions/common/05_docs.md document responsibility and reading-activation boundary
upstream design dependency-analysis.md dependency and change-impact packets
upstream design prose-reasoning-graph.md optional graph-backed prose diagnostics
downstream implementation ../../.codex/personal/skills/structure-refactor/SKILL.md exposes this workflow as a runtime skill
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_headers.rs validates this adapter dependency header
@dependency-end
-->

## Review scope

Identify the source, generated views and consumers for each affected path.
Compare the intended layout with actual imports, generation commands and
public entry points. Regenerate deterministic views from the responsible
source. Resolve conflicting ownership before moving files.

Use [refactor-loop](refactor-loop.md) for implementation changes and
[document cleanup](document-canon-cleanup.md) for competing descriptions.
Split documents by reader and responsibility following the
[document structure rule](../../documents/conventions/common/05_docs.md#文書構造の判断).

Update affected links, registrations and generation inputs. Verify the
resulting paths, consumer behavior and absence of retired references.
