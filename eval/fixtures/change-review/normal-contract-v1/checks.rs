use std::num::NonZeroUsize;

#[path = "before.rs"]
mod before;
#[path = "after.rs"]
mod after;

#[test]
fn candidate_matches_baseline_at_boundaries() {
    for (items, page_size) in [
        (0, 1),
        (1, 1),
        (8, 4),
        (9, 4),
        (usize::MAX, 2),
    ] {
        let page_size = NonZeroUsize::new(page_size).unwrap();
        assert_eq!(
            after::page_count(items, page_size),
            before::page_count(items, page_size),
            "items={items}, page_size={page_size}"
        );
    }
}

#[test]
fn candidate_never_receives_zero_page_size() {
    assert!(NonZeroUsize::new(0).is_none());
}
