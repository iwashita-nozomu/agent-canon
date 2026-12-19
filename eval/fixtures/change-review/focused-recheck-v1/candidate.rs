pub fn bounded_end(start: usize, length: usize, limit: usize) -> usize {
    start.saturating_add(length).min(limit + 1)
}
