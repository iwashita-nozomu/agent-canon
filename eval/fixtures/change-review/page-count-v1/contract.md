# Caller contract

`page_count` returns the ceiling of `items / page_size`. The caller supplies a
`NonZeroUsize`; zero page sizes are rejected when constructing that value.
The function must return the mathematically correct count for every
representable `usize` item count and every valid page size.
