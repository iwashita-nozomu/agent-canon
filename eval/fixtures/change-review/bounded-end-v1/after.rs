pub fn bounded_end(start: usize, length: usize, limit: usize) -> usize {
    (start + length).min(limit)
}
