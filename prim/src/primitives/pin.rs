//! A retained pin: a straight shaft capped at each end by a conical flare. A sleeve
//! snapped over the shaft is trapped between the flares.
//!
//! **Frame:** the axis along z, the end faces at z = 0 and `height`; the origin is the
//! centre of the bottom end face.
//!
//! **Flares:** each opens from the shaft (`diam`) out to `diam_end` at its end face, the
//! flank at `angle` to the end face, `cone` high.
//!
//! **Clearance:** `clearance` grows every face along its own outward normal, giving the
//! envelope the pin must clear in a bore. The grown flares keep the flank angle, so the
//! flare diameter grows by 2c / tan(angle / 2), and the envelope stays centred on the
//! nominal pin: it spans z = -c .. height + c.

use crate::primitive::{Page, Primitive, check, dim, iso_dim, named, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param, pts};

#[derive(Debug)]
pub struct Pin;

impl Primitive for Pin {
    fn source(&self) -> &'static str {
        include_str!("pin.rs")
    }
    fn key(&self) -> &'static str {
        "pin"
    }
    fn title(&self) -> &'static str {
        "Retained pin"
    }
    fn params(&self) -> Vec<Param> {
        vec![
            param("height", "10", "overall height, end face to end face"),
            param("diam", "6", "shaft diameter"),
            param("diam_end", "10", "flare diameter at each end face"),
            param("angle", "45 deg", "flare flank angle to the end face"),
            param("clearance", "0", "growth normal to every face"),
        ]
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named("shaft_r", "diam / 2 + clearance", "shaft radius, grown"),
            named("flare_r", "diam_end / 2 + clearance / tan(angle / 2)", "flare radius, grown"),
            named("cone", "(flare_r - shaft_r) * tan(angle)", "flare height"),
            named("bottom", "-clearance", "lowest face"),
            named("top", "height + clearance", "highest face"),
        ]
    }
    fn checks(&self) -> Vec<Check> {
        vec![
            check("diam", "diam must be positive"),
            check("diam_end - diam", "diam_end must exceed diam"),
            check("top - bottom - 2 * cone", "height is too small for the flares"),
        ]
    }
    fn page(&self) -> Page {
        Page {
            // The flares' insides, which the views show only as hidden lines.
            section_cutaway: Some(["0", "0"]),
            profile_hidden: true,
            iso: vec![
                iso_dim(
                    ["-0.7071 * diam_end / 2", "-0.7071 * diam_end / 2", "0"],
                    ["-0.7071 * diam_end / 2", "-0.7071 * diam_end / 2", "height"],
                    "-x-y",
                    1.0,
                    "height",
                ),
                iso_dim(["-diam_end / 2", "0", "height"], ["diam_end / 2", "0", "height"], "+z", 1.0, "diam_end"),
            ],
            views: vec![
                dim(
                    "front",
                    "u",
                    ["-diam_end / 2", "0", "height"],
                    &[["diam_end / 2", "0", "height"]],
                    -1.0,
                    "diam_end",
                ),
                dim("front", "u", ["-diam / 2", "0", "height / 2"], &[["diam / 2", "0", "height / 2"]], 1.0, "diam"),
                dim("front", "v", ["diam_end / 2", "0", "0"], &[["diam_end / 2", "0", "height"]], 1.0, "height"),
                dim(
                    "front",
                    "v",
                    ["diam_end / 2", "0", "height - cone"],
                    &[["diam_end / 2", "0", "height"]],
                    -1.0,
                    "cone",
                ),
                dim(
                    "front",
                    "angle",
                    ["-diam_end / 2", "0", "height"],
                    &[["0", "0", "height"], ["-diam / 2", "0", "height - cone"]],
                    3.0,
                    "angle",
                ),
            ],
            ..Default::default()
        }
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let x = b.names();
        let (flare_r, shaft_r, bottom, top, cone) =
            (x.n("flare_r"), x.n("shaft_r"), x.n("bottom"), x.n("top"), x.n("cone"));
        let outer = pts![
            (flare_r, bottom),                       // bottom flare rim
            (shaft_r, format!("{bottom} + {cone}")), // flank -> shaft
            (shaft_r, format!("{top} - {cone}")),    // shaft -> flank
            (flare_r, top),                          // top flare rim
        ];
        Ok(b.revolved(outer, None))
    }
}
