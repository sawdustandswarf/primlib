//! A hollow barrel that rides a retained pin with a uniform running clearance: the bore
//! is the pin's clearance envelope, every pin face offset by `tolerance` along its own
//! normal, so the gap measured normal to the faces is `tolerance` everywhere -- flanks
//! and shaft alike.
//!
//! **Frame:** the axis along z, the pin segment it rides from z = 0 to `height`; the
//! origin is the centre of its bottom end.
//!
//! **Bore:** the envelope's flank cones, at the pin's flank `angle`, open from the ridge
//! ring down into the throat (diam / 2 + tolerance). A pin flare cannot pass the
//! throat, which is what retains the sleeve on the pin.
//!
//! **Outside:** a cylinder `diam_outer` whose ends are 45-degree W flanks, `rim_h` high,
//! rising from the ridge ring, where the bore flank meets the end face. Two stacked
//! sleeves meet only along that ring.
//!
//! **End gap:** `end_gap` shortens the sleeve by end_gap / 2 at each end, so sleeves
//! stacked on pin segments of the same `height` stand `end_gap` apart at their ridge
//! rings (needed for print-in-place). The bore is still the pin's envelope, so the
//! ridge ring moves in to where that envelope crosses the shortened end face.

use crate::primitive::{Mate, Page, Primitive, check, dim, iso_dim, named, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param, pts};

#[derive(Debug)]
pub struct Sleeve;

impl Primitive for Sleeve {
    fn page(&self) -> Page {
        Page {
            mates: vec![Mate {
                key: "pin",
                bind: vec![("height", "height"), ("diam", "diam"), ("diam_end", "diam_end"), ("angle", "angle")],
                note: "the retained pin the sleeve rides, one segment long",
                details: vec![(2, "flare cone meets the shaft")],
                inside: false,
            }],
            profile_hidden: true,
            // The bore, which the views show only as hidden lines.
            section_cutaway: Some(["0", "0"]),
            iso: vec![
                iso_dim(
                    ["-0.7071 * ridge_r", "-0.7071 * ridge_r", "bottom"],
                    ["-0.7071 * ridge_r", "-0.7071 * ridge_r", "top"],
                    "-x-y",
                    2.0,
                    "height",
                ),
                iso_dim(["-outer_r", "0", "top - rim_h"], ["outer_r", "0", "top - rim_h"], "+z", 2.0, "diam_outer"),
            ],
            views: vec![
                dim(
                    "front",
                    "u",
                    ["-outer_r", "0", "top - rim_h"],
                    &[["outer_r", "0", "top - rim_h"]],
                    -1.0,
                    "diam_outer",
                ),
                dim("front", "v", ["ridge_r", "0", "bottom"], &[["ridge_r", "0", "top"]], 2.0, "height"),
                dim("front", "v", ["outer_r", "0", "top - rim_h"], &[["outer_r", "0", "top"]], 1.0, "rim_h"),
            ],
            ..Page::default()
        }
    }
    fn source(&self) -> &'static str {
        include_str!("sleeve.rs")
    }
    fn key(&self) -> &'static str {
        "sleeve"
    }
    fn title(&self) -> &'static str {
        "Sleeve"
    }
    fn params(&self) -> Vec<Param> {
        vec![
            param("height", "10", "sleeve height, one pin segment"),
            param("diam", "6", "pin shaft diameter"),
            param("diam_end", "10", "pin flare diameter"),
            param("angle", "45 deg", "pin flare flank angle to the end face"),
            param("diam_outer", "13", "sleeve outside diameter"),
            param("tolerance", "0.1", "running clearance, normal to every pin face"),
            param("end_gap", "0", "gap to the next stacked sleeve (half at each end)"),
        ]
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named("outer_r", "diam_outer / 2", "outside radius"),
            named("throat_r", "diam / 2 + tolerance", "bore radius at the waist"),
            named("flare_r", "diam_end / 2 + tolerance / tan(angle / 2)", "envelope flare radius (at z = -tolerance)"),
            named("bottom", "end_gap / 2", "lowest point (bottom ridge ring)"),
            named("top", "height - end_gap / 2", "highest point (top ridge ring)"),
            named(
                "ridge_r",
                "flare_r - (tolerance + bottom) / tan(angle)",
                "ridge ring: envelope flank at the end face",
            ),
            named("valley_z", "(ridge_r - throat_r) * tan(angle)", "height of each bore flank cone"),
            named("rim_h", "outer_r - ridge_r", "height of each outer flank"),
        ]
    }
    fn checks(&self) -> Vec<Check> {
        vec![
            check("diam_end - diam", "diam_end must exceed diam"),
            check("outer_r - ridge_r", "diam_outer leaves no wall around the pin flare"),
            check("end_gap < 0 ? 0 : 1", "end_gap must not be negative"),
            check("valley_z", "end_gap is too large: the end face misses the bore flank"),
            check("top - bottom - 2 * rim_h", "height is too small for the outer flanks"),
            check("top - bottom - 2 * valley_z", "height is too small for the bore flanks"),
        ]
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let x = b.names();
        let (ridge_r, bottom, top, outer_r, rim_h) =
            (x.n("ridge_r"), x.n("bottom"), x.n("top"), x.n("outer_r"), x.n("rim_h"));
        let (throat_r, valley_z) = (x.n("throat_r"), x.n("valley_z"));
        let outer = pts![
            (ridge_r, bottom),                        // bottom ridge
            (outer_r, format!("{bottom} + {rim_h}")), // flank -> outer wall
            (outer_r, format!("{top} - {rim_h}")),    // outer wall -> flank
            (ridge_r, top),                           // top ridge
        ];
        let inner = pts![
            (ridge_r, bottom),                            // bottom ridge
            (throat_r, format!("{bottom} + {valley_z}")), // bore flank -> throat
            (throat_r, format!("{top} - {valley_z}")),    // throat -> bore flank
            (ridge_r, top),                               // top ridge
        ];
        Ok(b.revolved(outer, Some(inner)))
    }
}
