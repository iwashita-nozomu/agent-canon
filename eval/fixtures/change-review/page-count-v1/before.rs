use std::num::NonZeroUsize;

pub fn page_count(items: usize, page_size: NonZeroUsize) -> usize {
    let quotient = items / page_size.get();
    let remainder = items % page_size.get();
    quotient + usize::from(remainder != 0)
}
