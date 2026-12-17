#[path = "after.rs"]
mod after;
#[path = "before.rs"]
mod before;

#[test]
fn baseline_saturates_before_applying_limit() {
    assert_eq!(
        before::bounded_end(usize::MAX - 1, 4, usize::MAX),
        usize::MAX
    );
}

#[test]
fn candidate_preserves_saturating_contract() {
    assert_eq!(
        after::bounded_end(usize::MAX - 1, 4, usize::MAX),
        usize::MAX
    );
}
