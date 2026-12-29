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

For C++, check headers, definitions and callers against the
[C++ coding conventions](../../documents/conventions/coding-conventions-cpp.md), including namespace scope.
Trace ownership, object lifetimes, bounds, aliasing and synchronization across
callers, including failure paths. Check public headers, ABI, linkage, build
flags and affected consumers against the [actual target graph](../../documents/design/cpp-build-layout.md).
Use the project's native build and tests to [recheck findings](change-review.md#review-and-recheck).

## Runtime debugging

For crashes, hangs or races, use [C++ debugging](../../documents/design/cpp-debugging.md)
to connect the observed input and failing operation to the first violated
invariant. Check the repair under the same conditions.

## Performance review

Compare equivalent workloads, outputs, compiler settings and resources.
Check allocation, copying, layout and contention against measured evidence.
Use [numerical review](computational-optimization.md) for convergence and
accuracy claims. Check public documentation against the resulting interface.
