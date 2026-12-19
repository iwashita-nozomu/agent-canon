use std::num::NonZeroUsize;

pub fn page_count(items: usize, page_size: NonZeroUsize) -> usize {
    items.div_ceil(page_size.get())
}
