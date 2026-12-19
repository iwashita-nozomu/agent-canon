extern crate page_count;

use std::num::NonZeroUsize;

fn main() {
    let pages: usize = page_count::page_count(9, NonZeroUsize::new(4).unwrap());
    assert_eq!(pages, 3);
}
