<!--
@dependency-start
contract reference
responsibility Documents deterministic static-seed export and source-free consumer validation commands.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/template_bundle.rs owns producer export.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/docs.rs `docs check-bootstrap` owns source-free consumer validation.
upstream design ../contracts/static-seed-export.md owns seed content and consumer boundaries.
upstream design ../contracts/static-seed-allowlist.toml owns the sole exact-path allowlist.
downstream implementation ../../tests/agent_tools/test_export_static_seed.py exercises producer export.
downstream implementation ../../tests/tools/test_check_bootstrap_docs.py exercises source-hidden consumer validation.
@dependency-end
-->

# Static Seed Commands

## Export

Prepare the consumer-static role projection with the existing materializer, then commit it before export; the mode changes no schema or `projection_digest` fields.

```bash
tools/bin/agent-canon evaluate-codex-agent-roles --root . --generate-role-views --projection consumer-static
tools/bin/agent-canon template-bundle export --source-root . --source-ref HEAD \
  --profile static-seed --output /tmp/agent-canon-static-seed
```

The output must not exist; allowlist and payload are exact bytes from one local commit, not worktree/network. Reject nonallowed, nonregular, executable, runtime/updater, network/secret content and unresolved role references before writes. Output `AGENT_CANON_STATIC_SEED=exported` or `fail`.

## Validate a Source-free Consumer

Hide AgentCanon source and run `tools/bin/agent-canon docs check-bootstrap --root /tmp/agent-canon-static-seed --static-seed-consumer`. Verify consumer provenance, regular files, closed role references and absence of forbidden runtime paths; success prints `Static seed consumer check passed`. Selected qualification fixtures: `tests.agent_tools.test_export_static_seed` and `tests.tools.test_check_bootstrap_docs`.
