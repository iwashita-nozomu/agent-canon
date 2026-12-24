# Coding Decision Methods
<!--
@dependency-start
contract reference
responsibility Documents Coding Decision Methods for this repository.
upstream design README.md notes lifecycle index
upstream design ../../conventions/software-engineering-principles.md canonical AgentCanon engineering policy and decision precedence
@dependency-end
-->

## Reader Map

Use this note for external methods; [software engineering principles](../../conventions/software-engineering-principles.md) owns the decision.

## Canonical Policy Boundary

Treat external methods as design or review evidence, not as new mandatory steps, checkers or receipts. The canonical policy owns correctness, simplicity, ownership, verification and migration closure.

## Scope

Use for implementation and review choices where outside methods improve judgment, not simple translation, chat or a one-off command.

## Known

SWEBOK Construction covers detailed design, coding, debugging, test, dependency, quality and feedback. Reduce complexity after correctness; reuse libraries, framework, modules or COTS before adding new machinery. Weigh dependency license, supply-chain, build and defect costs. Sketch failing cases when behavior is uncertain and use coherent validated increments.

## Coding Task Decision Ladder

Read the request and owner contract; map requirements and verification evidence. Compare only relevant alternatives and reuse existing assets. Review against code health and actual behavior, fix product confusion at its source, and close with readback and disposition of findings.

## Architecture And Design Decisions

ATAM makes quality tradeoffs explicit (modifiability, security, performance, availability). For significant choices capture context, options/reasons, validation and rollback. GDS ADRs record title, status, context, decision and consequences in version control; unimplemented decisions remain follow-up unless explicitly deferred or rejected.

## Code Review Decision Rules

Google favors improved code health over perfection and facts/standards over taste. Review relevant system context, design, behavior, complexity, tests, naming, explanations, consistency and docs. Match tests to risk; explain why only where the code cannot. Keep changes self-contained without dropping required migrations. Fix unclear code/docs before explaining in a thread; disagreement should state tradeoffs and the original goal.

## Repo Use

Follow the owning scope and validation through implementation, review and authorized delivery. Do not mix unrelated refactors, protocols, flags or experiments.

## Practical Commands Or Paths

- [documents/conventions/software-engineering-principles.md](../../conventions/software-engineering-principles.md)
- `documents/notes/knowledge/`
- `reports/agents/<run-id>/user_request_contract.md`
- `reports/agents/<run-id>/closeout_gate.md`

## References

- IEEE Computer Society, [SWEBOK Guide v4.0a](https://ieeecs-media.computer.org/media/education/swebok/swebok-v4.pdf), Software Construction KA, accessed 2026-04-10.
- Carnegie Mellon SEI, [The Architecture Tradeoff Analysis Method](https://www.sei.cmu.edu/library/the-architecture-tradeoff-analysis-method/), 1998, accessed 2026-04-10.
- Google Engineering Practices, [The Standard of Code Review](https://google.github.io/eng-practices/review/reviewer/standard.html), accessed 2026-04-10.
- Google Engineering Practices, [What to look for in a code review](https://google.github.io/eng-practices/review/reviewer/looking-for.html), accessed 2026-04-10.
- Google Engineering Practices, [Small CLs](https://google.github.io/eng-practices/review/developer/small-cls.html), accessed 2026-04-10.
- Google Engineering Practices, [How to handle reviewer comments](https://google.github.io/eng-practices/review/developer/handling-comments.html), accessed 2026-04-10.
- GOV.UK Government Digital Service, [Documenting architecture decisions](https://gds-way.digital.cabinet-office.gov.uk/standards/architecture-decisions.html), reviewed 2026-03-05, accessed 2026-04-10.
