//! A sliding dovetail rail: the `rail15` profile with its `width` free, `length` long
//! and `depth` deep (15 by 20 by 4 at the defaults). Use `rail15` where the 15.00 rail
//! is meant, and this one where a design needs another width, such as `rail_catch`'s
//! narrower rails side by side. At `width` 15 it is `rail15`, solid for solid. Not yet
//! printed on its own.
//!
//! **Frame:** the rail runs along x from 0 to `length`, centred on y = 0, its root at z
//! = 0, its tip face at z = -`depth`, and its support above the root, up to z =
//! `base_depth`. A `rail_dovetail_housing` of the same width, built at the same origin,
//! sits around it, mated.
//!
//! **Profile:** `rail15`'s, fixed: the flanks at `angle` 60 to the tip face, the tip
//! corners rounded `tip_radius` 1 and the root corners `root_radius` 0.2. The `width`
//! is measured as `rail15`'s is, between vertical tangents to the tip radii, what
//! calipers read. The flanks' slope and the corners don't change with it, so each
//! side's overhang is `depth` / tan(`angle`) whatever the width, the tip face's flat is
//! `width` - 2 x `tip_radius`, and the root narrows as the width does: `depth` must
//! leave a root (the checks say so).
//!
//! **Support:** `base_depth` above the root. The root radius runs its full turn into
//! the support's underside, so `base_depth` must be more than 0. With `base_width` -1
//! the support is as wide as the root and its radius; otherwise `base_width` must be
//! wider than that (rebuild after changing its sign).
//!
//! **Lead-ins:** `end_taper`, 0 (off) by default: over the last `end_taper` of each end
//! the profile shrinks by `end_taper`, normal to its faces, so at 45 deg along x; the
//! support doesn't change (rebuild after turning it on or off). `printer_width_offset`
//! is added to the width in the model, half to each side, across y only; it isn't part
//! of the fit.
//!
//! **Print:** on its support, the tip face up: the flanks lean out 30 deg from the
//! vertical, so it needs no supports.

use super::rail15::{Rail15, fixed, rail};
use crate::primitive::{Page, Primitive, grouped, iso_dim, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param};

/// The width, a variable here.
pub fn width() -> Param {
    param("width", "15", "the outside width, between vertical tangents to the tip radii, what calipers read")
}

/// rail15's fixed parameters less the width.
pub fn fixed_less_width() -> Vec<Named> {
    fixed().into_iter().filter(|f| f.name != "width").collect()
}

#[derive(Debug)]
pub struct RailDovetail;

impl Primitive for RailDovetail {
    fn page(&self) -> Page {
        Page {
            fits: vec![(
                "rail_dovetail_housing",
                "the rail slid into a housing of the same width, built at the same origin",
            )],
            iso: vec![
                iso_dim(
                    ["0", "-width / 2", "tip_radius - depth"],
                    ["length", "-width / 2", "tip_radius - depth"],
                    "-y",
                    2.0,
                    "length",
                ),
                iso_dim(
                    ["length", "-width / 2", "tip_radius - depth"],
                    ["length", "width / 2", "tip_radius - depth"],
                    "-z",
                    2.0,
                    "width",
                ),
                iso_dim(["length", "tip_hw", "-depth"], ["length", "tip_hw", "0"], "+y", 1.0, "depth"),
            ],
            ..Rail15.page()
        }
    }
    fn shape_on_page(&self) -> bool {
        false
    }
    fn source(&self) -> &'static str {
        include_str!("rail_dovetail.rs")
    }
    fn derived_on_page(&self) -> bool {
        true
    }
    fn key(&self) -> &'static str {
        "rail_dovetail"
    }
    fn title(&self) -> &'static str {
        "Dovetail rail"
    }
    fn params(&self) -> Vec<Param> {
        let mut p = vec![width()];
        p.extend(rail());
        grouped(&[("Variable", &p)])
    }
    fn fixed(&self) -> Vec<Named> {
        fixed_less_width()
    }
    fn derived(&self) -> Vec<Named> {
        Rail15.derived()
    }
    fn checks(&self) -> Vec<Check> {
        Rail15.checks()
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        Rail15.build(b)
    }
}
