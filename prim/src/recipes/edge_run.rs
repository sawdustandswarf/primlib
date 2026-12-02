//! EDGE RUN: a run `run` long between two corners, along z, of box edge
//! pieces filled by `key`.
//!
//! A letter per piece in order: S, M and L the fixed lengths `small`,
//! `medium` and `large`, and F a fit piece; the fit pieces share what's left
//! after the fixed pieces and a `gap` before, between and after them. A key
//! whose fit piece would be under `min_fit` falls back to `fallback`.
//! `lead_gap` and `end_gap` (1 or 0) say whether there is a gap before the
//! first piece and after the last: none where a run ends flush, as the
//! hybrid case's Z edges do at the lid's split.

use super::key_checks;
use crate::composite::{Composite, Part, Placer, part};
use crate::primitive::{named, param, with_groups};
use crate::{Check, Error, Named, Param};

const SECTION: [&str; 8] = ["size", "panel_t", "skin", "panel_gap", "bevel", "chamfer", "glue", "glue_ridge"];
const SCREWS: [&str; 7] = ["drill_inset", "nominal_spacing", "min_spacing", "screw_r", "head_r", "head_h", "screw_len"];
const LETTERS: &str = "SMLF";
const COLOURS: [[f64; 3]; 4] = [[0.10, 0.62, 0.62], [0.93, 0.66, 0.18], [0.78, 0.30, 0.42], [0.80, 0.80, 0.78]];

/// The fit length for `key`: the run less its gaps (between the pieces, and
/// `lead_gap` and `end_gap` at the ends) and fixed pieces, over its F's.
fn fit(key: &str) -> String {
    format!(
        "count({key}; <<F>>) > 0 ? (run - (len({key}) - 1 + lead_gap + end_gap) * gap - count({key}; <<S>>) * small - count({key}; <<M>>) * medium - count({key}; <<L>>) * large) / count({key}; <<F>>) : 0"
    )
}

/// A piece's length by its letter.
fn length(c: char) -> &'static str {
    match c {
        'S' => "small",
        'M' => "medium",
        'L' => "large",
        _ => "fit_length",
    }
}

#[derive(Debug)]
pub struct EdgeRun;

impl Composite for EdgeRun {
    fn key(&self) -> &'static str {
        "edge_run"
    }
    fn title(&self) -> &'static str {
        "Edge run"
    }
    fn params(&self) -> Vec<Param> {
        with_groups(
            vec![
                param("run", "300", "the length between the corners"),
                param("key", "'SFMF", "the pieces in order: S, M, L fixed, F fit"),
                param("fallback", "'F", "the key used when `key`'s fit piece is under min_fit"),
                param("small", "30", "an S piece's length"),
                param("medium", "60", "an M piece's length"),
                param("large", "90", "an L piece's length"),
                param("gap", "0.2", "between pieces, and between a piece and a corner"),
                param("min_fit", "10", "the shortest fit piece"),
                param("lead_gap", "1", "1: a gap before the first piece (at a corner); 0: flush"),
                param("end_gap", "1", "1: a gap after the last piece (at a corner); 0: flush"),
                param("size", "27", "the edge's section, each way"),
                param("panel_t", "6.5", "the panels' thickness"),
                param("skin", "5", "the wall over the panels"),
                param("panel_gap", "3", "the web's width"),
                param("bevel", "15", "the outside bevel's width"),
                param("chamfer", "0.5", "on the outward square edges"),
                param("glue", "0", "the glue line's pockets behind the ridges; 0 for none"),
                param("glue_ridge", "0.6", "the ridges the panels sit on"),
                param("drill_inset", "6", "the screw rows from the inside corner, past the web"),
                param("nominal_spacing", "30", "the longest pitch along a screw row"),
                param("min_spacing", "7", "under this between the end holes, one middle hole"),
                param("screw_r", "1.4", "the screw hole"),
                param("head_r", "2.75", "the countersink at the outside face"),
                param("head_h", "2.7", "the countersink's depth"),
                param("screw_len", "20", "the hole's length from the outside face"),
            ],
            &[
                (
                    "Run",
                    &["run", "key", "fallback", "small", "medium", "large", "gap", "min_fit", "lead_gap", "end_gap"],
                ),
                ("Section", &SECTION),
                ("Screws", &SCREWS),
            ],
        )
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named("raw_fit", &fit("key"), "the fit length with the key as typed"),
            named("use", "raw_fit < min_fit ? fallback : key", "the key in use: as typed, or the fallback"),
            named("fit_length", &fit("use"), "each fit piece's length"),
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
                let mut bind = vec![("length", length(c))];
                bind.extend(SECTION.iter().chain(&SCREWS).map(|n| (*n, *n)));
                part(&c.to_string(), "box_edge", &bind).colour(colour)
            })
            .collect()
    }
    fn place(&self, r: &mut Placer) -> Result<usize, Error> {
        let letters: Vec<String> = LETTERS.chars().map(String::from).collect();
        let pieces: Vec<_> =
            letters.iter().map(|c| (c.as_str(), c.as_str(), length(c.chars().next().unwrap()))).collect();
        r.row("edge", "use", &pieces, ("0", "0", "0"), "z", "gap", "lead_gap * gap", &[])
    }
}
