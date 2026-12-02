//! HYBRID CASE TOP: the hybrid case above its split (`hybrid_case`'s lid),
//! `length` by `width` by `height` inside, z from the split: four corners
//! under the top panel, the top X and Y edges, the Z edges down to the split
//! and the panels. A fixed set of parts: an assembly under docs/PLAN.md's C5
//! rule.

use super::hybrid_case::{AS_IS, FRONT, Facing, PLYWOOD, Placing, SIDE, corner, edge_run, placing};
use crate::composite::{Composite, Kind, Part, Placer, facing, part};
use crate::primitive::{check, named, param, with_first_order, with_groups};
use crate::{Check, Error, Named, Param};

/// The corners: (name, far in x, far in y, turns), under the top panel.
const CORNERS: [(&str, bool, bool, Facing); 4] = [
    ("Corner_Left_Front_Top", false, false, ("-z", "+y")),
    ("Corner_Right_Front_Top", true, false, ("-z", "-x")),
    ("Corner_Left_Rear_Top", false, true, ("-z", "+x")),
    ("Corner_Right_Rear_Top", true, true, ("-z", "-y")),
];

/// The panels, then the edges, as the case's; z from the split.
fn placings() -> Result<Vec<Placing>, Error> {
    let mut out = vec![
        placing("Panel_Top", "panel_floor", ["panel_gap", "panel_gap", "height"], AS_IS)?,
        placing("Panel_Left_Upper", "panel_side", ["0", "panel_gap", "0"], SIDE)?,
        placing("Panel_Right_Upper", "panel_side", ["length + panel_t", "panel_gap", "0"], SIDE)?,
        placing("Panel_Front_Upper", "panel_front", ["panel_gap", "0", "0"], FRONT)?,
        placing("Panel_Rear_Upper", "panel_front", ["panel_gap", "width + panel_t", "0"], FRONT)?,
        placing("Edge_X_Top_Front", "edge_x", ["reach", "0", "height"], ("+x", "-z"))?,
        placing("Edge_X_Top_Rear", "edge_x", ["reach", "width", "height"], ("+x", "-y"))?,
        placing("Edge_Y_Left_Top", "edge_y", ["0", "reach", "height"], ("+y", "+x"))?,
        placing("Edge_Y_Right_Top", "edge_y", ["length", "reach", "height"], ("+y", "-z"))?,
    ];
    let sides: [(&str, &str, &str, Facing); 4] = [
        ("Front_Left", "0", "0", AS_IS),
        ("Rear_Left", "0", "width", ("+z", "-y")),
        ("Front_Right", "length", "0", ("+z", "+y")),
        ("Rear_Right", "length", "width", ("+z", "-x")),
    ];
    for (side, x, y, turns) in sides {
        out.push(placing(&format!("Edge_Z_{side}_Upper"), "edge_z", [x, y, "0"], turns)?);
    }
    Ok(out)
}

const FIRST_ORDER: [&str; 7] = ["length", "width", "height", "panel_t", "key_x", "key_y", "key_z"];

#[derive(Debug)]
pub struct HybridCaseTop;

impl Composite for HybridCaseTop {
    fn key(&self) -> &'static str {
        "hybrid_case_top"
    }
    fn title(&self) -> &'static str {
        "Hybrid case, top"
    }
    fn kind(&self) -> Kind {
        Kind::Assembly
    }
    fn params(&self) -> Vec<Param> {
        let params = with_groups(
            vec![
                param("length", "350", "inside, along x"),
                param("width", "260", "inside, along y"),
                param("height", "70", "inside, from the split to the top"),
                param("panel_t", "6.5", "the plywood's thickness"),
                param("corner_size", "40", "a corner across each wall, from the outside face"),
                param("skin", "5", "the wall over the panels' outsides"),
                param("panel_gap", "3", "how far the panels stop short of the inside corner"),
                param("bevel", "15", "the 45 degree bevel across each outside edge"),
                param("chamfer", "0.5", "on the outward square edges"),
                param("glue", "0", "pockets this deep behind the ridges; 0 for none (plywood)"),
                param("glue_ridge", "0.6", "the ridges the panels sit on"),
                param("drill_rows", "2", "a corner's rows of holes each way, on each face"),
                param("drill_spacing", "12", "between a corner's holes, each way"),
                param("drill_inset", "6", "the first hole from the inside corner, past the panel gap"),
                param("screw_r", "1.4", "the screw hole"),
                param("head_r", "2.75", "the countersink at the outside face"),
                param("head_h", "2.7", "the countersink's depth"),
                param("screw_len", "20", "the hole's length from the outside face"),
                param("edge_size", "27", "an edge across its section, from the outside face"),
                param("gap", "0.2", "between edge pieces, and between a piece and a corner"),
                param("min_fit", "10", "the shortest fit piece"),
                param("nominal_spacing", "30", "the longest screw pitch along an edge"),
                param("min_spacing", "7", "under this between an edge's end holes, one middle hole"),
                param("small", "20", "an S edge piece"),
                param("medium", "35", "an M edge piece"),
                param("large", "50", "an L edge piece"),
                param("key_x", "'F", "the X edges' pieces (along the length), from the left corner"),
                param("key_y", "'F", "the Y edges' pieces (along the width), from the front corner"),
                param("key_z", "'F", "the Z edges' pieces, from the split"),
            ],
            &[
                ("Box", &["length", "width", "height", "panel_t"]),
                ("Corners", &["corner_size", "skin", "panel_gap", "bevel", "chamfer", "glue", "glue_ridge"]),
                ("Screws", &["drill_rows", "drill_spacing", "drill_inset", "screw_r", "head_r", "head_h", "screw_len"]),
                (
                    "Edges",
                    &[
                        "edge_size",
                        "gap",
                        "min_fit",
                        "nominal_spacing",
                        "min_spacing",
                        "small",
                        "medium",
                        "large",
                        "key_x",
                        "key_y",
                        "key_z",
                    ],
                ),
            ],
        );
        with_first_order(params, &FIRST_ORDER)
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named(
                "reach",
                "corner_size - (panel_t + skin)",
                "how far a corner reaches along an edge from the inside face",
            ),
            named("panel_l", "length - 2 * panel_gap", "the top, front and rear panels' length"),
            named("panel_w", "width - 2 * panel_gap", "the top, left and right panels' width"),
            named("side_h", "height - panel_gap", "the side panels' height"),
        ]
    }
    fn checks(&self) -> Vec<Check> {
        vec![check("height - reach", "the top is lower than its corners: raise height")]
    }
    fn parts(&self) -> Vec<Part> {
        let panel = |name: &str, length: &str, width: &str| {
            part(name, "panel", &[("length", length), ("width", width), ("thickness", "panel_t")]).colour(PLYWOOD)
        };
        vec![
            corner(),
            part("edge_x", "edge_run", &edge_run("length - 2 * reach", "key_x", "1", "1")).print(),
            part("edge_y", "edge_run", &edge_run("width - 2 * reach", "key_y", "1", "1")).print(),
            part("edge_z", "edge_run", &edge_run("height - reach", "key_z", "0", "1")).print(),
            panel("panel_floor", "panel_l", "panel_w"),
            panel("panel_side", "side_h", "panel_w"),
            panel("panel_front", "panel_l", "side_h"),
        ]
    }
    fn place(&self, r: &mut Placer) -> Result<usize, Error> {
        let mut out = vec![];
        for (name, fx, fy, turns) in CORNERS {
            let at = (if fx { "length" } else { "0" }, if fy { "width" } else { "0" }, "height");
            out.push(r.instance(name, "corner", at, &facing(turns.0, turns.1)?)?);
        }
        for (name, part, [x, y, z], turns) in placings()? {
            out.push(r.instance(&name, part, (x, y, z), &turns)?);
        }
        Ok(r.group("top", &out))
    }
}
