<!--
@dependency-start
contract skill
responsibility Selects the source evidence and renderer for code and document visualizations.
upstream design ../canonical/skills.md skill canon registry
upstream design dependency-analysis.md dependency graph and function-call evidence
upstream design algorithm-flowchart.md JIT-canonical algorithm and proof-state charts
upstream design structure-refactor.md architecture and responsibility-map evidence
upstream design prose-reasoning-graph.md shared graph projection contract
upstream design html-output.md browser-readable rendering route
upstream design README.md external Skill selection and installation boundary
downstream implementation ../../.codex/personal/skills/code-visualization/SKILL.md exposes the skill to Codex.
@dependency-end
-->

# code-visualization

## Reader Map

- Purpose: choose a useful view, source-evidence owner, and native renderer or conditional external provider for code, repository, workflow, proof, or document diagrams.
- Section path: Purpose and Context Diagnosis identify the question and scope; Question-To-Diagram Projection selects a view; Optional External Architecture Providers handles requested external catalogs and recursive maps; Source Evidence Routes and Renderer Choice describe execution.
- Use when: a task asks to visualize code, dependencies, runtime behavior, state, data movement, types, proof status, or repository structure.
- Boundary: source facts remain with their owning skills and tools; this skill selects the visualization and renderer/provider without taking their correctness authority.

## Purpose

`code-visualization` classifies what the reader needs to understand, identifies the requested scope and source-evidence owner, and selects an existing visualization and renderer. Source facts are extracted by owners such as `dependency-analysis`, `structure-refactor`, `algorithm-flowchart`, and `prose-reasoning-graph`; the diagram projects those facts.

## Context Diagnosis

Start from the reader's question and requested scope. Identify the existing skill, tool, or artifact that owns the source facts. Consider timing, precision, reader action, and document context only when they change the evidence or representation. If a diagram family is requested, check that it answers the question; add another view only when a requested relation would otherwise remain unclear.

For an in-chat interactive exploration, use the conditional
[`visualize:visualize` handoff](README.md#installed-external-skill-handoffs)
when interaction materially helps the reader. For a browsable Nessa system map,
use the registered `$nessa-docs` handoff directly; do not search for or install
another provider. Source facts remain with this Skill's selected owners. Pass
the reviewed source files, exact source revision per page, and selected diagram
relationships.

Check `sourceRevision`, `sources`, and `diagramLinks` in each page's YAML
frontmatter; body prose does not populate them, and parent revisions do not
carry to child pages. `sources` paths are project-relative; the browser checks
existence, not source content, so inspect them against each page's claims. Match
each full `sourceRevision` to the exact reviewed commit: Nessa Docs 0.1.0 checks
hash syntax, not commit existence or review accuracy. Its default config does
not require revisions; with `authoring.requireSourceRevision: true`, missing
revisions remain warnings and `ok: true` may be returned. Run
`npm run --silent validate:docs -- --project <absolute-path>` from the installed
renderer checkout and inspect all `issues`, not only exit status. Independently
verify every `diagramLinks` key is a Mermaid node in that page and its target is
an accepted page. Unused non-root links are warnings; the checker skips unused
node checks for `docs/state/README.md`. Keep pages with missing or mismatched
metadata, unused links, or unverified source relations unverified.

For recursive architecture trees, service catalogs, or requested before/after
flow comparisons, select the matching optional provider below when it is
available and its execution boundary is authorized.

For an embedded diagram, identify the local claim and reader action. Use `structure-planning` when document structure or reader path changes, and `md-style-check` for the changed Markdown properties.

## Question-To-Diagram Projection

| Reader question | Visualization | Typical use | Source owner |
| --- | --- | --- | --- |
| What happens in what order? | Flowchart / activity diagram | Procedures, branches, and execution order | Code owner; `algorithm-flowchart` for JIT/proof overlays |
| Which branches and joins exist? | Control-flow graph | Compiler, static-analysis, or test-design questions | Language analyzer or compiler artifact; `test-design` |
| What calls or imports what? | Call or dependency graph | Function, file, package, or skill relations | `dependency-analysis` |
| Who exchanges messages over time? | Sequence diagram | API, class, or service interactions | Traces, entrypoints, and interface docs |
| How do concurrent events overlap? | Timing or concurrency diagram | Threads, events, async tasks, queues, and races | Trace/log artifacts and runtime contracts |
| What states and transitions exist? | State-transition diagram | Job lifecycle, workflow stages, retries | State definitions and workflow contract |
| Where does data or an artifact move? | Data-flow diagram | Inputs, transforms, stores, outputs | Data schema and I/O owner |
| Which types, protocols, or owners relate? | Type or architecture map | Interfaces and responsibility boundaries | Language-specific owner; `structure-refactor` |
| Where does proof or algorithm status sit? | Algorithm/proof overlay | Implemented operations and theorem status | `algorithm-flowchart` |
| Which large graph needs navigation? | HTML graph or dashboard | Filtering and inspection when requested | `html-output` after source graph exists |

When several questions are present, choose the smallest set of views that answers them. Use reader action and the requested relations to select representation; source-fact authority remains with the producing owner.

## Optional External Architecture Providers

Use an external provider only when the requested output needs its saved project
artifacts or navigation. These providers create agent-authored documentation
from code; they do not establish that every displayed relation is correct. Keep
source facts with their existing owners and validate generated claims against
the agreed source revision and scope. Give each displayed node and relation a
source locator in the artifact or its adjacent notes; mark claims without a
verified locator as unverified. If a provider or runtime is unavailable,
state the missing capability and continue with the existing route where it
answers the request. Provider selection does not authorize installation or
updates.

### Oh My Mermaid

Use OMM for a requested perspective-based `.omm/<perspective>/<node>/` tree
with per-node notes. Use its installed `/omm-scan` Skill for scoped updates.
For browsing, prefer the existing Markdown and Mermaid views. The tested OMM
viewer can omit nested nodes and render active content. Keep viewer evaluation
isolated to a disposable, trusted, link-free fixture with loopback-only access.
Select only relevant perspectives and node fields; a simple leaf does not need
a child diagram or every optional note. Keep node IDs aligned with child
directory names, preserve hand-written notes, and update only the affected
subtree. Record the analyzed revision and scope with the existing document
owner, and mark unverified content for follow-up. Do not treat a successful
scan or render as proof that the diagram matches source.

OMM's Codex setup can write or replace user Skill files, so use the existing
Skill installer and dependency owners for an authorized installation. Do not
run `omm setup`, `omm update`, `omm login`, `omm link`, or `omm push` as part of
visualization selection. See the [viewer comparison](../../tests/fixtures/visualization-provider-acceptance/README.md)
for the observed limits.

### UIGraph

Choose UIGraph when the reader needs a service catalog that connects existing
API, database, query, dependency, and diagram files, or explicitly requests its
Lens comparison of flows before and after a change. When available, use its
Skill to create or update `.uigraph.yaml` and the provider's native files, then
use `uigraph` to open the viewer. Refer to existing OpenAPI, SQL, and documentation
instead of creating competing copies. Keep updates limited to artifacts
related to the reviewed change, preserve user-edited material, and record the
source revision, read scope, and unverified claims with the existing document
owner. The generated catalog and diagrams are agent-authored evidence to
check, not a deterministic dependency analysis.

Use the Lens review boundary in [`change-review`](change-review.md#optional-uigraph-lens-evidence).
The [UIGraph README](https://github.com/uigraph-oss/uigraph/blob/c95782f2a532c141dc8097156bcd53f56fe98843/README.md)
states that the viewer listens on loopback and Lens sends reviewed code to its
selected agent's model provider. Treat the agent/model, code scope, GitHub
authentication, and run reuse as part of the execution boundary. Keep cloud
sync and PR posting outside this route. Do not add upstream root
`AGENTS.md` / `CLAUDE.md` pointers or replace existing instructions without an
explicit project-file change request.
UIGraph keeps project registrations, Lens runs, and settings under
`~/.uigraph/`; treat that as local runtime state with an explicit owner and
retention boundary, separate from versioned project artifacts.

The references below identify the investigated source snapshots, not installed
or resolved versions. The 2026-10-27 OMM snapshot was revision
[`38ccdb6`](https://github.com/oh-my-mermaid/oh-my-mermaid/tree/38ccdb69298adec949177c92c88d6e3ddfb5bab7)
(package [0.2.0, Node 18 or later](https://github.com/oh-my-mermaid/oh-my-mermaid/blob/38ccdb69298adec949177c92c88d6e3ddfb5bab7/package.json),
[MIT license](https://github.com/oh-my-mermaid/oh-my-mermaid/blob/38ccdb69298adec949177c92c88d6e3ddfb5bab7/LICENSE)); its [scan Skill](https://github.com/oh-my-mermaid/oh-my-mermaid/blob/38ccdb69298adec949177c92c88d6e3ddfb5bab7/skills/omm-scan/SKILL.md),
[server](https://github.com/oh-my-mermaid/oh-my-mermaid/blob/38ccdb69298adec949177c92c88d6e3ddfb5bab7/src/server/index.ts),
and [viewer](https://github.com/oh-my-mermaid/oh-my-mermaid/blob/38ccdb69298adec949177c92c88d6e3ddfb5bab7/src/server/viewer.html)
show the artifact and runtime behavior. The investigated UIGraph source snapshot
was revision
[`c95782f`](https://github.com/uigraph-oss/uigraph/tree/c95782f2a532c141dc8097156bcd53f56fe98843)
(package [1.0.6, Node 20 or later](https://github.com/uigraph-oss/uigraph/blob/c95782f2a532c141dc8097156bcd53f56fe98843/package.json),
[Apache-2.0 license](https://github.com/uigraph-oss/uigraph/blob/c95782f2a532c141dc8097156bcd53f/LICENSE)),
with its [Skill](https://github.com/uigraph-oss/skills/tree/1911a27e3d1160fc198ec45d04b602552497c16f).
These references do not pin an installation: the existing dependency owner
must record the selected source revision, actual resolved versions, and license
for any authorized deployment. In the investigated UIGraph set,
[`@uigraph/sdk` 1.2.19 declares BUSL-1.1](https://registry.npmjs.org/@uigraph/sdk/1.2.19),
so the repository's Apache-2.0 license alone does not settle the dependency
terms. The Skill repository's redistribution terms were not established; use
its existing installer rather than copying its contents.

## State-Transition Semantics

When selecting a state diagram, identify one subject and distinguish its states,
transition events, guards, and actions. Components that coexist, such as an API,
queue, and worker, fit a component/dependency map. Use a sequence diagram for
their exchanges; keep independent lifecycles separate.

Preserve asynchronous phases that the implementation distinguishes. This
illustrative job contract separates acceptance, execution, acknowledgement, and
cleanup; its start transition has an authorization guard and an API action:

```mermaid
stateDiagram-v2
    [*] --> Accepted
    Accepted --> Running: start [authorized] / invoke API
    Running --> Applied: API succeeds
    Applied --> Acknowledged: peer acknowledges
    Acknowledged --> Closed: cleanup completes
```

Connect states and transitions to the existing Markdown explanation and source
locations when their conditions need detail. Record the reviewed source revision
and scope at that document owner. For example, updating only the execution
transition leaves acknowledgement and cleanup at their earlier reviewed revision
until checked. Rendering success establishes syntax/layout; source review
establishes whether the depicted transitions match the implementation.

## Document Embedded Diagrams

Use this skill when a diagram is embedded in Markdown, reports, design docs, README, workflow or skill docs, or a `visual_plan`. Pair it with `structure-planning` when document structure or reader path changes; use `md-style-check` for relevant Markdown, Mermaid, link, and heading checks.

For an embedded diagram, identify the section claim, the reader's next decision, the source-fact owner, and whether the visual is primary or supporting.

## Source Evidence Routes

For repository dependency diagrams, use the existing native `render-dependency-manifest-graph` route. Supply `--graph-tsv` when using an existing checker TSV; otherwise preserve the tool's default checker input. Choose the requested full or changed scope and output flags, and retain the existing `--fail-on-broken` and nonzero checker behavior. The renderer documentation describes its native inputs, GraphIR, manifest, and output formats.

For other diagrams, route source extraction through its owner: `dependency-analysis` for dependency and call relations, `structure-refactor` for architecture and responsibility maps, `algorithm-flowchart` for algorithm/proof views, and `prose-reasoning-graph` for prose graphs. Use `html-output` for browser-readable large graphs and `md-style-check` for embedded Markdown diagrams.

See [the renderer documentation](../../documents/tools/render_dependency_manifest_graph.md) for the current command interface. When a handoff is needed, communicate the question, scope, source owner/artifact, native renderer input, and requested output; do not create a fixed packet or wrapper.

## Renderer Choice

- Mermaid suits compact Markdown flowcharts, sequence, state, type, and data-flow diagrams.
- DOT / Graphviz suits dense dependency or call graphs when layout stability matters.
- HTML dashboards suit requested browser interaction, filtering, or navigation.
- Notebook visualization is selected for experiment results from their existing run artifacts.
- JIT-canonical algorithm diagrams use `algorithm-flowchart` and its current IR, Lean, and theorem-graph evidence route.

The source producer owns factual correctness. The renderer owns syntax and layout. Check the requested output with the existing renderer/formatter route; do not introduce a second source-fact or completeness protocol.

## Physical teardown illustrations

For a requested explanation of a physical object's construction, use the
optional external `teardown` Skill through the existing external Skill
installation route. The inspected source is pinned to
[`jakubkrehel/skills@8b254eb75dadf3615a6abce87aed28e1b6e4d77c`](https://github.com/jakubkrehel/skills/tree/8b254eb75dadf3615a6abce87aed28e1b6e4d77c/skills/teardown)
and its repository license is MIT ([license](https://github.com/jakubkrehel/skills/blob/8b254eb75dadf3615a6abce87aed28e1b6e4d77c/LICENSE)). It is an optional provider, not a default renderer. Use the existing `$skill-installer` route for the Skill itself. For a selected drawing, its procedure copies the needed `assets/` and `scripts/` into the requesting project's `tools/teardown/`; those remain project-owned drawing support, preserve the MIT notice, and are not vendored into AgentCanon. The scripts require the project's Node runtime.

Separate the depicted object from any style reference. Classify supplied geometry
and dimensions, proportions estimated from photographs, and hidden or unspecified
construction. Use the supplied dimensions as evidence; identify estimates and
omit or label unsupported internals as illustrative. Derive assembled, exploded,
and section views from the same geometry and check that corresponding parts and
interfaces match between views. The result explains a construction; it is not a
toleranced manufacturing drawing or a guarantee that inferred geometry is exact.

Render the requested SVG, PNG, PDF, or preview page and inspect the actual
output at its intended size. Run the provider's geometry and viewer checks when
the selected artifact uses them. If the request is a timeline, flow, or other
non-physical relation, keep the existing diagram renderer.

## Closeout

Report the source evidence and owner, the selected renderer and native input, the final artifact or embedding location, and the checks required by that output. Distinguish source validation from rendering/readback.

## Boundaries

- Resolve the reader's question and requested scope before choosing a view.
- Route source facts through their existing owner; a diagram does not replace code, dependency, proof, or runtime correctness checks.
- Use only the existing renderer, native inputs, and output checks for the selected artifact. Add another view only when it answers a requested relation.
