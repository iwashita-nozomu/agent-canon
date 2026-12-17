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

Source of truth: [runtime-profiles-and-check-matrix.json](runtime-profiles-and-check-matrix.json).

AgentCanon ships broad shared surfaces, but not every surface is mandatory for
every repository task. Treat root views and tools as installed capability, then
activate only the profile required by the current change.
Each profile ID is a canonical inventory key.

## Profile Classes

| Profile ID | Profile | Activates | Required when |
| --- | --- | --- | --- |
| bootstrap | Bootstrap | `bootstrap.sh`, `bootstrap/`, lifecycle parser and state | AgentCanon installation, start/stop, target, or lifecycle state changes |
| tool-runtime | Tool runtime | Python/Rust tool dispatch, catalog, LSP | Shared AgentCanon analysis tools or language servers change |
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

| Risk | Examples | Required validation |
| --- | --- | --- |
| boundary | new mount, path default, write location, credential route | source before/after fingerprint, resolved paths, negative escape test |
| compatibility | CLI rename, catalog entry, execution-plane change | schema-v2 parity fixture for argv/cwd/streams/exit/signal/writes |
| lifecycle | install/start/stop/gc/uninstall, image/container ownership | exact IDs, labels, limits, health and absence readback |
| concurrency | target add, rollback, task admission | lock trace, active count, candidate/old generation evidence |
| archive | collect/sync, branch, push, readback | local spool, remote ref/tree/blob digest, duplicate/conflict result |
| docs | user route, owner, migration, issue reference | link/header check and clean command examples |

If a focused command is unavailable in a fresh checkout, report the missing
owner/route; do not create a fallback that writes into source. Use one task
temporary directory outside the source checkout and one shared tool image at
most. Track any image/container created for validation and remove that exact
resource after evidence is captured. Preserve unknown and user-owned resources.

## Validation Failure Response

After any validation test/check failure, do not simplify, revert, delete intended behavior/tests, weaken the oracle, or downscope required validation just to pass.
First record the five machine fields: `failing_contract`, `observation_level`, `cause_classification`, `intent_preservation`, and `evidence`.
This runtime-profile inventory JSON is the canonical validation-failure-response taxonomy owner. [documents/runtime/runtime-profiles-and-check-matrix.md](runtime-profiles-and-check-matrix.md) is the generated reader projection, while [agents/canonical/CODEX_WORKFLOW.md](../../agents/canonical/CODEX_WORKFLOW.md), [agents/canonical/CODEX_SUBAGENTS.md](../../agents/canonical/CODEX_SUBAGENTS.md), [agents/TASK_WORKFLOWS.md](../../agents/TASK_WORKFLOWS.md), and [documents/conventions/REVIEW_PROCESS.md](../conventions/REVIEW_PROCESS.md) are workflow, handoff, reader-map, or checklist projections that must cite this inventory instead of defining separate slug lists.
Repair with approved intent preserved or escalate before intent change.

Required machine fields:

- `failing_contract`
- `observation_level`
- `cause_classification`
- `intent_preservation`
- `evidence`

Valid `cause_classification` values are:

- `implementation_bug`
- `test_oracle_spec_mismatch`
- `fixture_environment_issue`
- `stale_generated_artifact`
- `pre_existing_unrelated_failure`
- `approved_design_user_request_conflict`

Valid `intent_preservation` values are:

- `repair_same_intent`
- `redesign_same_intent`
- `escalate_design_conflict`

Intent preservation routes:

- repair_same_intent: repair the owning code, config, docs, workflow, fixture, environment, generated artifact, test oracle, or residual evidence route while preserving approved intent
- redesign_same_intent: return to design/test planning while preserving the same approved intent
- escalate_design_conflict: escalate approved-design/user-request conflict before any intent change

## Check Matrix

| Changed surface | Required check |
| --- | --- |
| Standalone AgentCanon design or operations Markdown only (excluding agents/skills/) | Run `tools/bin/agent-canon docs check` and changed-file dependency header checks; The standalone PR workflow selects the `docs` static-gate unit |
| Project-owned Markdown documents only in a consuming repository | the project documentation owner's selected validation; no additional AgentCanon checker, runtime-catalog probe, or unselected-check receipt |
| Python code/tests | targeted `pytest`; `python3 -m pyright`; `python3 -m ruff check ...` |
| Standalone AgentCanon Skill prose, route, catalog, or dependency source | Run `tools/bin/agent-canon classify-path-risk` on changed paths and execute its selected units once; Skill Markdown selects docs+eval, catalog/dependency inputs select contracts+eval; Run `bash tools/analysis/dependencies/run_repo_dependency_review.sh` only for canonical dependency source or dependency-header changes; Standalone source PR checks run in `.github/workflows/agent-canon-static-gates.yml`; no `make agent-canon-pr-check` target exists |
| Standalone AgentCanon Rust tool, hook, workflow, or runtime implementation | Run `tools/bin/agent-canon classify-path-risk` on changed paths and execute its selected units once; Run tool drift, runtime, or generated-view checks only when the owning selector or contract requires them; Standalone source checks use `.github/workflows/agent-canon-static-gates.yml`; consuming-repository `make ci` is a separate owner |
| Standalone AgentCanon bootstrap or runtime boundary | Classify changed paths and run selected static-gate units; bootstrap changes select workflow/container and may also select eval; For a local lifecycle change, use the existing install/start/target/tool route and matching stop/gc/uninstall readback |
| Consuming repository runtime, CI, or product surface | Use the consuming repository's canonical project-quality owner and `make ci` only if declared; Do not run standalone AgentCanon source checks for a consumer-only change |
| Python/Rust tool runtime or LSP | targeted tool-dispatch and runtime-artifact tests; schema-v2 parity evidence for argv/cwd/streams/exit/signal/writes; creator-owned temporary-path cleanup receipt and absence readback |
| Docker image or shared container | container contract tests; one labeled shared image build when Docker is available; non-root, read-only source, bounded resource and LSP readback |
| Target mount or generation | target registry and generation tests; lock, active-task, candidate-health, rollback and atomic-switch evidence |
| Codex isolated surfaces | bootstrap Codex tests and manifest readback; runtime-local `CODEX_HOME` isolation; collision and foreign-link negative cases |
| Eval collection or archive publication | runtime artifact/archive tests; local bare-remote E2E; source unchanged, pending spool, branch and remote readback evidence |
| Project execution environment | project-owned Dockerfile and `test/testrunner.sh`; project test/GPU evidence; never AgentCanon internal test knowledge |

## Closeout Rule

Do not turn optional profiles into hidden mandatory work. If a profile is not
activated by the changed paths, user request, or risk class, record it as
`not_applicable` instead of running or explaining its checks.
