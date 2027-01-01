<!--
@dependency-start
contract reference
responsibility Documents deterministic static-seed export and source-free consumer validation commands.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/template_bundle.rs owns producer export.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/docs.rs `docs check-bootstrap` owns source-free consumer validation.
upstream design ../contracts/static-seed-export.md owns seed content and consumer boundaries.
upstream design ../contracts/static-seed-allowlist.toml owns the sole exact-path allowlist.
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/template_tests.rs exercises producer export.
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/consumer_checks_native.rs exercises source-hidden consumer validation.
@dependency-end
-->

# Static Seed Commands

## Export

Export a commit that already contains the desired role files. The first command below generates a consumer-specific projection when preparing such a commit.

```bash
tools/bin/agent-canon evaluate-codex-agent-roles --root . --generate-role-views --projection consumer-static
```

Export the selected committed version to a fresh directory.

```bash
tools/bin/agent-canon template-bundle export --source-root . --source-ref HEAD \
  --profile static-seed --output /tmp/agent-canon-static-seed
```

The exporter checks the [permitted files and their contents](../contracts/static-seed-export.md) before writing. It reports `AGENT_CANON_STATIC_SEED=exported` or `fail`.

## Validate a Source-free Consumer

Use the [consumer check](../contracts/static-seed-export.md#source-free-consumer-validation) on the exported directory.
