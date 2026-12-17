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

## Purpose

Use `test-design` after the owning contract and implementation mechanism are known, and only when a concrete runtime behavior risk is not already closed by static analysis, an existing checker, type/lint/docs validation, or focused integration evidence. Tests are discriminators for behavior; metadata completeness is not the oracle.

The `test_designer` role is read-only. It returns the unresolved risk, the
smallest useful test case, and its independent oracle to the assigned
implementer. It does not edit or run tests, create commits, or require a test
SHA. The write-authorized implementer owns any accepted test addition and its
selected validation.

## Procedure

1. Read the changed implementation, contract, reachable state transition, and
   already-selected validation. Activate this skill only when a concrete runtime
   behavior risk remains open and a stable observable can distinguish correct from
   incorrect behavior.
2. Derive the smallest case from the contract or an independently justified
   reference. Identify its input assumptions, the target API action, and the
   required observable property using the
   [test responsibility contract](../../documents/conventions/coding-conventions-testing.md#3-unit-test-contract).
   When the source is a specification, distinguish its requirement from an
   illustrative example or recommendation using
   [specification input](long-form-writing.md#specification-input); do not treat
   a sample as the full oracle unless the source makes it normative.
   Trace the actual setup-to-API-to-observable path; fixtures and mocks must
   reach the owning logic rather than replace it. When useful, classify the case
   with the [test classification axes](../../documents/conventions/coding-conventions-testing.md#test-classification-axes);
   the axes are optional labels, not a checklist or a reason to duplicate cases.
3. Keep the existing test oracle and wiring when they are correct. If source
   evidence shows the oracle or test setup is wrong, report the evidence and
   route the change to its owner; do not change expected values, paths,
   configuration, fixtures, skips, or product code from the read-only design
   role.
4. Reuse an existing property, table, or integration case when it distinguishes
   the same invariant. Otherwise return one minimal case only when the risk
   remains uncovered. State its required inputs, API action, independent oracle,
   expected property, and limits.
5. For [numerical behavior of a product API](../../documents/conventions/coding-conventions-testing.md#31-数値挙動の検証),
   identify the existing test owner, independent oracle, and configured backend.

## Implementation handoff

When a write-authorized implementer separately accepts the test plan, preserve
the agreed assumptions, input domain, API action, required property, and
existing oracle. Follow the parent-selected validation route and use the
focused test owner. Repair the owning API if valid input exposes missing
behavior; do not add a wrapper or weaken the oracle. Record the command, result,
and commit facts only where the existing delivery record requires them.

## Boundary

Tests are evidence for behavior, not metadata completeness, coverage counts, private
layout, no-crash results, or a replacement for the owning checker. A design plan is
conditional on an unresolved oracle or failure risk. Do not add a new schema,
mutation framework, approval gate, ledger, or mandatory test plan.
