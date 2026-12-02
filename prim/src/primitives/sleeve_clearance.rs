//! The clearance envelope of a sleeve, used as a cutting tool to make the pocket a
//! sleeve turns in. Takes every sleeve parameter, so it stays in step with the sleeve it
//! clears.
//!
//! **Frame:** the sleeve's: the axis along z, the pin segment from z = 0 to `height`;
//! the origin is the centre of its bottom end.
//!
//! **Envelope:** only the sleeve's outside counts: the outer wall and the 45-degree W
//! flanks are each offset by `clearance` along their own normal, and the inside -- bore
//! and pin -- is filled solid to the axis.
//!
//! **Ends:** the flanks meet the offset ends in sharp corners (as the pin's clearance
//! envelope does), so the gap is `clearance` normal to every face. The ends are flat,
//! `clearance` beyond the sleeve's ridge rings; a stack of these overlaps its neighbours
//! there, which is harmless for a pocket cut.

use super::sleeve::Sleeve;
use crate::primitive::{Mate, Page, Primitive, dim, named, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param, pts};

#[derive(Debug)]
pub struct SleeveClearance;

impl Primitive for SleeveClearance {
    fn page(&self) -> Page {
        Page {
            mates: vec![Mate {
                key: "sleeve",
                bind: vec![
                    ("height", "height"),
                    ("diam", "diam"),
                    ("diam_end", "diam_end"),
                    ("angle", "angle"),
                    ("diam_outer", "diam_outer"),
                    ("tolerance", "tolerance"),
                    ("end_gap", "end_gap"),
                ],
                note: "the sleeve this envelope clears",
                details: vec![(0, "bottom ridge ring"), (1, "flank meets the outer wall")],
                inside: true,
            }],
            profile_hidden: true,
            section_cutaway: Some(["0", "0"]),
            review_notes: vec![
                "The 3rd angle drawing (clearance 1) is not to scale: its `clearance` is exaggerated to 1 so the gap shows; at the default 0.2 the sleeve's outline sits on the envelope's.",
            ],
            // At an exaggerated clearance: at the default 0.2 the sleeve sits on the envelope.
            variants: vec![("clearance 1", vec![("clearance", "1")])],
            variant_views: vec![(
                "clearance 1",
                vec![
                    // The sleeve it clears, in phantom lines.
                    dim(
                        "front",
                        "part",
                        ["ridge_r", "0", "bottom"],
                        &[
                            ["ridge_r", "0", "bottom"],
                            ["outer_r", "0", "bottom + rim_h"],
                            ["outer_r", "0", "top - rim_h"],
                            ["ridge_r", "0", "top"],
                            ["-ridge_r", "0", "top"],
                            ["-outer_r", "0", "top - rim_h"],
                            ["-outer_r", "0", "bottom + rim_h"],
                            ["-ridge_r", "0", "bottom"],
                            ["ridge_r", "0", "bottom"],
                        ],
                        0.0,
                        "",
                    ),
                    dim(
                        "front",
                        "v",
                        ["ridge_r", "0", "top"],
                        &[["ridge_r + corner", "0", "top + clearance"]],
                        -1.0,
                        "clearance",
                    ),
                ],
            )],
            ..Page::default()
        }
    }
    fn source(&self) -> &'static str {
        include_str!("sleeve_clearance.rs")
    }
    fn key(&self) -> &'static str {
        "sleeve_clearance"
    }
    fn title(&self) -> &'static str {
        "Sleeve clearance"
    }
    fn params(&self) -> Vec<Param> {
        let mut p = Sleeve.params();
        p.push(param("clearance", "0.2", "gap around the sleeve, normal to every face"));
        p
    }
    fn derived(&self) -> Vec<Named> {
        let mut d = Sleeve.derived();
        d.push(named("corner", "clearance * tan(22.5 deg)", "shift of each 45-degree flank corner"));
        d
    }
    fn checks(&self) -> Vec<Check> {
        Sleeve.checks()
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let x = b.names();
        let (c, k) = (x.n("clearance"), x.n("corner"));
        let (ridge_r, bottom, top, outer_r, rim_h) =
            (x.n("ridge_r"), x.n("bottom"), x.n("top"), x.n("outer_r"), x.n("rim_h"));
        let outer = pts![
            (format!("{ridge_r} + {k}"), format!("{bottom} - {c}")), // bottom end, flank
            (format!("{outer_r} + {c}"), format!("{bottom} + {rim_h} - {k}")), // flank -> wall
            (format!("{outer_r} + {c}"), format!("{top} - {rim_h} + {k}")), // wall -> flank
            (format!("{ridge_r} + {k}"), format!("{top} + {c}")),    // top end, flank
        ];
        Ok(b.revolved(outer, None))
    }
}
