# oop-readability-check
<!--
@dependency-start
contract skill
responsibility Documents oop-readability-check for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/oop/readability.rs OOP readability CLI
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/oop/readability.rs defines mechanical finding categories
downstream design ../../.codex/personal/skills/oop-readability-check/SKILL.md Codex discovery shim
@dependency-end
-->

## Modes

Run the mechanical checker for requested Python or C++ diagnostics. For
analysis of an existing result, use that report and its source revision.

## Default Command

Set `SELECTED_LANGUAGE` to the language required by the scope below before running:

```bash
tools/bin/agent-canon oop-python-readability \
  --root . \
  --language "${SELECTED_LANGUAGE:?select python, cpp, or all}" \
  --format json \
  --exclude vendor \
  --exclude reports \
  --exclude .git \
  --exclude build \
  --exclude .pytest_cache \
  --exclude .ruff_cache \
  <paths>
```

Choose `--language python` or `--language cpp` when all requested source targets
use that language. Use `--language all` for mixed-language targets or when the
user requests an all-language report. The selected language also bounds source
and baseline reads; retain same-language references needed to evaluate usage.

## Scope Rules

Cover all requested paths, including tests. Use active project sources when
paths are implicit. Check the baseline revision and apply the selected
language and exclusions consistently.

## Mechanical Result

Preserve the tool verdict, failures, inspected paths and exclusions. For
design interpretation, trace findings through [actual callers](change-review.md)
and [responsibility boundaries](code-decomposition.md).
Explain which changes simplify the full design and why. Use
[the existing report route](tool-finding-report.md) for delivery.
