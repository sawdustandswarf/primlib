//! The hex drive ends of 1/4 inch bits (ISO 1173 size 6.3): `hex_shank_c`, an insert
//! bit's (form C6.3), and `hex_shank_e`, a power bit's (form E6.3). Both are one hex
//! with a groove; only their defaults differ, so they share this file (the Python's
//! shared declarations and shape are in `primlib/shank.py`).
//!
//! **Frame:** the hex's axis along z, its back end on z = 0 and its flats facing y.
//! It runs from z = 0 to `length`.
//!
//! **Back end:** chamfered 45 degrees by `chamfer` at the corners.
//!
//! **Groove:** centred `groove_at` from the back end, `groove_d` across at its
//! bottom: a flat `groove_flat` long between two rounds of `groove_r`.

use crate::primitive::{Page, Primitive, check, named, param, with_first_order};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param, pts};

/// The hex's size, which `hex_socket` shares.
pub fn hex_params() -> Vec<Param> {
    vec![
        param("across_flats", "6.35", "the hex across its flats; ISO 1173 gives 6.292 to 6.350 (1/4 inch)"),
        param(
            "corner_d",
            "7.15",
            "across the corners, which are rounded; ISO 1173 gives 7.11 to 7.18 (a sharp hexagon is across_flats / cos 30, 7.33)",
        ),
    ]
}

pub fn hex_derived() -> Vec<Named> {
    vec![
        named("hex_r", "across_flats / sqrt(3)", "the sharp hexagon's corner radius"),
        named("corner_r", "corner_d / 2", "the rounded corners' radius"),
    ]
}

pub fn hex_checks() -> Vec<Check> {
    vec![
        check("across_flats", "across_flats must be positive"),
        check("corner_d - across_flats", "corner_d must be more than across_flats"),
        check(
            "across_flats / cos(30) - corner_d + 0.000001",
            "corner_d is more than a sharp hexagon's corners (across_flats / cos 30)",
        ),
    ]
}

/// A shank's parameters, at its own defaults.
fn shank_params(length: &str, at: &str, d: &str, r: &str, flat: &str, note: &str) -> Vec<Param> {
    let mut p = vec![param("length", length, "the hex's length along z, from its back end")];
    p.extend(hex_params());
    p.extend([
        param("chamfer", "0.5", "the back end's 45 degree chamfer, at the corners"),
        param("groove_at", at, &format!("the groove's centre, from the back end; {note}")),
        param("groove_d", d, "the groove's diameter at its bottom"),
        param("groove_r", r, "the radius of the groove's sides"),
        param("groove_flat", flat, "the flat at the groove's bottom, between its rounded sides"),
    ]);
    with_first_order(p, &["length"])
}

fn shank_derived() -> Vec<Named> {
    let mut d = hex_derived();
    d.extend([
        named("groove_lo", "groove_at - groove_flat / 2 - groove_r", "where the groove starts, from the back end"),
        named("groove_hi", "groove_at + groove_flat / 2 + groove_r", "where the groove ends"),
        named("cut_r", "corner_r + groove_r + 1", "the groove tool's outside radius, past the corners"),
    ]);
    d
}

fn shank_checks() -> Vec<Check> {
    let mut c = hex_checks();
    c.extend([
        check("length", "length must be positive"),
        check("chamfer + 0.000001", "chamfer must not be negative"),
        check("corner_r - chamfer", "chamfer is as wide as the shank"),
        check("groove_d", "groove_d must be positive"),
        check("corner_d - groove_d", "groove_d must be under corner_d, or the groove cuts nothing"),
        check("groove_r", "groove_r must be positive"),
        check("groove_flat", "groove_flat must be positive: the groove's two rounds can't meet in a point"),
        check("groove_lo - chamfer", "the groove runs into the back chamfer: larger groove_at"),
        check("length - groove_hi", "the groove runs past the top: longer length or smaller groove_at"),
    ]);
    c
}

fn shank(b: &mut Builder) -> Node {
    let hx = b.polygon("hex", 6, "hex_r", ("0", "length"));
    // Rounds the corners to corner_d and chamfers the back end at 45 degrees.
    let rnd = b.revolve(
        "round",
        &pts![
            ("0", "-1"),
            ("corner_r - chamfer - 1", "-1"),
            ("corner_r", "chamfer"),
            ("corner_r", "length + 1"),
            ("0", "length + 1")
        ],
        ("0", "360"),
    );
    let body = b.common("body", &[hx, rnd]);
    // The groove: its bottom a flat of groove_flat, its sides rounds of groove_r.
    let groove = b.revolve(
        "groove",
        &pts![
            ("groove_d / 2", "groove_lo", "groove_r"),
            ("groove_d / 2", "groove_hi", "groove_r"),
            ("cut_r", "groove_hi"),
            ("cut_r", "groove_lo")
        ],
        ("0", "360"),
    );
    b.cut("", body, &[groove])
}

#[derive(Debug)]
pub struct HexShankC;

impl Primitive for HexShankC {
    fn source(&self) -> &'static str {
        include_str!("hex_shank.rs")
    }
    fn key(&self) -> &'static str {
        "hex_shank_c"
    }
    fn title(&self) -> &'static str {
        "Hex shank C6.3"
    }
    fn page(&self) -> Page {
        Page { in_development: true, ..Page::default() }
    }
    fn params(&self) -> Vec<Param> {
        shank_params("25", "8.2", "6.7", "0.3", "0.1", "ISO 1173 C6.3 gives 8.2 ±0.09")
    }
    fn derived(&self) -> Vec<Named> {
        shank_derived()
    }
    fn checks(&self) -> Vec<Check> {
        shank_checks()
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        Ok(shank(b))
    }
}

#[derive(Debug)]
pub struct HexShankE;

impl Primitive for HexShankE {
    fn source(&self) -> &'static str {
        include_str!("hex_shank.rs")
    }
    fn key(&self) -> &'static str {
        "hex_shank_e"
    }
    fn title(&self) -> &'static str {
        "Hex shank E6.3"
    }
    fn page(&self) -> Page {
        Page { in_development: true, ..Page::default() }
    }
    fn params(&self) -> Vec<Param> {
        shank_params("50", "9.5", "4.7", "2.4", "1", "ISO 1173 E6.3 gives 9.5 ±0.09 (3/8 inch)")
    }
    fn derived(&self) -> Vec<Named> {
        shank_derived()
    }
    fn checks(&self) -> Vec<Check> {
        shank_checks()
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        Ok(shank(b))
    }
}
