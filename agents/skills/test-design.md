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

Identify guarantees, valid inputs and reachable failures not already established by types, existing tests or ordinary execution. Choose distinguishing cases and combine equivalent ones. Use the [fixture/API/independent-oracle contract](../../documents/conventions/coding-conventions-testing.md#3-unit-test-contract); keep the agreed numerical backend, error criterion and reference result.

## Implementation handoff

The read-only designer returns risk, case and expected result. The implementer fixes invalid setup in the fixture and missing valid-input behavior in the API. Confirm changes to the agreed purpose, domain or expected result.
