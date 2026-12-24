<!--
@dependency-start
contract design
responsibility Documents the native semantic responsibility contract checker usage.
upstream design ../design/semantic-responsibility-contract.md semantic responsibility contract schema
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/semantic_responsibility.rs validates schema, identity, and references
downstream implementation ../../tests/agent_tools/test_check_semantic_responsibility_contract.py validates focused checker behavior
@dependency-end
-->

# check-semantic-responsibility-contract

Fail-closed schema, identity and locator check; validates templates, run fields, deltas, primary owner, supporting property/role, test-to-removal witness, declared hard edges and empty structural mandates. It does not score, set sizes/shapes, select owners or establish implementation adequacy.

## Command

```bash
tools/bin/agent-canon check-semantic-responsibility-contract --root . \
  --template templates/documents/semantic-responsibility-contract.template.toml \
  --instance reports/agents/<run-id>/semantic_responsibility_contract.toml \
  --artifact-root reports/agents/<run-id>
```

Pass template and instance together to check both; only relative `repo:` or `artifact:` locators, no traversal/symlink.

## Evidence boundary

The [contract](../design/semantic-responsibility-contract.md) owns policy; the template is reusable shape. Retain populated instances only in the current run bundle, referenced from active design `source_refs`. Actual hard-edge closure, grouping, properties and obligations need primary owner evidence and design review.
