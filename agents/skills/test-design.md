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

Start with the requested guarantees, input domain and reachable failure paths.
Check which properties the type system, existing tests and normal execution
already establish. For each remaining risk, choose a case that distinguishes
valid behavior from the suspected defect. Combine cases with equivalent
inputs and outcomes.

Follow the [test responsibility contract](../../documents/conventions/coding-conventions-testing.md#3-unit-test-contract).
The fixture provides the assumptions. The product API performs the operation.
An independent oracle verifies the property. For numerical behavior, retain
the agreed backend, error criterion and reference result.

## Implementation handoff

The read-only designer returns the risk, case and expected result. The
implementer repairs invalid setup in the fixture and missing behavior for
valid inputs in the API. Confirm changes to the agreed purpose, domain or
expected result before editing.
