# test-design
<!--
@dependency-start
contract skill
responsibility Designs runtime regression tests only for unresolved test-owned behavior risk.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/design/semantic-responsibility-contract.md semantic obligation and verification-owner contract
upstream design ../../documents/design/responsibility-rationale.md regression-test admission rationale
upstream design ../../documents/conventions/coding-conventions-testing.md reproduction evidence placement and lifecycle
upstream design long-form-writing.md distinguishes normative requirements from examples
@dependency-end
-->

## Procedure

Choose a case that distinguishes the required behavior from a plausible failure. Reuse existing evidence for equivalent cases. Keep the [expected result independent of the implementation](../../documents/conventions/coding-conventions-testing.md#3-unit-test-contract).

## Implementation handoff

The read-only designer returns risk, case and expected result. The implementer fixes invalid setup in the fixture and missing valid-input behavior in the API. Confirm changes to the agreed purpose, domain or expected result.
