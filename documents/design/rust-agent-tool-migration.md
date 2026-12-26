<!--
@dependency-start
contract reference
responsibility Owns the complete Python-to-Rust migration scope and preservation contract for AgentCanon tools.
upstream design README.md AgentCanon documentation index
upstream design ../../CONTAINER_OPERATIONS.md consumer and shared-runtime ownership
upstream design ../../tools/catalog.yaml public commands and external provider identities
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/main.rs native command registration
downstream implementation ../../tools/bin/agent-canon stable native entrypoint
@dependency-end
-->

# Rust Agent Tool Migration

## Scope and Intent

AgentCanon tools use Rust or shell, including temporary scripts and inline
automation. The [catalog](../../tools/catalog.yaml) identifies public commands.
The Rust CLI owns application logic. Shell entry points pass native arguments,
streams, filesystem boundaries and exit status through to the command owner.

Tests supply inputs and independent oracles. Project templates, existing user
Python functions and explicitly selected third-party providers stay with their
respective owners. Retire obsolete dispatch, configuration, dependencies and
dedicated helpers together when moving a caller to an existing implementation.

## Runtime and External Providers

[Bootstrap](../../bootstrap.sh) distributes the native CLI and Codex files.
[Project runners](../../agents/skills/environment-maintenance.md) own experiments,
JAX execution, devices and model inputs. The optional
[CPython provider](../../tools/runtime/python-provider/README.md) uses PyO3 to
load existing proof traces and inspect their source. Its Python runtime belongs
to the selected environment. The standalone CLI uses a separate executable.
PDF reading uses [Poppler](../../references/README.md#optional-pdf--html-extraction).

## File boundaries

- The [runtime boundary](../../tools/runtime/dispatch/agent-canon/src/runtime_boundary.rs)
  owns external artifacts, locks and the restricted log spool.
- The [archive owner](../../tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs)
  resolves the destination. With `AGENT_CANON_PARENT_ROOT`, the Linux adapter
  checks the parent and source Git roots, the Git common directory and the
  destination's existing components against open directory identities.
- [Source mutation](../../tools/runtime/dispatch/agent-canon/src/source_mutation.rs)
  confines atomic writes, publication without replacement and removals to
  explicitly granted paths. The caller selects the operation and the output.

## Port Acceptance and Validation

Exercise the affected command with equivalent inputs. Check its output and
exit status, safety on failure, and the files its consumers actually use.
Retain independent oracles for memory safety, source isolation and
descriptor-relative access. [Native releases](../../tools/README.md#native-cli-release-workflow)
verify the distributed platforms.
