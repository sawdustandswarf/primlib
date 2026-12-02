//! The assemblies (primlib's `primlib/assemblies/`): fixed sets of parts,
//! placed rigidly (docs/PLAN.md, C5), each writing the same `.prim` file as
//! the Python's.

pub mod hinged_lid;
pub mod hybrid_case;
pub mod hybrid_case_top;
pub mod support_pair;

use crate::composite::Composite;

/// Every assembly, by key, sorted.
pub fn available() -> Vec<&'static dyn Composite> {
    let mut all: Vec<&'static dyn Composite> = vec![
        &hinged_lid::HingedLid,
        &hybrid_case::HybridCase,
        &hybrid_case_top::HybridCaseTop,
        &support_pair::SupportPair,
    ];
    all.sort_by_key(|c| c.key());
    all
}

/// The assembly `key`.
pub fn get(key: &str) -> Option<&'static dyn Composite> {
    available().into_iter().find(|c| c.key() == key)
}
