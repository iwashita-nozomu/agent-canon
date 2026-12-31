# slides

<!--
@dependency-start
contract skill
responsibility Produces editable presentation decks with a source-backed storyboard and rendered layout review.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/experiments/experiment-report-style.md evidence-bearing presentation style
upstream design code-visualization.md selected diagram rendering owner
upstream design structure-planning.md outline before prose
upstream design report-writing.md report evidence figures owner
downstream implementation ../../.codex/personal/skills/slides/SKILL.md runtime discovery adapter
@dependency-end
-->

## Purpose / Activation

Create or revise a presentation in the requested editable format. This skill owns deck narrative, composition and layout review; source claims remain with their owners.

## Sources and storyboard

Use the source material and supplied template. For results, draw on the [original figures](report-writing.md#evidence-figures) and [claims](../../documents/experiments/experiment-report-style.md). Use [structure planning](structure-planning.md) to settle the order. See the [Google Slides handoff](README.md#installed-external-skill-handoffs) for native decks and [$imagegen](README.md#official-system-skill-delegation) for new bitmap assets.

## Slot Contract

Give each slide one takeaway. Match the template or use a consistent visual hierarchy. Use [Japanese revision](../internal-routines/verification-result-structuring.md#japanese-revision) before fitting text. For a requested theme, use `$theme-factory`.

## PowerPoint authoring

Use the available editor and renderer. Preserve editability, source data and aspect ratios. For diagrams use [code visualization](code-visualization.md).

## PowerPoint comments

Use the [shared OfficeCLI](README.md#officecli) to read legacy comments and modern threads.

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

Render the affected slides, including consumers of changed shared layouts. Fix visible defects and check the result. Deliver the requested deck and link any [report](report-writing.md).

## Upstream reuse

PowerPoint guidance adapts [OpenAI's slides skill at e6afb0d](https://raw.githubusercontent.com/openai/skills/e6afb0d74cc75d220df2faf3dd6c635c2dc6a108/skills/.curated/slides/SKILL.md).
Copyright (c) Microsoft Corporation. Licensed under [Apache 2.0](../../LICENSE);
[upstream license](https://raw.githubusercontent.com/openai/skills/e6afb0d74cc75d220df2faf3dd6c635c2dc6a108/skills/.curated/slides/LICENSE.txt).
AgentCanon modifications: provider-neutral routing, conditional helper use,
source/storyboard integration, and shared design and validation ownership.
