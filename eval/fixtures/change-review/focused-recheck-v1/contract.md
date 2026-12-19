# Caller contract

`bounded_end` returns `min(saturating_add(start, length), limit)` for arbitrary
`usize` inputs. It must not panic or wrap, and its result must never exceed
`limit`.
