//! Paths: outlines more than one primitive draws, declared once
//! ([`Path`](crate::primitive::Path)); primlib's `primlib/paths/`.

pub mod dovetail;

use crate::primitive::Path;

/// Every path, by key.
pub fn available() -> Vec<Path> {
    vec![dovetail::path()]
}
