//! **In development: not yet printed or proven.** Its geometry and defaults may change
//! (docs/PLAN.md, 3.3).
//!
//! The male half of a twist lock, built locked in a `twist_socket` with the same
//! parameters at the same origin: a flange `body_d` across and `flange_t` thick on the
//! socket's face (z = 0 to `flange_t`), a shaft `tol` inside the mouth down to `tol`
//! off the floor, and `lugs` lugs, each `lug_angle` of arc from 0 deg anticlockwise
//! (then every 360 / `lugs`), whose upper flank is the socket's flank raised `preload`,
//! rounded `radius` at the root and `radius` - `tol` at the tip. Each lug's leading end
//! (at 0 deg: the plug turns clockwise to lock) is lowered `lead`, running out over
//! `lead_angle` (a smooth loft through a few sections; its angles are fixed when the
//! plug is built). The flange's underside has a dimple over each detent bump, `tol`
//! over.
//!
//! **`mouth_d` is the mouth's sharp diameter (the lip's sharp inner edge, no rounds),
//! not what calipers read, unlike `rail15` and `topeak_rail`, so check a print against
//! it with care.**
//!
//! To fit it, turn the plug `twist` anticlockwise of this, drop it in and turn it
//! clockwise `twist`.

use super::twist_socket::{checks, derived, detent, lug_points, params};
use crate::primitive::{Page, Primitive};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param};

/// Lofted sections over each lug's lead, plus the start.
const LEAD_SECTIONS: usize = 4;

#[derive(Debug)]
pub struct TwistPlug;

impl Primitive for TwistPlug {
    fn source(&self) -> &'static str {
        include_str!("twist_plug.rs")
    }
    fn key(&self) -> &'static str {
        "twist_plug"
    }
    fn title(&self) -> &'static str {
        "Twist plug"
    }
    fn page(&self) -> Page {
        Page { in_development: true, ..Page::default() }
    }
    fn params(&self) -> Vec<Param> {
        params()
    }
    fn derived(&self) -> Vec<Named> {
        derived()
    }
    fn checks(&self) -> Vec<Check> {
        checks()
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let flange = b.cylinder("flange", "z", ("0", "0"), "body_d / 2", ("0", "flange_t"));
        let shaft = b.cylinder("shaft", "z", ("0", "0"), "shaft_r", ("lug_z", "flange_t"));
        let n = LEAD_SECTIONS;
        let sections: Vec<_> = (0..=n)
            .map(|k| (lug_points(&format!("preload - lead * {} / {n}", n - k)), format!("lead_angle * {k} / {n}")))
            .collect();
        let lead = b.loft_about("lead", &sections);
        let rest = b.revolve("lug_rest", &lug_points("preload"), ("lead_angle", "lug_angle"));
        let lug = b.fuse("lug", &[lead, rest]);
        let lugs = b.polar("lugs", lug, "lugs", "360");
        let dimples = detent(b, "dimple", "detent_r + tol", "detent_h - detent_r");
        let body = b.fuse("body", &[flange, shaft, lugs]);
        Ok(b.cut("", body, &[dimples]))
    }
}
