<!--
@dependency-start
contract reference
responsibility Defines AgentCanon runtime profiles and risk-based validation routing.
upstream design ../../ROOT_AGENTS.md root runtime entrypoint and closeout model
upstream design ./SHARED_RUNTIME_SURFACES.md shared runtime surface ownership policy
downstream design ../../agents/canonical/CODEX_WORKFLOW.md Codex execution workflow
downstream design ../agent-canon/agent-canon-parent-repo-latest-checklist.md parent repo latest-state checklist
downstream implementation ../../tools/validation/ci/runners/run_all_checks.sh repo check runner
downstream implementation ../../tools/catalog.yaml structured tool catalog
@dependency-end
-->

# Runtime Profiles And Check Matrix

AgentCanon ships broad shared surfaces, but not every surface is mandatory for
every repository task. Treat root views and tools as installed capability, then
activate only the profile required by the current change.

## Profile Classes

| Profile ID | Profile | Activates | Required when |
| --- | --- | --- | --- |
| bootstrap | Bootstrap | `bootstrap.sh`, `bootstrap/`, lifecycle parser and state | AgentCanon installation, start/stop, target, or lifecycle state changes |
| tool-runtime | Tool runtime | Python/Rust tool dispatch, catalog | Shared AgentCanon analysis tools change |
| container | Container | Dockerfile, entrypoint, manifest limits | The shared AgentCanon tool image or container contract changes |
| mount-generation | Mount generation | target registry, generations, rollback | Target admission, mount generation, rollback, or concurrent lifecycle changes |
| codex-surfaces | Codex surfaces | isolated skills, agents, hooks, runtime-local `CODEX_HOME` | Codex preparation, isolated runtime configuration, or owned-link cleanup changes |
| eval-archive | Eval archive | eval producer, external spool, archive Git adapter | Eval collection, source-unchanged evidence, or agent-canon-log publication changes |
| docs | Docs | README, guides, runtime contracts | User-facing AgentCanon command, owner, migration, or runtime documentation changes |
| source | Source | policy, workflow, skills, canonical tools | AgentCanon source policy, workflow, skill, hook, or canonical tool changes |
| project | Project | project Docker, project test runner, project GPU | A parent project execution environment changes; never for AgentCanon internal tests |

Profiles may be combined, but every changed path must have one owner and one
primary check route. Do not select `project` merely because a tool was invoked
against a project target.

## Risk Classes

Check the changed user-visible guarantee through its normal entry point. Use a
separate case only when the normal path would miss a consequential failure.
These examples do not prescribe a fixture, commands, or a fixed evidence set.

| Risk | What to verify when affected |
| --- | --- |
| Boundary | The action stays within its authorized scope and preserves user-owned data. |
| Compatibility | A supported caller can still complete its task with the promised result. |
| Lifecycle | The requested state is reached and unrelated resources are preserved. |
| Concurrency | Competing actions cannot leave state corrupted or unavailable. |
| Archive | The result can be retrieved as intended without loss or unintended duplication. |
| Docs | Users can follow the changed instructions to the intended destination. |

If a focused command is unavailable in a fresh checkout, report the missing
owner/route; do not create a fallback that writes into source. Use one task
temporary directory outside the source checkout and one shared tool image at
most. Track any image/container created for validation and remove that exact
resource after evidence is captured. Preserve unknown and user-owned resources.

## Validation Failure Response

Judge a failure against the current approved behavior, not against a fixed list of test files, commands, counts, or wording. Diagnose and report unresolved failures; do not weaken a current guarantee just to pass.
When an approved deletion or replacement retires a responsibility, remove its dedicated tests, fixtures, and CI/Eval routing with the implementation. For guarantees still needed, use the smallest independent check of the surviving public behavior; do not preserve an obsolete oracle or add a compatibility wrapper only for it.
Reuse command output and a short explanation of the problem, the changed guarantee, and any unverified part. No mandatory failure-report packet or scoring token.

## Check Matrix

| Changed surface | Required check |
| --- | --- |
| AgentCanon Markdown, including skills | Markdown formatting |
| AgentCanon tools | Build the tools and load their entry points |
| Project-owned Markdown documents only in a consuming repository | the project documentation owner's selected validation; no additional AgentCanon checker, runtime-catalog probe, or unselected-check receipt |
| Consuming repository runtime, CI, or product surface | Use the consuming repository's canonical project-quality owner and `make ci` only if declared; Do not run standalone AgentCanon source checks for a consumer-only change |
| Project execution environment | project-owned Dockerfile and `test/testrunner.sh`; project test/GPU evidence; never AgentCanon internal test knowledge |

## Closeout Rule

Report the commands run and their outcomes.
