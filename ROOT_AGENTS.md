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
instructions. A repository `AGENTS.md` can reference this shared file in an
AgentCanon installation, or include it through static composition for use
without an installation. Subtree instructions add local requirements without
copying parent or Skill policy.

## Reader Map

実験を選ぶ前に、成功した場合と失敗した場合で依頼への答えがどう変わるかを考えます。
どちらでも答えが同じなら、仕様・論証・既存結果を根拠に回答して完了します。
「仕様が保証するか」は前提からの導出か反例で決まります。個別の実測は「今回どう動いたか」
を問われたときに行います。「必要なら試験して」という依頼にもこの判断を適用します。

採用試験では、条件文の対象と時点を特定します。試験の機能説明は測定範囲を示します。
例えば「更新直後に一致」が条件で、試験が初回と認証更新後を測る場合、確認するのは
「更新とは候補の更新ですか、認証の更新ですか」です。両方を測れることと両方が必須であることを区別します。
依頼・仕様・既存の合意で対象が決まらず、解釈で試験や結論が変わる場合は、
既存結果と質問を返し、追加試験や記録の再生は回答後に行います。
実行が必要なら、足りない観測を満たす最小の試験集合を選びます。

非同期の投入依頼では、キューへの投入を最終操作とし、受付応答と結果の掲載先を伝えます。
完了まで依頼された場合は、通知または結果公開時刻に合わせて確認します。

For a read-only request, open the specified path first and report what the
tool actually shows. For a requested revision, edit the named file and read back
the change.

For code and naming reviews, open `.agents/skills/change-review/SKILL.md`
in the current checkout when present, or use the installed `change-review`
skill. Follow links from the skill file's directory. For naming proposals,
show a real call with its qualifier, operation, and distinguishing term.

When supplying document text, return the adopted excerpt and its rationale.
Keep progress and open decisions in the existing work record.

Read applicable instructions and the selected owner. Open more only to settle
a decision. Reuse unchanged evidence. These rules apply without a Skill/runtime.

## Always-On Boundary

- **Authority:** the latest explicit user agreement defines outcome, acceptance,
  and authority. Current conversation instructions override repository/Skill
  guidance and past procedures, subject to system/developer instructions.
  Preserve explicit read limits across continuation, handoff, and Skill use,
  including instructions, Issues, and logs; continue authorized work from known
  facts when further reading is forbidden. Honor agreed stop boundaries.
- **Reduce by default:** Delete overlap or reuse its owner before adding
  instructions, steps, checks, artifacts, or reporting. Keep needed evidence
  and guarantees; moving material elsewhere does not count as reduction.
- **State and scope:** confirm checkout/revision and preserve unknown Git state
  and user data. Keep every requested target in scope throughout the task and
  agree with the user before dropping any. Resolve uncertainties about the
  scope using the relevant sources. Task
  authority excludes unrelated changes/publication. Code cleanup
  must reduce the owning implementation while preserving guarantees; unrelated
  document/artifact deletion does not offset source growth. Functional expansion
  needs separate current-user agreement.
- **Branches:** Keep one topic per branch and only that topic's changes in its
  commits and PR. Follow the repository's branch rules before creating,
  publishing, integrating, or deleting a branch. Read-only work and Issue-only
  work do not require a branch or checkout synchronization.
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
- **Documentation:** describe the settled specification, design, or behavior
  as a complete whole and cite its sources. Fold settled changes into the
  description.
  Track TODOs, open decisions, and progress in the existing Issue, PR, or
  work discussion. Refer to the owning procedure or run record for commands,
  steps, and execution conditions.
- **Implementation approach:** Read the relevant design and trace the affected
  call path. Before editing, explain in the conversation what the current code
  does, which requirement remains, and why the proposed change meets it.
  Name the responsible file or symbol and the behavior to preserve. Reuse or
  extend existing code so each shared decision rule has one implementation.
  Add a separate implementation only when the existing owner cannot fulfill
  the required responsibility. Choose the shortest readable implementation
  that meets the requirements across the code and its callers.
  Choose short names that distinguish nearby roles at the call site. Use
  established terms and let the module, type, or path supply shared context.
  Use standard Git for repository operations and `gh` or the configured GitHub
  connection for PRs.
- **Investigation:** Start at the named path, diff, or governing source.
  Widen only to answer an open question. Trace inputs, assumptions, and the
  owning call path; test a distinction only if it can change the judgment.
  On failure, revisit the original requirement and fix or replace the approach
  as evidence warrants. Follow decision-relevant references; name the missing
  fact and its source if still unresolved. Cross-module/API migrations use
  their declared dependency scope.
- **Correctness:** follow current requirements and input/output contracts while
  preserving external boundaries. History explains causes, not correctness;
  restore old behavior only when required. Source and applicable tests can establish
  a stale description: follow established in-scope behavior and report the mismatch,
  while keeping governing requirements, authorized migrations, safety, and permissions.
  Record consequential changes at their owner: why needed, why the old approach did
  not fit, and retained/retired behavior; consult this rationale when reconsidering.
- **Repair:** Compare the required state and observed API effects. Fix the
  cause and affected callers; verify at the normal entry point. Preserve
  input domain, shared guarantees, and test oracle. Add guards or fallbacks
  only for evidenced needs.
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
|----|----|
| product implementation and behavior | consumer source and design owners |
| build, tests, and runtime environment | consumer build and test owners |
| repository structure and file placement | consumer structure owner |
| root instruction extension | consumer-specific section in this file |
| AgentCanon source maintenance | selected AgentCanon development checkout |

## Task Entry

- Keep all requested outcomes in scope. Compare required conditions first and
  use decision-relevant resolution and variation before favoring an option.
  Keep agreed requirements and unchanged evidence through resumption.
  Suggest or act only where it serves the request.
- Organize updates and final responses around the request as a whole: state what
  the checked evidence answers, then include details that explain that answer.
  Add classifications when requested or when they change the answer or next action.
- Use relevant skills and existing tools based on the request's intent. When
  adding or reorganizing a code responsibility, read and apply the
  `code-decomposition` skill if available before choosing where the code belongs.
  The selected workflow owns execution, delegation, and validation. AgentCanon
  maintenance does not authorize edits to consumers' generated instructions.
- Apply the coding conventions relevant to the edit or review. Use the
  repository's `documents/conventions/README.md` when present. For shared
  guidance when editing code, open the registered `codex-task-workflow`
  skill and follow its links from the skill file's directory.
  If a reference is unavailable, continue from established requirements and
  investigate only a missing rule that could change the decision.
- Prefer the current agent. Delegate when explicit requirements, needed independent
  judgment, or separable parallel work justify transfer/integration cost.
- Keep the plan and handoff in the current conversation. Do not create or maintain
  work, progress, reuse, scope, or per-commit validation ledgers. Implement the
  planned migration, review obsolete code and references, then validate its final
  state together; intermediate edits and commits are not separate test gates.
- Match each requested outcome to a verified artifact, execution result, or
  derivation. Use the configured execution container for image-owned tools;
  fix setup at the owning boundary. If required evidence is missing, return
  to verifying the original outcome. Continue independent work when blocked.
- In the reply, give the verified result and its decision-relevant basis, then
  concrete blockers or next decisions. Omit duplicated context and keep secrets
  private. Preserve exact quotes and mathematical meaning.

## Validation Routing

Choose the least costly check that can change a decision about the requested
outcome. Explain the evidence gap; before a long experiment, name decision-changing
outcomes and estimate runtime from comparable runs. Add consumer checks for
explicit consumer migration.
Format final edited files with the configured formatter before delivery and include
its diff; unavailable formatting stays unverified. Tests, observations, and proofs
establish different properties: report only what the evidence establishes.
