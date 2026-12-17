pub fn page_count(items: usize, page_size: usize) -> Result<usize, &'static str> {
    if page_size == 0 {
        return Err("page size must be nonzero");
    }
    Ok(items.div_ceil(page_size))
}
