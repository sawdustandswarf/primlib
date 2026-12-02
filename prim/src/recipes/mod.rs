//! The recipes, one per file (primlib's `primlib/recipes/`): each writes the
//! same `.prim` file as the Python's `python3 -m primlib export <key>`.

pub mod edge_fill;
pub mod edge_run;
pub mod hinge_run;
pub mod hybrid_case_bottom;
pub mod rail_run;

use crate::Check;
use crate::composite::Composite;
use crate::primitive::check;

/// Every recipe, by key, sorted.
pub fn available() -> Vec<&'static dyn Composite> {
    let mut all: Vec<&'static dyn Composite> = vec![
        &edge_fill::EdgeFill,
        &edge_run::EdgeRun,
        &hinge_run::HingeRun,
        &hybrid_case_bottom::HybridCaseBottom,
        &rail_run::RailRun,
    ];
    all.sort_by_key(|c| c.key());
    all
}

/// The recipe `key`.
pub fn get(key: &str) -> Option<&'static dyn Composite> {
    available().into_iter().find(|c| c.key() == key)
}

/// A keyed run's checks: `key` and `fallback` each of `letters` only, the
/// fallback with an F, and the fit long enough. How long a key may be is the
/// FreeCAD target's limit (`slots`), checked there, not here (docs/PLAN.md, C3).
pub(crate) fn key_checks(letters: &str) -> Vec<Check> {
    let mut c: Vec<Check> = vec![];
    for k in ["key", "fallback"] {
        let sum = letters.chars().map(|l| format!("count({k}; <<{l}>>)")).collect::<Vec<_>>().join(" + ");
        let spaced = letters.chars().map(String::from).collect::<Vec<_>>().join(" ");
        c.push(check(&format!("{sum} == len({k})"), &format!("{k} has a letter other than {spaced}")));
    }
    c.push(check("count(fallback; <<F>>)", "fallback needs an F"));
    c.push(check("fit_length >= min_fit", "the run is too short, even with the fallback key"));
    c
}
