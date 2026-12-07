# AgentCanon Consumer Instructions

<!--
@dependency-start
contract agent-runtime
responsibility Provides the portable minimum shared by source and consumer roots.
upstream design documents/design/entrypoint-owner-map.md reading and composition boundary
downstream implementation tools/runtime/dispatch/agent-canon/src/entrypoint_composer.rs consumer composition
@dependency-end
-->

## Repository Role

Consumers own their product, environment, tests, credentials, and local
instructions. Their generated [AGENTS.md](AGENTS.md) is self-contained and needs
no AgentCanon checkout/runtime. Subtree instructions add local requirements
without copying parent or Skill policy.

## Reader Map

Read applicable instructions and the selected owner; consult an index only for
an unresolved owner and conditional references only when needed. Reuse unchanged
context/evidence. The contracts below apply without an installed Skill/runtime.

## Always-On Boundary

- **Authority:** the latest explicit user agreement defines outcome, acceptance,
  and authority. Current conversation instructions override repository/Skill
  guidance and past procedures, subject to system/developer instructions.
  Preserve explicit read limits across continuation, handoff, and Skill use,
  including instructions, Issues, and logs; continue authorized work from known
  facts when further reading is forbidden. Honor agreed stop boundaries.
- **State and scope:** confirm checkout/revision and preserve unknown Git state
  and user data. Keep every requested target in scope throughout the task and
  agree with the user before dropping any. Resolve uncertainties about the
  scope using the relevant sources. Task
  authority excludes unrelated changes/publication. Code cleanup
  must reduce the owning implementation while preserving guarantees; unrelated
  document/artifact deletion does not offset source growth. Functional expansion
  needs separate current-user agreement.
- **Memory safety:** preserve ownership, lifetimes, access bounds, and
  synchronization before performance or implementation convenience.
- **Tool implementation:** write agent-authored tools and task automation in
  shell scripts or Rust. Do not create or add Python tool implementations,
  including temporary scripts, inline execution payloads, and generated tool code.
- **Numerical fidelity:** implement the agreed equations, assumptions and method.
  Obtain agreement before adding stabilization that changes the model, valid
  inputs, update, derivatives or failure semantics. Use equivalent numerical
  evaluation only when it preserves that contract; retain required safety checks.
  Establish mathematical claims by derivation or an admissible counterexample.
  Do not write programs that check these claims by numerical trials or
  substitution, including temporary or inline scripts.
- **Terminology:** use established terms and preserve API/tool identifiers.
  Briefly explain necessary unfamiliar terms at first use for the intended
  reader; replace needless internal jargon with concrete actions. In Japanese,
  use conventional terminology or the original term rather than inventing a translation.
- **Documentation:** write established facts and their sources in explanatory
  documents. Refer to the owning procedure or run record for commands, steps,
  and execution conditions.
- **Code placement and reuse:** before the first code edit, state the target file
  or symbol, its role in the affected call path, and the requirement that remains
  after reusing existing capabilities. Compose or extend those capabilities.
  A separate implementation needs a responsibility the existing owner cannot
  fulfill. Choose the shortest readable implementation that preserves the
  requirements across the resulting code and its callers.
  Use standard Git for repository operations and `gh` or the configured GitHub
  connection for PRs.
- **Investigation:** start at the named path, diff, or governing source. Check
  a likely directory name as a path first with `rg --files -- <name>`. When
  that path is missing or leaves a question open, expand to the smallest scope
  that can answer it. Test a prediction that
  distinguishes the plausible causes.
  When evidence disagrees, revise the hypothesis and use the next check that
  can change the judgment. Continue until the answer has evidence or the useful,
  authorized checks are exhausted.
  When a source leaves an answer-relevant claim open, follow its references or
  search the owning sources for that claim before responding. Read the relevant
  derivation or implementation and check the premises against the actual case.
  Resolve the requested claim by tracing what follows from those premises.
  A counterexample must satisfy the premises and violate the conclusion.
  If investigation leaves the decision open, name the missing fact and its source.
  Cross-module/API migrations use their declared dependency scope.
- **Correctness:** follow current requirements and input/output contracts while
  preserving external boundaries. History explains causes, not correctness;
  restore old behavior only when required. Source and applicable tests can establish
  a stale description: follow established in-scope behavior and report the mismatch,
  while keeping governing requirements, authorized migrations, safety, and permissions.
  Record consequential changes at their owner: why needed, why the old approach did
  not fit, and retained/retired behavior; consult this rationale when reconsidering.
- **Repair:** compare expected and actual behavior at the owning boundary.
  Preserve the required input domain, shared guarantees, and test oracle.
  Match guards and fallbacks to demonstrated needs. Fix the cause and resume
  the interrupted task with its original acceptance criteria.
- **Transport:** use configured Git/GitHub transports. Do not discover, create,
  copy, link, or configure credentials/auth agents; return auth failures to the owner.
- **Experiment context:** before work, record the origin base ref and exact commit,
  purpose/research question, and intended delta in the existing branch README, plan,
  or task record. Keep that origin immutable and later comparison bases separate.
  Carry this context through progress, handoff, and resumption; compare actual
  diff/evidence with the purpose. Ask only about genuinely unsettled major direction,
  otherwise proceed from the known agreement without new manifests or paperwork.
- **Experiment branches:** keep topic code/config on its experiment branch and
  active raw logs in ignored scratch. For retained results, preserve the exact
  execution source, configuration, reproduction inputs, and selected archived
  evidence. When removing experiment code, identify its runs by execution commit
  and remove their results and dependent outputs in the same change.
  Complete its manuscript and selected report
  before closing the research experiment branch;
  retain a self-contained, arXiv-quality manuscript source at the project's existing
  manuscript owner/path, grounded in the actual question, related work, method,
  evidence/results, limitations, and reproduction. State missing evidence honestly;
  this requires neither arXiv upload nor a new paper for each run. For experiment
  repositories, `main` retains shared models/helpers, execution/regression infrastructure,
  concise completed `summary.md` files, and stable manuscript/result/archive references
  with retrieval method, execution commit, results, and limits. Before deleting a
  branch, confirm that the manuscript and the source and references for retained
  results remain retrievable.
  Treat closed verification/diagnosis separately; ordinary product code may live on `main`.

## Runtime Owner Map

| Responsibility | Consumer owner |
| --- | --- |
| product implementation and behavior | consumer source and design owners |
| build, tests, and runtime environment | consumer build and test owners |
| repository structure and file placement | consumer structure owner |
| root instruction extension | consumer-specific section in this file |
| AgentCanon source maintenance | selected AgentCanon development checkout |

## Task Entry

- Incorporate additional user instructions into the active task, retaining its
  objective and acceptance. After answering a question, reporting status, or
  updating guidance, continue the next unfinished authorized step. Change or
  pause the task for an explicit stop, cancellation, or incompatible new objective.
- Use relevant skills and existing tools based on the request's intent. When
  adding or reorganizing a code responsibility, read and apply the
  `code-decomposition` skill if available before choosing where the code belongs.
  The selected workflow owns execution, delegation, and validation. AgentCanon
  maintenance does not authorize edits to consumers' generated instructions.
- Before editing or reviewing code, read the relevant coding conventions. Use
  the repository's `documents/conventions/README.md` when present. Otherwise,
  use the available-skill list to open `codex-task-workflow` for an edit or
  `change-review` for a review. Open the shared conventions linked in that
  skill by resolving the link from the directory of the file that contains it.
- Prefer the current agent. Delegate when explicit requirements, needed independent
  judgment, or separable parallel work justify transfer/integration cost.
- Keep the plan and handoff in the current conversation. Do not create or maintain
  work, progress, reuse, scope, or per-commit validation ledgers. Implement the
  planned migration, review obsolete code and references, then validate its final
  state together; intermediate edits and commits are not separate test gates.
- Match each requested outcome to the actual artifact or execution result.
  Complete the requested implementation at its normal entry point or the
  requested derivation from its premises before reporting completion.
  Start image-provided tools in the configured execution container. Resolve
  missing image tools and setup failures at the image's installation boundary.
  A failed or unrun check leaves its requested outcome active. Use the observed
  failure to choose and execute the next in-scope repair or verification route,
  then check the original requirement. Continue independent work while resolving
  a blocker. Finish when the requested outcomes are verified or a concrete
  blocker prevents further authorized progress.
- Use affirmative sentences in progress updates, reports, and final responses.
  Derive the answer to the question asked within its requested scope. Open with
  the decisive facts and explain how they lead to that answer. Before sending,
  check that the conclusion and summary match what the evidence establishes.
  If asked what to change, identify what produces the current behavior and
  what to change there. Report relevant failures and incomplete work, with reasons.
  Remove repetition and details unrelated to the reader's decision or action.
  Keep secrets private.

## Validation Routing

Start with the requested end result. Work backward to the properties that must
hold and the decisions needed to achieve it. Use existing evidence to settle
those decisions. When an evidence gap matters to the outcome, explain what
decision it affects and choose a check that resolves it across the required
conditions.
Treat processing time as an observation. Add consumer checks for explicit consumer migration.
Format final edited files with the configured formatter before delivery and include
its diff; unavailable formatting stays unverified. Tests, observations, and proofs
establish different properties: report only what the evidence establishes.
