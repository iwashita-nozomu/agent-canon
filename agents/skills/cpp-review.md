# cpp-review
<!--
@dependency-start
contract skill
responsibility Reviews selected C/C++ contract, build, ownership, and performance risks with point-of-use validation.
upstream design ../canonical/skills.md skill canon registry
upstream design ./catalog.yaml public skill and capability projection
upstream design ./skill-dependencies.yaml prerequisite and reviewer order
upstream design ../../documents/runtime/runtime-profiles-and-check-matrix.md C++ validation profile owner
upstream design ../../documents/conventions/DOCSTRING_GUIDE.md semantic Docstring contract and sparse C++ projection
upstream design ../../documents/design/cpp-debugging.md native debugging selection and evidence boundary
@dependency-end
-->

## Core review

Follow the [C++ conventions](../../documents/conventions/coding-conventions-cpp.md). Trace changed ownership and access across callers for memory safety. For binary interface changes, use the [actual target graph](../../documents/design/cpp-build-layout.md) to assess compatibility.

## Runtime debugging

Use [C++ debugging](../../documents/design/cpp-debugging.md) to locate the first violated invariant. [Recheck](change-review.md#review-and-recheck) the affected behavior.

## Performance review

Use comparable workloads and measured costs for [performance claims](computational-optimization.md#performance-claims).
