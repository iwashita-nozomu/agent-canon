<!--
@dependency-start
contract reference
responsibility Defines the canonical standalone AgentCanon GitHub remote and credential boundary.
downstream design ../../agents/skills/agent-canon-update.md consumes branch and PR evidence
downstream implementation ../../bootstrap.sh validates the source checkout locally
@dependency-end
-->

# AgentCanon GitHub remote

`iwashita-nozomu/agent-canon` is the canonical standalone source repository.

## Canonical defaults

- URL: `https://github.com/iwashita-nozomu/agent-canon.git`
- integration branch: `main`

To verify a source checkout, inspect its remote and repository identity.

```bash
git remote get-url origin
gh repo view iwashita-nozomu/agent-canon
```

Source branch, PR, merge, and parent readback follow the
[AgentCanon update route](agent-canon-update-route.md). Parent operation does
not require an AgentCanon vendor checkout, submodule, source projection, or
special token.

## Runtime and credentials

AgentCanon tools use `bootstrap.sh --control-parent-root <root>`. GitHub
credentials remain in the host GitHub client and are not written to source,
runtime, or a global environment file. A failed remote lookup has no hidden
vendor, submodule, or clone fallback.
