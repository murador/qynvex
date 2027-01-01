// Tracciabilità test errori:
// - docs/adr/015-errori.md: errori pubblici distinguibili e messaggi stabili lato chiamante.
use qynvex::QynvexError;
use std::error::Error;

#[test]
fn errors_are_public_distinguishable_and_displayable() {
    let duplicate = QynvexError::DuplicateKey;
    let not_found = QynvexError::KeyNotFound;

    let duplicate_error: &dyn Error = &duplicate;
    let not_found_error: &dyn Error = &not_found;

    assert_eq!(duplicate_error.to_string(), "key already exists");
    assert_eq!(not_found_error.to_string(), "key not found");
    assert!(matches!(duplicate, QynvexError::DuplicateKey));
    assert!(matches!(not_found, QynvexError::KeyNotFound));
}
