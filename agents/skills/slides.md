# slides

<!--
@dependency-start
contract skill
responsibility Produces editable presentation decks with a source-backed storyboard and rendered layout review.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/experiments/experiment-report-style.md evidence-bearing presentation style
upstream design code-visualization.md selected diagram rendering owner
upstream design structure-planning.md outline before prose
downstream implementation ../../.codex/personal/skills/slides/SKILL.md runtime discovery adapter
@dependency-end
-->

## Purpose / Activation

Create or revise a presentation in the requested editable format. This skill owns deck narrative, composition and layout review; source claims remain with their owners.

## Sources and storyboard

Read the brief, audience, setting, supplied sources and template; load only what affects the deck. Reuse assets, recording template and source/figure identities. Follow [experiment report style](../../documents/experiments/experiment-report-style.md) for evidence and limitations.

Use [structure planning](structure-planning.md#before-prose) only for unsettled deck order; preserve structure for bounded edits. Use the [Slot Contract](#slot-contract) per slide. Follow the [Google Slides handoff](README.md#installed-external-skill-handoffs) for native/reference decks, the local route below for new PPTX, and [$imagegen](README.md#official-system-skill-delegation) for selected bitmap assets; retain placement and evidence review.

## Slot Contract

Use the supplied or appropriate canonical template, or set a consistent grid, hierarchy, typography and palette. Keep only needed slots. Follow registered `$theme-factory` for requested theme work; use its confirmation flow for open choices. Apply theme through the existing route; keep layout acceptance here.

Give each slide one takeaway; choose graphics by the relationship shown. Place labels, units, sources and limitations beside the evidence; keep equations and references readable. Apply [Japanese revision](../internal-routines/verification-result-structuring.md#japanese-revision) before layout fitting.

## PowerPoint authoring

Use an existing editor/library and its render utilities. Preserve unaffected content and styling; shared dependencies determine review scope below. With PptxGenJS set dimensions/fonts first, keep suitable text/charts editable and their data/formula sources, preserve image aspect ratios and reuse available geometry helpers. Use [code visualization](code-visualization.md) for selected diagrams and the existing renderer for Markdown decks.

## PowerPoint comments

For local PPTX review comments, use the external
[OfficeCLI route](README.md#officecli) when selected and available. Keep narrative
and review acceptance here; CLI behavior and specialized instructions stay with
the provider. Read both legacy comments and modern threads:

Use `OFFICECLI_NO_AUTO_RESIDENT=1` for this bounded read so the command releases
the document on exit.

``` bash
officecli query deck.pptx comment --json
officecli query deck.pptx modernComment --json
officecli get deck.pptx '/slide[1]/modernComment[1]' --depth 1 --json
```

Use paths returned by the query for `get`; the last command illustrates a thread
on slide 1. Modern thread nodes include replies as children and the thread's
`resolved` state; resolution belongs to the parent thread, not individual replies.
Retain slide/path, author, text, replies, and resolution when reporting review
feedback. A legacy-comment query alone cannot establish that all feedback was
read. These commands inspect comments; changing replies or resolution requires
the requested editing scope.

## Layout review and closeout

Render all new slides or the affected slides in an existing deck, including every consumer of changed masters, layouts, themes, fonts, aspect ratios or shared assets. Check overflow, overlap, font substitution, contrast, readability, image fit and visible references. Use existing checks and re-render after layout edits; retain useful evidence without a fixed screenshot count.

Deliver the requested file and review results. Include authoring inputs for new decks or explicit reproducibility requests, not routine edits of an existing editable deck. Flag unrendered or unresolved layout. Link cumulative reports through [report writing](report-writing.md).

## Upstream reuse

PowerPoint guidance adapts [OpenAI's slides skill at e6afb0d](https://raw.githubusercontent.com/openai/skills/e6afb0d74cc75d220df2faf3dd6c635c2dc6a108/skills/.curated/slides/SKILL.md).
Copyright (c) Microsoft Corporation. Licensed under [Apache 2.0](../../LICENSE);
[upstream license](https://raw.githubusercontent.com/openai/skills/e6afb0d74cc75d220df2faf3dd6c635c2dc6a108/skills/.curated/slides/LICENSE.txt).
AgentCanon modifications: provider-neutral routing, conditional helper use,
source/storyboard integration, and shared design and validation ownership.
