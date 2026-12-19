# Caller contract

`bounded_end` returns `min(saturating_add(start, length), limit)`. This is the
range endpoint contract used by callers that accept arbitrary `usize` offsets.
It must not panic or wrap when `start + length` exceeds the representable
range.
