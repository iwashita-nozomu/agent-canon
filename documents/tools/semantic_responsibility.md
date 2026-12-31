<!--
@dependency-start
contract design
responsibility Documents the native semantic responsibility contract checker usage.
upstream design ../design/semantic-responsibility-contract.md semantic responsibility contract schema
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/semantic_responsibility.rs validates schema, identity, and references
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/consumer_checks_native.rs validates focused checker behavior
@dependency-end
-->

# check-semantic-responsibility-contract

The native checker validates the structure and references of a supplied
[responsibility contract](../design/semantic-responsibility-contract.md).
It resolves `repo:` and `artifact:` paths within their respective roots.

```bash
agent-canon check-semantic-responsibility-contract --root . \
  --template templates/documents/semantic-responsibility-contract.template.toml
```

To check a saved instance, pass `--instance <file>` and `--artifact-root <directory>`.
