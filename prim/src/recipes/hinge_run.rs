//! HINGE RUN: a row `run` long of hinges along x, their axis the x axis,
//! filled by `key`.
//!
//! A letter per hinge in order: S, M and L the fixed lengths `small`,
//! `medium` and `large`, T the little corner hinge (`little` long, its own
//! ring pitch and side plates), and F a fit hinge; the fit hinges share
//! what's left after the others and a `gap` before, between and after them.
//! Each hinge is placed in two halves: side B's leaf and the pins, and side
//! A's leaf, which turns by `open_angle` about the axis (a joint). Side A's
//! leaf stands up (+z), side B's hangs down; the mounting faces are towards
//! -y. The rings are the length over the pitch, at least 2.

use super::key_checks;
use crate::composite::{Composite, Part, Placer, part};
use crate::primitive::{named, param, with_groups};
use crate::{Check, Error, Named, Param};

const LETTERS: &str = "SMLFT";
/// The hinge's frame (axis along z, side A's leaf +x, mounting faces +y) to
/// the row's: the axis along +x, side A up, the mounting faces towards -y.
const TURN: [(&str, &str); 2] = [("x", "180"), ("y", "-90")];

/// The fixed hinges' lengths.
fn sized(c: char) -> &'static str {
    match c {
        'S' => "small",
        'M' => "medium",
        'L' => "large",
        _ => "little",
    }
}

/// The fit length for `key`: the run less its gaps (one more than the
/// hinges) and fixed hinges, over its F's.
fn fit(key: &str) -> String {
    let fixed: String = "SMLT".chars().map(|c| format!(" - count({key}; <<{c}>>) * {}", sized(c))).collect();
    format!("count({key}; <<F>>) > 0 ? (run - (len({key}) + 1) * gap{fixed}) / count({key}; <<F>>) : 0")
}

/// A hinge's values: its rings at the pitch, at least 2; the T hinge's pitch
/// and side plates its own.
fn hinge(length: &str, little: bool) -> Vec<(String, String)> {
    let (pitch, a, b) =
        if little { ("pitch_little", "side_a_little", "side_b_little") } else { ("pitch", "side", "side") };
    vec![
        ("length".into(), length.into()),
        ("rings".into(), format!("max(2; floor({length} / {pitch} + 0.5))")),
        ("side_a".into(), a.into()),
        ("side_b".into(), b.into()),
    ]
}

#[derive(Debug)]
pub struct HingeRun;

impl Composite for HingeRun {
    fn key(&self) -> &'static str {
        "hinge_run"
    }
    fn title(&self) -> &'static str {
        "Hinge run"
    }
    fn params(&self) -> Vec<Param> {
        with_groups(
            vec![
                param("run", "300", "the length of the row"),
                param("key", "'TFT", "the hinges in order: S, M, L fixed, T the little one, F fit"),
                param("fallback", "'TFT", "the key used when `key`'s fit hinge is under min_fit"),
                param("small", "20", "an S hinge's length"),
                param("medium", "35", "an M hinge's length"),
                param("large", "50", "an L hinge's length"),
                param("little", "13", "the T hinge's length"),
                param("gap", "0.2", "between hinges, and at each end"),
                param("min_fit", "10", "the shortest fit hinge"),
                param("pitch", "10", "the ring pitch"),
                param("pitch_little", "6.5", "the T hinge's ring pitch"),
                param("side", "18", "each leaf beyond its tab"),
                param("side_a_little", "18", "the T hinge's side A leaf beyond its tab"),
                param("side_b_little", "18", "the T hinge's side B leaf beyond its tab"),
                param("open_angle", "0", "side A's leaves turned about the axis, degrees: up is +"),
            ],
            &[
                ("Run", &["run", "key", "fallback", "small", "medium", "large", "little", "gap", "min_fit"]),
                ("Hinges", &["pitch", "pitch_little", "side", "side_a_little", "side_b_little", "open_angle"]),
            ],
        )
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named("raw_fit", &fit("key"), "the fit length with the key as typed"),
            named("use", "raw_fit < min_fit ? fallback : key", "the key in use: as typed, or the fallback"),
            named("fit_length", &fit("use"), "each fit hinge's length"),
            named("fit_hinge", "max(fit_length; 7)", "the fit hinge built: at least 7"),
        ]
    }
    /// Two more than an edge run's: the case's hinge row, `'TSMSFSMST`.
    fn slots(&self) -> i64 {
        9
    }
    fn checks(&self) -> Vec<Check> {
        key_checks(LETTERS)
    }
    fn parts(&self) -> Vec<Part> {
        let mut out = vec![];
        for c in LETTERS.chars() {
            let values = hinge(if c == 'F' { "fit_hinge" } else { sized(c) }, c == 'T');
            let bind: Vec<(&str, &str)> = values.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
            // Each hinge prints whole, in place: its base half is on the print list as the whole hinge.
            out.push(
                part(&c.to_string(), "hinge", &bind).pieces(&["side_b", "pins"]).prints(&["side_a", "side_b", "pins"]),
            );
            out.push(part(&format!("{c}_lid"), "hinge", &bind).pieces(&["side_a"]));
        }
        out
    }
    fn place(&self, r: &mut Placer) -> Result<usize, Error> {
        let length = |c: char| if c == 'F' { "fit_length" } else { sized(c) };
        let names: Vec<(String, String)> = LETTERS.chars().map(|c| (c.to_string(), format!("{c}_lid"))).collect();
        let base: Vec<_> =
            names.iter().map(|(c, _)| (c.as_str(), c.as_str(), length(c.chars().next().unwrap()))).collect();
        let lid: Vec<_> =
            names.iter().map(|(c, l)| (c.as_str(), l.as_str(), length(c.chars().next().unwrap()))).collect();
        let base = r.row("hinge", "use", &base, ("0", "0", "0"), "x", "gap", "gap", &TURN)?;
        let lid = r.row("lidhinge", "use", &lid, ("0", "0", "0"), "x", "gap", "gap", &TURN)?;
        let open = r.joint("open", lid, ("0", "0", "0"), "x", "open_angle")?;
        Ok(r.group("row", &[base, open]))
    }
}
