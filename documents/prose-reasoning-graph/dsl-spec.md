<!--
@dependency-start
contract reference
responsibility Defines optional prose-graph vocabulary and Mermaid presentation guidance.
upstream design README.md Prose Reasoning Graph directory index
upstream design ../structured-analysis/graph-dsl.md shared record vocabulary
downstream design ../../agents/skills/prose-reasoning-graph.md review and diagram workflow
downstream implementation ../../.codex/personal/skills/prose-reasoning-graph/SKILL.md runtime skill entrypoint
@dependency-end
-->

# Prose Reasoning Graph DSL Specification

[Prose review](../../agents/skills/prose-reasoning-graph.md) traces a claim to
the passage that states it and evidence that supports it. A diagram is optional
and should show only verified passages and relationships. This profile keeps a
small vocabulary for explicit structured-graph requests. It does not define a
stored graph service, automatic diagnosis, or rewrite engine.

## Graph Object Model

[Graph DSL Core](../structured-analysis/graph-dsl.md#core-object-contract)
names the optional source, node, edge, diagnostic, and projection records. The
source text and cited evidence determine what a passage says. A Mermaid
diagram is a reader-facing view and carries no independent proof or authority.

### Source spans

Text anchors may be sentences, elementary discourse units (EDUs), paragraphs,
or sections. A structured span records `span_kind`, `source_locator`, and
`segmentation_basis` in `payload_json`. Derived claims or moves link back to
their source anchors.

### Mermaid display

Use short identifiers and labels that point back to the reviewed passage. Put
the relation name on the edge. For example,

```mermaid
flowchart LR
  s1["Sentence stating the claim"]
  claim["Claim"]
  evidence["Cited evidence passage"]
  s1 -->|stated_in| claim
  evidence -->|supports| claim
```

Do not infer a relation from proximity in the diagram. Record the passage or
locator that supports each substantive link.

## Prose Layer Registry

| Layer | Use |
| --- | --- |
| `source` | Source identity and location. |
| `form` | Section, paragraph, sentence, or EDU spans. |
| `concept` | Derived concept terms and relations. |
| `phase` | Derived rhetorical or genre move. |
| `discourse` | Relations between text units. |
| `argument` | Claims and their source anchors. |
| `evidence` | Evidence and support relations. |
| `presentation` | Reader order and form recommendations. |
| `experiment` | Hypothesis, metric, baseline, or expected-result nodes when requested. |
| `diagnostics` | Findings over requested graph objects. |
| `edit-operation` | Candidate split, merge, bridge, or reorder descriptions. |
| `explanation` | Optional generated-summary metadata. |
| `projection` | Profile and export metadata. |

## Identifier Conventions

For an explicitly requested structured graph, identifiers preserve native
locations and remain stable within that graph.

| Pattern | Meaning |
| --- | --- |
| `source:document` | Source document. |
| `section:<n>` | Section in source order. |
| `p:<n>` | Paragraph in source order. |
| `s:<n>` | Sentence in source order. |
| `edu:<n>` | EDU in source order. |
| `concept:<n>` | Concept term. |
| `phase:<n>` | Rhetorical move. |
| `claim:<n>` | Claim. |
| `evidence:<n>` | Evidence item. |
| `experiment:<kind>:<n>` | Experiment-plan item. |
| `projection:profile` | Projection metadata. |
| `explanation:summary` | Explanation metadata. |
| `view:<profile>:<n>` | Derived view. |
| `diag:<rule>:<target>` | Diagnostic attached to a target. |
| `op:<kind>:<targets>` | Candidate operation. |

## Relation Kinds

Use these names as Mermaid edge labels or structured edge `kind` values.

- `contains` — structural membership, such as a paragraph containing a sentence.
- `precedes` — reader-facing order. `order_kind=hard_before` marks a required order edge.
- `has_feature` — a source anchor has a requested presentation feature.
- `related_to` — concept co-occurrence or adjacency.
- `realizes_move` — a text unit expresses a rhetorical move.
- `requires` — a unit depends on a prior premise, definition, or condition.
- `refines` — a unit specializes or qualifies another.
- `generalizes` — a unit abstracts from examples or local observations.
- `concludes` — a unit states a conclusion that depends on earlier units.
- `elaborates` — a unit develops earlier material.
- `contrasts` — a unit contrasts with or qualifies earlier material.
- `causes` — a unit states a cause, result, or inference.
- `exemplifies` — a unit gives an example.
- `limits` — a unit states a limitation or risk.
- `stated_in` — a claim is stated in a source sentence or EDU.
- `supports` — cited evidence supports a claim.

Inferred relations carry their basis and confidence when the structured record
supports those fields. A claim connects to its text with `stated_in` and to
supporting evidence with `supports`. A proposed support link remains a claim to
verify against the cited source.

## Projection And Ordering

`order_kind` is `hard_before`, `adjacency_preferred`, or `none`. Preserve source
order as a stable tie-breaker. Treat adjacency preferences as soft guidance.
An ordering cycle means the proposed order needs review. This profile does not
prescribe an ordering algorithm or an automatic repair.

### Presentation

`has_feature` may describe a useful form when an explicit structured request
needs that metadata.

| Feature | Suggested form |
| --- | --- |
| `parallel_sibling_set` | Bulleted list |
| `dependency_sequence` | Ordered list |
| `aligned_attribute_set` | Table |
| `relational_topology` | Figure |
| `formal_constraint` | Equation |

Mermaid diagrams retain source locations and relation evidence. For a
mathematical claim, use the domain owner to verify assumptions and guarantees.

## Profiles And Skill Handoff

Profiles name the questions a requested graph can help inspect. They do not
activate separate tools or mandatory checks.

| Profile | Question |
| --- | --- |
| `writing` | Do sections and paragraphs answer the reader's question in a useful order? |
| `logic` | Do claims have premises and supporting evidence? |
| `experiment` | Are hypothesis, metric, baseline, and expected result connected? |
| `report` | Can reported claims be traced to evidence? |
| `academic` | Are scholarly claims and citations connected? |
| `paper` | Does the manuscript connect sections, claims, and evidence? |
| `all` | Combined view of explicitly selected questions. |

Pass relevant passages and findings to the selected writing, research, or
review owner. A profile does not replace that owner's judgement.

## Review Boundary

These names do not require diagnostics, pass/fail thresholds, or automatic
edits. Review findings against the source. An operation remains a proposal
until the user authorizes a source change through the applicable owner.
