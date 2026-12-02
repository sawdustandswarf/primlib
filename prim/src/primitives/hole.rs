//! These are parts typically used to cut screw holes from CSG objects: a hole
//! `thickness` deep, plain, countersunk or counterbored, as `hole_type` says (0 none, 1
//! plain, 2 countersunk, 3 counterbored). Type 0 is the plain shape.
//!
//! Its axis is z, the screw head at the top. The origin is on the axis where the head
//! seats: at the top face for none, plain and countersunk, where the head sits flush,
//! and on the counterbore's floor for counterbored, where the underside of the head
//! rests. The hole is `thickness` deep, down from the top face. The tool runs `over`
//! past both faces: `over` is a kludge for cleaner cutting in CSG tools, putting its
//! ends past the faces, never on them, so the cut is always valid.
//!
//! Every face stands `tolerance` off the screw's: the shank and counterbore radii are
//! `tolerance` larger, the countersink's flank stands `tolerance` off the head's, and
//! the counterbore floor is `tolerance` deeper than `head_height`.
//!
//! The object it cuts prints with the head side up, so the countersink or counterbore
//! opens upwards, with no overhang.

use crate::primitive::{Page, Primitive, check, dim, iso_dim, named, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param, pts};

#[derive(Debug)]
pub struct Hole;

impl Primitive for Hole {
    fn page(&self) -> Page {
        Page {
            variants: vec![
                ("plain", vec![("hole_type", "1")]),
                ("countersunk", vec![("hole_type", "2")]),
                ("counterbored", vec![("hole_type", "3")]),
            ],
            iso: vec![
                iso_dim(["0", "0", "thickness + over"], ["cs_r", "0", "thickness + over"], "+z", 1.0, "cs_r"),
                iso_dim(["0", "-r_s", "-over"], ["r_s", "-r_s", "-over"], "-y", 1.0, "r_s"),
            ],
            variant_views: vec![
                (
                    "plain",
                    vec![
                        dim("side", "u", ["0", "0", "-over"], &[["0", "r_s", "-over"]], 1.0, "r_s"),
                        dim("side", "v", ["0", "-r_s", "0"], &[["0", "-r_s", "thickness"]], 1.0, "thickness"),
                        dim("side", "v", ["0", "-r_s", "thickness"], &[["0", "-r_s", "thickness + over"]], 1.0, "over"),
                        dim("side", "v", ["0", "-r_s", "-over"], &[["0", "-r_s", "0"]], 1.0, "over"),
                    ],
                ),
                (
                    "countersunk",
                    vec![
                        dim("side", "u", ["0", "0", "-over"], &[["0", "r_s", "-over"]], 1.0, "r_s"),
                        dim(
                            "side",
                            "u",
                            ["0", "0", "thickness + over"],
                            &[["0", "cs_r", "thickness + over"]],
                            -1.0,
                            "cs_r",
                        ),
                        dim("side", "v", ["0", "-r_s", "0"], &[["0", "-cs_r", "thickness"]], 2.0, "thickness"),
                        dim("side", "v", ["0", "-r_s", "z_a"], &[["0", "-cs_r", "thickness"]], 1.0, "cs_depth"),
                        dim(
                            "side",
                            "v",
                            ["0", "-cs_r", "thickness"],
                            &[["0", "-cs_r", "thickness + over"]],
                            1.0,
                            "over",
                        ),
                        dim("side", "v", ["0", "-r_s", "-over"], &[["0", "-r_s", "0"]], 1.0, "over"),
                        dim(
                            "side",
                            "angle",
                            ["0", "0", "thickness - cs_r * tan(alpha)"],
                            &[["0", "-cs_r", "thickness"], ["0", "cs_r", "thickness"]],
                            2.0,
                            "head_angle",
                        ),
                    ],
                ),
                (
                    "counterbored",
                    vec![
                        dim("side", "u", ["0", "0", "-over"], &[["0", "r_s", "-over"]], 1.0, "r_s"),
                        dim(
                            "side",
                            "u",
                            ["0", "0", "thickness + over"],
                            &[["0", "cb_r", "thickness + over"]],
                            -1.0,
                            "cb_r",
                        ),
                        dim("side", "v", ["0", "-r_s", "0"], &[["0", "-cb_r", "thickness"]], 2.0, "thickness"),
                        dim(
                            "side",
                            "v",
                            ["0", "-cb_r", "thickness - cb_depth"],
                            &[["0", "-cb_r", "thickness"]],
                            1.0,
                            "cb_depth",
                        ),
                        dim(
                            "side",
                            "v",
                            ["0", "-cb_r", "thickness"],
                            &[["0", "-cb_r", "thickness + over"]],
                            1.0,
                            "over",
                        ),
                        dim("side", "v", ["0", "-r_s", "-over"], &[["0", "-r_s", "0"]], 1.0, "over"),
                    ],
                ),
            ],
            page_origin: vec![
                (None, ["0", "0", "thickness"]),
                (Some("plain"), ["0", "0", "thickness"]),
                (Some("countersunk"), ["0", "0", "thickness"]),
                (Some("counterbored"), ["0", "0", "thickness - cb_depth"]),
            ],
            page_names: vec![("thickness", "depth")],
            page_notes: vec![
                ("thickness", "how deep the hole goes, through the object it's cut from"),
                (
                    "over",
                    "a kludge for cleaner cutting in CSG tools: the ends reach past both faces, never on them, so the cut is always valid; the extra length cuts nothing",
                ),
            ],
            page_hidden: vec!["r_b", "z_a", "z_b"],
            profile_hidden: true,
            ..Page::default()
        }
    }
    fn source(&self) -> &'static str {
        include_str!("hole.rs")
    }
    fn key(&self) -> &'static str {
        "hole"
    }
    fn title(&self) -> &'static str {
        "Screw hole"
    }
    fn params(&self) -> Vec<Param> {
        vec![
            param("hole_type", "2", "0 none, 1 plain, 2 countersunk, 3 counterbored"),
            param("thickness", "5", "plate thickness"),
            param("screw_diam", "3", "screw shank diameter"),
            param("head_diam", "6", "screw head diameter"),
            param("head_angle", "90 deg", "countersink included angle"),
            param("head_height", "3", "counterbore depth (screw head height)"),
            param("tolerance", "0.1", "clearance, normal to every face"),
        ]
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named("over", "0.5", "overshoot past each plate face"),
            named("r_s", "screw_diam / 2 + tolerance", "shank hole radius"),
            named("alpha", "90 deg - head_angle / 2", "countersink flank to the face"),
            named("cs_r", "head_diam / 2 + tolerance / sin(alpha)", "countersink radius at the top face"),
            named("cs_depth", "(cs_r - r_s) * tan(alpha)", "countersink depth"),
            named("cb_r", "head_diam / 2 + tolerance", "counterbore radius"),
            named("cb_depth", "head_height + tolerance", "counterbore depth"),
            named("r_b", "hole_type == 2 ? cs_r : (hole_type == 3 ? cb_r : r_s)", "radius at the top face"),
            named(
                "z_a",
                "hole_type == 2 ? thickness - cs_depth : (hole_type == 3 ? thickness - cb_depth : thickness / 3)",
                "top of the shank",
            ),
            named(
                "z_b",
                "hole_type == 2 ? thickness : (hole_type == 3 ? thickness - cb_depth : 2 * thickness / 3)",
                "bottom of the full-width part",
            ),
        ]
    }
    fn checks(&self) -> Vec<Check> {
        vec![
            check("hole_type < 0 ? 0 : (hole_type > 3 ? 0 : 1)", "hole_type must be 0, 1, 2 or 3"),
            check("thickness", "thickness must be positive"),
            check("screw_diam", "screw_diam must be positive"),
            check("head_diam - screw_diam", "head_diam must exceed screw_diam"),
            check("hole_type == 2 ? thickness - cs_depth : 1", "the countersink is deeper than the plate"),
            check("hole_type == 3 ? thickness - cb_depth : 1", "the counterbore is deeper than the plate"),
        ]
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let x = b.names();
        let (r_s, r_b, over) = (x.n("r_s"), x.n("r_b"), x.n("over"));
        let outer = pts![
            (r_s, format!("-{over}")),                       // shank, below the plate
            (r_s, x.n("z_a")),                               // top of the shank
            (r_b, x.n("z_b")),                               // head: cone or step
            (r_b, format!("{} + {over}", x.n("thickness"))), // above the plate
        ];
        Ok(b.revolved(outer, None))
    }
}
