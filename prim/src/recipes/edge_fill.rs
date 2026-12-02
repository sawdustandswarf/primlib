//! EDGE FILL: a length of box edge filled symmetrically: big pieces, little
//! pieces at the ends, and the odd pieces that take up what's left.
//!
//! `span` is filled along z with box edge pieces and a spacer between
//! neighbours (and at both ends, with `end_spacers`): `bigs` pieces `target`
//! long, `littles` pieces `little_length` long (half at each end), and the
//! odd pieces, which share what's left. An even number of bigs has one odd
//! piece, in the middle; an odd number has two, either side of the middle
//! big, so the row stays symmetric. [`spacing`] is its reference.

use crate::composite::{Composite, Part, Placer, part};
use crate::primitive::{check, named, param, with_groups};
use crate::{Check, Error, Named, Param};

const SECTION: [&str; 5] = ["size", "panel_t", "skin", "panel_gap", "bevel"];

/// The same layout worked out directly (primlib's `spacing.spacing`):
/// (kind, start, length) of each piece, kind "big", "odd" or "little".
pub fn spacing(
    span: f64,
    target: f64,
    spacer: f64,
    bigs: usize,
    littles: usize,
    little_length: f64,
    end_spacers: usize,
) -> Vec<(&'static str, f64, f64)> {
    let odds = if bigs % 2 == 1 { 2 } else { 1 };
    let pieces = bigs + littles + odds;
    let gaps = pieces as f64 - 1.0 + 2.0 * end_spacers as f64;
    let odd = (span - bigs as f64 * target - littles as f64 * little_length - gaps * spacer) / odds as f64;
    let half = vec!["big"; bigs / 2];
    let middle: Vec<&str> = if bigs % 2 == 1 { vec!["odd", "big", "odd"] } else { vec!["odd"] };
    let ends = vec!["little"; littles / 2];
    let kinds = [&ends[..], &half[..], &middle[..], &half[..], &ends[..]].concat();
    let mut at = end_spacers as f64 * spacer;
    kinds
        .into_iter()
        .map(|kind| {
            let length = match kind {
                "big" => target,
                "odd" => odd,
                _ => little_length,
            };
            let piece = (kind, at, length);
            at += length + spacer;
            piece
        })
        .collect()
}

#[derive(Debug)]
pub struct EdgeFill;

impl Composite for EdgeFill {
    fn key(&self) -> &'static str {
        "edge_fill"
    }
    fn title(&self) -> &'static str {
        "Edge fill"
    }
    fn params(&self) -> Vec<Param> {
        with_groups(
            vec![
                param("span", "300", "the length to fill"),
                param("target", "50", "a big piece's length"),
                param("spacer", "10", "between pieces"),
                param("bigs", "4", "how many big pieces: even gives one odd piece, odd two"),
                param("littles", "0", "how many little pieces, half at each end: even"),
                param("little_length", "20", "a little piece's length"),
                param("end_spacers", "1", "1: a spacer at both ends too; 0: none"),
                param("min_part", "20", "the shortest odd piece allowed"),
                param("max_part", "80", "the longest odd piece allowed"),
                param("size", "27", "the edge's section, each way"),
                param("panel_t", "6.5", "the panels' thickness"),
                param("skin", "5", "the wall over the panels"),
                param("panel_gap", "3", "the web's width"),
                param("bevel", "15", "the outside bevel's width"),
            ],
            &[
                (
                    "Layout",
                    &[
                        "span",
                        "target",
                        "spacer",
                        "bigs",
                        "littles",
                        "little_length",
                        "end_spacers",
                        "min_part",
                        "max_part",
                    ],
                ),
                ("Section", &SECTION),
            ],
        )
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named("odds", "mod(bigs; 2) == 1 ? 2 : 1", "odd pieces: set by the bigs"),
            named("pieces", "bigs + littles + odds", "pieces in all"),
            named("spacers", "pieces - 1 + 2 * end_spacers", "spacers in all"),
            named(
                "odd",
                "(span - bigs * target - littles * little_length - spacers * spacer) / odds",
                "each odd piece's length",
            ),
            named(
                "key",
                "repeat(<<L>>; floor(littles / 2)) + repeat(<<B>>; floor(bigs / 2)) + (mod(bigs; 2) == 1 ? <<OBO>> : <<O>>) + repeat(<<B>>; floor(bigs / 2)) + repeat(<<L>>; floor(littles / 2))",
                "the pieces in order: L little, B big, O odd",
            ),
        ]
    }
    fn slots(&self) -> i64 {
        15
    }
    fn checks(&self) -> Vec<Check> {
        vec![
            check("mod(littles; 2) == 0", "littles must be even"),
            check("(bigs >= 0) * (floor(bigs) == bigs)", "bigs must be a whole number, 0 or more"),
            check("(littles >= 0) * (floor(littles) == littles)", "littles must be a whole number, 0 or more"),
            check("pieces <= 15", "too many pieces: 15 at most"),
            check("odd >= min_part", "the odd piece is too short: fewer bigs, littles or spacers"),
            check("odd <= max_part", "the odd piece is too long: more bigs or littles"),
        ]
    }
    fn parts(&self) -> Vec<Part> {
        [
            ("big", "target", [0.93, 0.66, 0.18]),
            ("odd", "odd", [0.80, 0.80, 0.78]),
            ("little", "little_length", [0.10, 0.62, 0.62]),
        ]
        .into_iter()
        .map(|(name, length, colour)| {
            let mut bind = vec![("length", length)];
            bind.extend(SECTION.iter().map(|n| (*n, *n)));
            part(name, "box_edge", &bind).colour(colour)
        })
        .collect()
    }
    fn place(&self, r: &mut Placer) -> Result<usize, Error> {
        let pieces = [("B", "big", "target"), ("O", "odd", "odd"), ("L", "little", "little_length")];
        r.row("edge", "key", &pieces, ("0", "0", "0"), "z", "spacer", "end_spacers * spacer", &[])
    }
}
