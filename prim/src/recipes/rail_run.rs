//! RAIL RUN: a run `run` long of `topeak_rail` sections along x, filled by
//! `key`.
//!
//! A letter per section in order: S, M and L the fixed lengths `small`,
//! `medium` and `large`, and F a fit section; the fit sections share what's
//! left after the fixed ones and a `gap` before, between and after them. A
//! key whose fit section would be under `min_fit` falls back to `fallback`.
//! The sections are topeak_rail's at `base_depth`, its support as wide as
//! the root, no lead-ins, with their screw rows.

use super::key_checks;
use crate::composite::{Composite, Part, Placer, part};
use crate::primitive::{named, param, with_groups};
use crate::{Check, Error, Named, Param};

const RAIL: [&str; 2] = ["base_depth", "printer_width_offset"];
const SCREWS: [&str; 8] =
    ["screws", "screw_y", "drill_inset", "nominal_spacing", "min_spacing", "screw_r", "head_r", "head_h"];
const LETTERS: &str = "SMLF";
const COLOURS: [[f64; 3]; 4] = [[0.10, 0.62, 0.62], [0.93, 0.66, 0.18], [0.78, 0.30, 0.42], [0.80, 0.80, 0.78]];

/// The fit length for `key`: the run less its gaps (one more than the
/// pieces) and fixed pieces, over its F's.
fn fit(key: &str) -> String {
    format!(
        "count({key}; <<F>>) > 0 ? (run - (len({key}) + 1) * gap - count({key}; <<S>>) * small - count({key}; <<M>>) * medium - count({key}; <<L>>) * large) / count({key}; <<F>>) : 0"
    )
}

fn length(c: char) -> &'static str {
    match c {
        'S' => "small",
        'M' => "medium",
        'L' => "large",
        _ => "fit_length",
    }
}

#[derive(Debug)]
pub struct RailRun;

impl Composite for RailRun {
    fn key(&self) -> &'static str {
        "rail_run"
    }
    fn title(&self) -> &'static str {
        "Rail run"
    }
    fn params(&self) -> Vec<Param> {
        with_groups(
            vec![
                param("run", "300", "the length between the end pieces"),
                param("key", "'F", "the sections in order: S, M, L fixed, F fit"),
                param("fallback", "'F", "the key used when `key`'s fit section is under min_fit"),
                param("small", "20", "an S section's length"),
                param("medium", "35", "an M section's length"),
                param("large", "50", "an L section's length"),
                param("gap", "0.2", "between sections, and at each end"),
                param("min_fit", "10", "the shortest fit section"),
                param("base_depth", "2", "the support on the root, up from it"),
                param("printer_width_offset", "0.2", "topeak_rail's: added to its width in the model"),
                param("screws", "1", "1 for two rows of screws up through each section; 0 none"),
                param("screw_y", "18.4", "each row's line off the centre line"),
                param("drill_inset", "6", "the rows' first and last holes from the ends"),
                param("nominal_spacing", "30", "the longest pitch along a row"),
                param("min_spacing", "7", "under this between the end holes, a single middle hole"),
                param("screw_r", "1.4", "the screw hole"),
                param("head_r", "2.75", "the countersink at the tip face"),
                param("head_h", "2.7", "the countersink's depth"),
            ],
            &[
                ("Run", &["run", "key", "fallback", "small", "medium", "large", "gap", "min_fit"]),
                ("Rail", &RAIL),
                ("Screws", &SCREWS),
            ],
        )
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named("raw_fit", &fit("key"), "the fit length with the key as typed"),
            named("use", "raw_fit < min_fit ? fallback : key", "the key in use: as typed, or the fallback"),
            named("fit_length", &fit("use"), "each fit section's length"),
        ]
    }
    fn slots(&self) -> i64 {
        7
    }
    fn checks(&self) -> Vec<Check> {
        key_checks(LETTERS)
    }
    fn parts(&self) -> Vec<Part> {
        LETTERS
            .chars()
            .zip(COLOURS)
            .map(|(c, colour)| {
                let mut bind = vec![("length", length(c)), ("base_width", "-1"), ("end_taper", "0")];
                bind.extend(RAIL.iter().chain(&SCREWS).map(|n| (*n, *n)));
                part(&c.to_string(), "topeak_rail", &bind).colour(colour)
            })
            .collect()
    }
    fn place(&self, r: &mut Placer) -> Result<usize, Error> {
        let letters: Vec<String> = LETTERS.chars().map(String::from).collect();
        let pieces: Vec<_> =
            letters.iter().map(|c| (c.as_str(), c.as_str(), length(c.chars().next().unwrap()))).collect();
        r.row("rail", "use", &pieces, ("0", "0", "0"), "x", "gap", "gap", &[])
    }
}
