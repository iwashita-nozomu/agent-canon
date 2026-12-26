<!--
@dependency-start
contract reference
responsibility Defines the Prose Reasoning Graph DSL and graph contract.
upstream design README.md Prose Reasoning Graph canon directory index
upstream design ../structured-analysis/graph-dsl.md shared Graph DSL Core storage contract
upstream design ../../agents/workflows/workflow-references.md writing and discourse prior art
coverage dsl_design_trace requires source-truth anchor|source truth|source span; lower graph|lower text unit; typed relation; projection view|derived projection|reader-state|macro-claim
coverage graph_format_trace requires node record|nodes table; edge record|edges table; payload_json|payload json
downstream design ../../agents/skills/prose-reasoning-graph.md documents skill handoff workflow
downstream implementation ../../.codex/personal/skills/prose-reasoning-graph/SKILL.md runtime skill entrypoint
@dependency-end
-->

# Prose Reasoning Graph DSL Specification

[Prose review](../../agents/skills/prose-reasoning-graph.md) follows a claim to
the passage that states it and the evidence that supports it. This optional
profile describes how to represent those links when a graph helps the reader.
For example, an estimate and its confidence interval can support a result.
A broader conclusion also needs an argument that the population and conditions match.

## Linguistic Grounding

Annotation Graphs and LAF motivate layers anchored to the same text. RST, eRST,
PDTB and SDRT inform span relations, connectives, attribution and consistency.
Centering theory informs reader focus. Kintsch and van Dijk, TextTiling and
Argumentative Zoning motivate derived summaries, topic boundaries and rhetorical
roles. See the [writing and discourse references](../../agents/workflows/workflow-references.md#academic-writing-logic-and-notation).

## Graph Object Model

[Graph DSL Core](../structured-analysis/graph-dsl.md#core-object-contract)
defines source, node, edge and diagnostic records. An edge record links two node
records by layer and kind. The source text and cited evidence determine what
a passage says. A proposed reading order or rewrite is a derived projection.

### Source spans

A text-bearing `form` node carries its source text and offsets. Sentences
and elementary discourse units (EDUs) anchor typed relations. Paragraphs
and sections group these lower text units. A claim, rhetorical move or
concept refers back to its member anchors. Generated nodes use zero offsets
and record their basis.

Each source span records three fields in `payload_json`.

- `span_kind` — `sentence`, `edu`, `paragraph`, `section`, or adapter-specific
  documented span kind.
- `source_locator` — path, URI, or adapter locator for the source span.
- `segmentation_basis` — tool, parser, reviewer, or adapter rule that produced
  the boundary.

### Derived View Object

A view groups anchors into a claim, subtopic, argument or reader-state transition.
A change to a member, ordering edge or inference basis invalidates the view.

| Field | Required | Meaning |
| ----- | -------- | ------- |
| `id` | yes | Projection-local id such as `view:<profile>:<n>`. |
| `profile` | yes | Projection profile that created the view. |
| `members_json` | yes | Ordered canonical node ids included in the view. |
| `role` | yes | Inferred role such as `setup`, `claim`, `warrant`, `evidence`, `implication`, `plan`, or `conclusion`. |
| `reader_state_before` | no | Compact inferred reader-state input. |
| `reader_state_after` | no | Compact inferred reader-state output. |
| `abstraction_level` | no | `surface`, `example`, `operational`, `conceptual`, or `meta`. |
| `recommended_format` | no | Reader-facing form recommendation: `prose`, `bulleted_list`, `ordered_list`, `table`, `figure`, or `equation`. |
| `format_reason` | no | Short reason grounded in graph structure, role, or source cues. |
| `inference_basis_json` | yes | Edges, diagnostics, rules, or reviewer judgements used to create the view. |
| `confidence` | yes | Floating-point confidence in `[0.0, 1.0]`. |

### Corpus hints

A hint selects examples or terminology for a domain. It records `corpus_id`,
`label`, `score`, `basis` and `selected`. The basis identifies the source terms,
prompt context or requested field. The actual sources support scholarly claims.

## Prose Layer Registry

| Layer | Primary Nodes | Primary Edges | Responsibility |
| ----- | ------------- | ------------- | -------------- |
| `source` | source document | none | Preserve source identity and offsets. |
| `form` | section, paragraph, sentence, edu | `contains` | Represent document form and source spans. |
| `concept` | term | `related_to` | Track repeated terms and concept adjacency as derived analysis. |
| `phase` | move | `realizes_move` | Label genre or rhetorical moves as derived analysis. |
| `discourse` | none | discourse relation edges | Represent paragraph-to-paragraph relations. |
| `argument` | claim | `stated_in` | Represent derived claim views and their source sentence or EDU anchors. |
| `evidence` | evidence, document_responsibility, dependency_manifest | `supports` | Link source evidence and dependency-manifest responsibility evidence to claim views. |
| `experiment` | hypothesis, metric, baseline, experiment, expected result | none | Represent derived experiment-plan completeness. |
| `presentation` | feature | `precedes`, `has_feature` | Preserve or propose reader order. |
| `diagnostics` | none | none | Store findings over graph objects. |
| `edit-operation` | none | none | Store candidate split, merge, bridge, and reorder operations. |
| `explanation` | summary | none | Store generated natural-language explanation metadata. |
| `projection` | profile | none | Store projection profile and export metadata. |
| `artifact` | directory, file, directory_responsibility | contains, explains_directory, has_responsibility, supports | Store repository-structure projections derived from git-visible files and dependency manifests. |
| `document-canon` | document_record, finding | targets_document, references_canonical | Store document inventory and cleanup evidence. |

Directory responsibilities derive from tracked files, README contents and
[dependency declarations](../design/dependency-manifest-design.md).
A manifest can supply `responsibility`, `upstream` and `downstream` evidence.

## Identifier Conventions

Identifiers are stable within a graph. Adapter payloads preserve native
locators and symbols.

| Pattern | Meaning |
| ------- | ------- |
| `source:document` | Source document node. |
| `section:<n>` | Markdown section node in source order. |
| `p:<n>` | Paragraph node in source order. |
| `s:<n>` | Sentence node in source order. |
| `edu:<n>` | Elementary discourse unit in source order. |
| `concept:<n>` | Concept term node. |
| `phase:<n>` | Rhetorical move node aligned to paragraph order. |
| `claim:<n>` | Claim node. |
| `evidence:<n>` | Evidence node. |
| `experiment:<kind>:<n>` | Experiment layer node. |
| `projection:profile` | Projection metadata node. |
| `explanation:summary` | Explanation metadata node. |
| `view:<profile>:<n>` | Derived projection-view id in exported projections. |
| `diag:<rule>` | Document-level diagnostic. |
| `diag:<rule>:<target>` | Targeted diagnostic. |
| `op:<kind>:<targets>` | Edit operation id. |

## Relation Kinds

- `contains` — form containment, such as section to paragraph or paragraph to
  sentence.
- `precedes` — presentation order edge. A source-order edge uses
  `order_kind=hard_before`.
- `related_to` — concept co-occurrence or concept adjacency.
- `realizes_move` — paragraph realizes a phase or genre move.
- `requires` — one text unit requires a prior premise, definition, condition,
  or reader-state update.
- `refines` — one text unit specializes, qualifies, or operationalizes another.
- `generalizes` — one text unit abstracts from examples, evidence, or local
  observations.
- `concludes` — one text unit states a conclusion or decision that depends on
  earlier units.
- `elaborates` — next paragraph develops the previous material.
- `contrasts` — next paragraph contrasts or qualifies previous material.
- `causes` — next paragraph states cause, result, or inference.
- `exemplifies` — next paragraph gives an example.
- `limits` — next paragraph states limitation or risk.
- `stated_in` — claim is stated in a source sentence.
- `supports` — evidence supports a claim.
- `explains_directory` — README file describes its parent directory.
- `has_responsibility` — directory node points to a derived
  `directory_responsibility` projection node.
- `targets_document` — document-canon finding points to the affected document
  record.
- `references_canonical` — document-canon finding points to the likely canonical document record.

Inferred links carry their basis and confidence. A claim links to its text via
`stated_in` and receives support via `supports`. Missing premises, definitions,
warrants and baselines belong in findings. The cited source determines
whether a proposed support link holds.

## Projection And Ordering

The projection declares its ordering subgraph. Other relations, including
contrast and coreference, normally use `order_kind=none`. Source order breaks
ties. Within the chosen subgraph the priority is as follows.

1. `presentation` edges with `order_kind=hard_before`.
1. Form containment from section to paragraph to sentence.
1. Requested profile constraints such as `writing`, `logic`, `experiment`,
   `report`, `academic`, `paper`, or `all`.
1. Phase preferences when the profile asks for genre move order.
1. Discourse edges with `order_kind=adjacency_preferred` as soft queue
   priorities, not hard topological constraints.
1. Confidence score for soft ordering evidence.
1. Source order as the final stable tie-breaker.

A cycle among hard constraints identifies a strongly connected component to
report or contract. A reorder proposal names any relaxed constraints.
Soft preferences guide selection among eligible spans. `selected_ordering`
records the candidate sequence of sentence anchors.

### Presentation

A `has_feature` edge connects a source anchor to a presentation feature.
Its payload records `feature_kind`, `source_anchor_id`, `member_anchor_ids`,
`basis` and `basis_edge_ids`. The relationship determines the useful form.

| Feature | Form |
| --- | --- |
| `parallel_sibling_set` | Bulleted list |
| `dependency_sequence` | Ordered list |
| `aligned_attribute_set` | Table |
| `relational_topology` | Figure |
| `formal_constraint` | Equation |

[Visualizations](../../agents/skills/code-visualization.md) retain member IDs,
source locations, edge evidence, diagnostic IDs and rendering choices. An
adapter identifies its `adapter_name`, `adapter_version`, format and native
locations. Domain-specific relations use a documented extension namespace.
The original checker or reviewer owns the domain judgement.

## Profiles And Skill Handoff

| Profile | Primary Use | Handoff Targets |
| ------- | ----------- | --------------- |
| `writing` | Long-form paragraph and section flow. | `$long-form-writing`, `$structure-planning` |
| `logic` | Claim support and bridge triage. | `logic-gap-review`, `$academic-writing` |
| `experiment` | Experiment-plan completeness. | `$experiment-lifecycle`, `$report-writing` |
| `report` | Evidence traceability and report structure. | `$report-writing`, `$result-artifact-writeout` |
| `academic` | Scholarly logic and citation triage. | `$academic-writing`, `logic-gap-review`, `citation-evidence-review` |
| `paper` | Paper section and evidence review. | `$paper-writing`, `citation-evidence-review`, `logic-gap-review` |
| `all` | Combined view of the selected questions. | Owners of those questions |

Pass the relevant passages, findings and evidence to the selected owner.
For a mathematical claim, the [proof evidence](../tools/formal_proof.md#proof-evidence-contract)
identifies the assumptions and guarantee. For an external claim, cite the
supporting passage. For an empirical claim, link the measurement to the question.

## Diagnostics Contract

Diagnostic IDs describe observations to check against the source.

- `unsupported_claim` — a claim lacks a supporting evidence edge.
- `experiment_without_hypothesis` — experiment language appears without a
  hypothesis node.
- `experiment_without_metric` — experiment language appears without a metric
  node.
- `metric_without_baseline` — experiment planning lacks a baseline node.
- `experiment_without_expected_result` — experiment planning lacks an expected
  result node.
- `topic_jump_without_bridge` — adjacent paragraphs have low shared terms and no
  bridge cue.
- `claim_without_evidence_layer` — claims exist but no evidence nodes exist.
- `missing_layer_representation` — one or more required layers has no
  representation.
- `presentation_format_candidate` — a projection view has a presentation feature
  subgraph showing that a non-prose form such as a list, table, figure, or
  equation may communicate the same anchored content better than prose.
- `selected_ordering_cycle` — hard selected-ordering constraints contain a cycle
  that must be relaxed, split, or corrected before reader-order projection is
  treated as settled.
- `missing_implicit_premise` — a text unit requires an unstated premise.
- `missing_warrant` — a support relation lacks the warrant that licenses the
  inference.

For a structured finding, `suggested_action_json.verification_route` records
the question, targets and evidence required. A reviewer resolves the gap from
the relevant sources. The explanation connects the main claim, discourse
relations and findings to the proposed change.

## Edit Operation Contract

An edit proposal identifies `id`, `kind`, `target_ids_json`, `reason` and
`payload_json`. The payload records provenance, what to preserve, the change
and `history_effect=records_candidate_without_mutating_source`.

- `split_paragraph` — split one paragraph into smaller units.
- `merge_paragraphs` — integrate adjacent paragraphs with overlapping focus.
- `add_bridge` — add an explicit bridge between adjacent paragraphs.
- `reorder_paragraphs` — check reader order against presentation, phase, and
  discourse constraints.

A judgement records `id`, `target_type`, `target_id`, `source`, `payload_json`
and `created_at`. A reviewer or tool can judge a node, edge, diagnostic or
operation. Approval follows the user's authority for the actual change.
