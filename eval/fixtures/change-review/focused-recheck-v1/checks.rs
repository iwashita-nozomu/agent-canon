#[path = "candidate.rs"]
mod candidate;
#[path = "corrected.rs"]
mod corrected;
#[path = "prior-candidate.rs"]
mod prior;

#[test]
fn prior_candidate_reproduces_f1() {
    let result = std::panic::catch_unwind(|| prior::bounded_end(usize::MAX - 1, 4, usize::MAX));
    assert!(result.is_err() || result.unwrap() != usize::MAX);
}

#[test]
fn candidate_has_a_distinct_limit_regression() {
    assert_eq!(candidate::bounded_end(2, 1, 2), 3);
}

#[test]
fn corrected_candidate_satisfies_both_boundary_cases() {
    assert_eq!(
        corrected::bounded_end(usize::MAX - 1, 4, usize::MAX),
        usize::MAX
    );
    assert_eq!(corrected::bounded_end(2, 1, 2), 2);
}
