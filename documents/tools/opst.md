<!--
@dependency-start
contract reference
responsibility Documents the explicit OPST curriculum API and bounded CPU training CLI.
upstream design ../design/opst-implementation.md method, data-flow, and checkpoint boundary
upstream design ../../agents/skills/empirical-prompt-tuning.md answer-free scenario handoff
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/opst.rs public OPST API and CLI
downstream implementation ./README.md tool guide index
downstream implementation ./tool-docs.toml tool-to-document mapping
@dependency-end
-->

# OPST curriculum and CPU training fixture

The OPST library API separates curriculum generation/selection from weight
training. A caller implements `CurriculumBackend` against its selected model
for topic generation, fresh-context solving, paraphrasing, paraphrase solving,
student rollouts, and optional independent-oracle scoring. The
`run_curriculum_round` selector records separate rejection reasons, backend
usage, oracle disagreement, and accepted question-only scenario seeds. The
scenario seeds can be used by the existing empirical skill-evaluation owner to
prepare its normal answer-free Scenario Packets.

This change does not add a live model adapter for these calls. `skill_evaluator`
remains read-only and is not a generator or trainer. The available training
command uses only the bounded local CPU reference model documented in the
[implementation boundary](../design/opst-implementation.md).

## Train selected curriculum rounds

The registered public `opst-training-fixture` tool uses the typed dispatcher,
which supplies the external runtime root:

```text
bootstrap.sh --control-parent-root <control-root> tool run \
  --root <registered-project> opst-training-fixture -- \
  --input <readable-request-path> --checkpoint-out checkpoints/opst-run-001.json
```

The request is read-only; pass its path as visible inside the tool container.

For direct CLI use, pass `--runtime-root <external-runtime-root>` explicitly
or use the configured `AGENT_CANON_RUNTIME_ROOT`:

```text
agent-canon opst train \
  --input request.json \
  --runtime-root <external-runtime-root> \
  --checkpoint-out checkpoints/opst-run-001.json \
  [--resume checkpoints/opst-run-previous.json]
```

`request.json` has `schema_version: 1`, a stable `curriculum_digest`, an exact
whitespace-token `vocabulary` containing `<|eos|>` (`<|bos|>` is an input
sentinel, not an output token), a fixed `seed`,
an `objective` (`opst_skew_js` or `sft_generated_answer`), explicit optimizer
and OPST coefficients in `config`, `steps_per_round`, and `rounds` containing
selected `CurriculumReport` values. Only rows marked `accepted` are passed to
training. Each round's serialized curriculum digest is recorded in the
checkpoint; duplicate problem IDs across rounds fail.

The command writes the checkpoint only beneath the external runtime root. Its
output path is relative to that root, must not already exist, and is published
through the existing no-follow runtime artifact boundary. A resume checkpoint
must be inside the same runtime root and must match the curriculum lineage and
training configuration. The checkpoint contains student and EMA teacher
weights, AdamW moments and step, seed state, round IDs, per-round data digests,
and completed counters. Floating-point checkpoint values are stored as exact
IEEE-754 bit patterns, so JSON save/resume preserves the training state exactly.

The local fixture has hard caps: 4 MiB JSON input/checkpoint size, 32 vocabulary
entries, 8 selected problems and 8 optimizer steps per round, 16 generated
tokens, and 8 rounds per request.
These limits keep this reference route bounded; they do not define limits for a
future external backend. `NoFilter`, `PseudoVerificationOnly`, and
`PseudoVerificationAndDifficulty` allow selection controls. `SftGeneratedAnswer`
is an explicit baseline objective and is reported separately from OPST.

This is CPU-only mechanism evidence. The model is a linear causal categorical
policy, not a pretrained transformer. No model is downloaded, no GPU is used,
and a passed fixture does not establish LLM checkpoint compatibility, model
quality, or self-improvement.
