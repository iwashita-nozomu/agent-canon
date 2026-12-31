<!--
@dependency-start
contract reference
responsibility Indexes AgentCanon-owned template sources and the one-way static consumer export boundary.
upstream design ../documents/contracts/static-seed-export.md static seed allowlist and provenance
upstream design ../documents/rule/README.md document filename, placement, and language rules
upstream design ../documents/conventions/DOCSTRING_GUIDE.md semantic clauses and language projection
downstream implementation ./agents/README.md optional agent artifact forms
downstream implementation ./documents/README.md reader-facing document forms
downstream implementation ./code/README.md materializable code and Docstring forms
downstream implementation ./experiments/_template/run.py Python experiment scaffold
downstream design ./experiments/_cpp_template/README.md C++ experiment package
downstream implementation ../tools/runtime/dispatch/agent-canon/src/template_bundle.rs static consumer seed exporter
@dependency-end
-->

# Centralized Templates

This directory contains AgentCanon's template sources. Consumer export and
experiment materialization are defined by the linked contracts.

## Source-view index

| Source | Responsibility |
|----|----|
| [templates/agents/](agents/README.md) | Optional report, design, test, and review artifacts |
| [templates/documents/](documents/README.md) | Reader-facing document sources |
| [templates/code/](code/README.md) | Materializable code and Docstring sources |
| [templates/experiments/\_template/](experiments/_template/README.md) | Python experiment scaffold |
| [templates/experiments/\_cpp_template/](experiments/_cpp_template/README.md) | C++ experiment package |

## Default Consumer Export Boundary

The [static seed contract](../documents/contracts/static-seed-export.md) owns
allowlisted files, provenance, and consumer behavior.

## Experiment Copy Boundary

[Experiment topic materialization](../documents/design/experiment-topic-template.md#materialization)
selects and copies the language-specific package. This includes the
[module responsibility](../documents/design/experiment-topic-template.md#module-responsibility).

## Consumer Migration Packet

The static-seed contract owns source-free migration and validation. Existing
project configuration, topics, tests, and CI remain with the consumer owner.

## Docstring Projection

The [Docstring Semantic Contract](../documents/conventions/DOCSTRING_GUIDE.md)
owns semantic clauses and language projections. Templates capture only the
selected meaning needed by the consumer.

## Required Document and Artifact Fields

Templates are starting points. Use only fields needed by the requested output
and its reader. The owning document, skill, or schema defines any required
fields. Creating a template-shaped artifact is not itself a workflow gate.
