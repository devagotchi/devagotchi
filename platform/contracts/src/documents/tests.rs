use super::*;

#[test]
fn the_serde_defaults_are_the_named_defaults() {
    assert_eq!(default_render_deadline_ms(), DEFAULT_RENDER_DEADLINE_MS);
    assert_eq!(default_render_memory_mib(), DEFAULT_RENDER_MEMORY_MIB);
}

#[test]
fn a_document_at_the_size_bound_fits_its_child_several_times_over() {
    let memory = DEFAULT_RENDER_MEMORY_MIB * 1024 * 1024;
    assert!(MAX_DOCUMENT_BYTES * 8 <= memory, "room for the parser");
    // The smallest memory an operator may set still holds the largest document twice.
    assert!(MAX_DOCUMENT_BYTES * 2 <= MIN_RENDER_MEMORY_MIB * 1024 * 1024);
}

#[test]
fn a_held_document_request_never_outlasts_the_longest_deadline() {
    assert_eq!(MAX_RENDER_DEADLINE_MS, 120_000);
    assert!(DEFAULT_RENDER_DEADLINE_MS * 2 <= MAX_RENDER_DEADLINE_MS);
}

#[test]
fn every_shared_refusal_code_is_distinct_snake_case() {
    let codes = [
        REFUSAL_DOCUMENT_TOO_LARGE,
        REFUSAL_DOCUMENT_DAMAGED,
        REFUSAL_DOCUMENT_ENCRYPTED,
        REFUSAL_DOCUMENT_LIMIT,
        REFUSAL_FORMAT_UNSUPPORTED,
        REFUSAL_RENDER_FAILED,
        REFUSAL_RENDER_TIMEOUT,
    ];
    for code in codes {
        assert!(
            code.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
            "{code}"
        );
    }
    let mut unique = codes.to_vec();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), codes.len());
}
