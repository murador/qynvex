use qynvex::QynvexError;
use std::error::Error;

#[test]
fn errors_are_public_distinguishable_and_displayable() {
    let errors = [
        (QynvexError::DuplicateKey, "key already exists"),
        (QynvexError::KeyNotFound, "key not found"),
    ];

    for (error, message) in errors {
        let standard_error: &dyn Error = &error;
        assert_eq!(standard_error.to_string(), message);
    }

    assert_ne!(QynvexError::DuplicateKey, QynvexError::KeyNotFound);
}
