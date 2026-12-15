//! HYBRID CASE BOTTOM: the hybrid case below its split (`hybrid_case`'s
//! base), `length` by `width` by `height` inside: four corners on the floor,
//! the bottom X edges, the Z edges up to the split and the panels.
//!
//! **The rail** (`rail_on`): a Topeak rail under the bottom panel, its middle
//! sections keyed (`key_rail`, `rail_run`) between two end pieces
//! (`rail_end`) that are one with the bottom Y edges above them; each bottom
//! Y edge is then a plain piece, a piece notched `notch_width` wide to clear
//! the rack, the end piece, and the same again. A box too narrow for the
//! notch drops the rail; too narrow even for that, or with the rail off, the
//! bottom Y edges are plain edge runs. These choices make what is placed
//! depend on the values: a recipe under docs/PLAN.md's C5 rule. The mounting
//! plate (`mount_on`, `rail_mount_plate`) sits on the rail, centred. The
//! strap's catches (`strap_on`, `strap_anchor`) sit on the end panels,
//! `strap_gap` under the top.

use crate::assemblies::hybrid_case::{
    ALONG_Y, AS_IS, FRONT, Facing, PLYWOOD, Placing, RAIL_ROW, SIDE, corner, edge_run, placing, with_section,
};
use crate::composite::{Composite, Part, Placer, facing, part};
use crate::primitive::{check, named, param, with_first_order, with_groups};
use crate::{Check, Error, Named, Param};

/// The corners: (name, far in x, far in y, turns), on the floor.
const CORNERS: [(&str, bool, bool, Facing); 4] = [
    ("Corner_Left_Front_Bottom", false, false, AS_IS),
    ("Corner_Right_Front_Bottom", true, false, ("+z", "+y")),
    ("Corner_Left_Rear_Bottom", false, true, ("+z", "-y")),
    ("Corner_Right_Rear_Bottom", true, true, ("+z", "-x")),
];

/// The panels, then the X and Z edges, as the case's.
fn placings() -> Result<Vec<Placing>, Error> {
    let mut out = vec![
        placing("Panel_Bottom", "panel_floor", ["panel_gap", "panel_gap", "-panel_t"], AS_IS)?,
        placing("Panel_Left_Lower", "panel_side", ["0", "panel_gap", "panel_gap"], SIDE)?,
        placing("Panel_Right_Lower", "panel_side", ["length + panel_t", "panel_gap", "panel_gap"], SIDE)?,
        placing("Panel_Front_Lower", "panel_front", ["panel_gap", "0", "panel_gap"], FRONT)?,
        placing("Panel_Rear_Lower", "panel_front", ["panel_gap", "width + panel_t", "panel_gap"], FRONT)?,
        placing("Edge_X_Bottom_Front", "edge_x", ["reach", "0", "0"], ("+x", "+y"))?,
        placing("Edge_X_Bottom_Rear", "edge_x", ["reach", "width", "0"], ("+x", "+z"))?,
    ];
    let sides: [(&str, &str, &str, Facing); 4] = [
        ("Front_Left", "0", "0", AS_IS),
        ("Rear_Left", "0", "width", ("+z", "-y")),
        ("Front_Right", "length", "0", ("+z", "+y")),
        ("Rear_Right", "length", "width", ("+z", "-x")),
    ];
    for (side, x, y, turns) in sides {
        out.push(placing(&format!("Edge_Z_{side}_Lower"), "edge_z", [x, y, "reach"], turns)?);
    }
    Ok(out)
}

/// Plain bottom Y edges, where the rail isn't.
const EDGES_Y: [(&str, [&str; 3], Facing); 2] = [
    ("Edge_Y_Left_Bottom", ["0", "reach", "0"], ("+y", "+z")),
    ("Edge_Y_Right_Bottom", ["length", "reach", "0"], ("+y", "-x")),
];

const FIRST_ORDER: [&str; 9] =
    ["length", "width", "height", "panel_t", "key_x", "key_y", "key_z", "rail_on", "key_rail"];

#[derive(Debug)]
pub struct HybridCaseBottom;

impl Composite for HybridCaseBottom {
    fn key(&self) -> &'static str {
        "hybrid_case_bottom"
    }
    fn title(&self) -> &'static str {
        "Hybrid case, bottom"
    }
    fn params(&self) -> Vec<Param> {
        let params = with_groups(
            vec![
                param("length", "350", "inside, along x"),
                param("width", "260", "inside, along y"),
                param("height", "110", "inside, from the floor to the split"),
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
                param("key_z", "'F", "the Z edges' pieces, from the bottom corner"),
                param("rail_on", "1", "1 shows the rail, 0 leaves it off"),
                param("key_rail", "'F", "the rail's middle sections, from the left end piece"),
                param("notch_width", "125", "across the bottom Y edges, centred, to clear the rack"),
                param("rack_gap", "0.15", "the rack's top face below the rail's root, seated"),
                param("notch_clear", "1", "the notch's face above the rack's top face"),
                param(
                    "drop_on",
                    "15",
                    "at each end, after the bevel: the tongue cut back to a key that drops into the rack",
                ),
                param("taper", "10", "after the drop-on: the tongue widens back to full size"),
                param("drop_clear", "0.5", "the key inside the tongue's neck, each side"),
                param("drop_chamfer", "1", "45 degrees on the key's tip edges"),
                param("rail_screws", "1", "1: two rows of screws up through the rail into the bottom panel; 0 none"),
                param("mount_on", "1", "1 puts the mounting plate on the rail, 0 leaves it off"),
                param("mount_length", "150", "the mounting plate, along the rail"),
                param("mount_width", "140", "the mounting plate, across: its flanges reach out to this"),
                param("mount_fixing", "0", "the mounting plate to the rack: 0 screws, 1 cable ties"),
                param("mount_rows", "2", "the mounting plate's rows of fixings, along the rail, centred"),
                param("mount_row_spacing", "120", "between the mounting plate's rows"),
                param("mount_hole_spacing", "50", "along each row: as many fixings as fit, centred"),
                param("mount_bar_type", "0", "cable ties: the rack's bars, 0 round, 1 square"),
                param("mount_bar_size", "10", "cable ties: the bar's diameter, or its width"),
                param("strap_on", "1", "1 puts a strap catch on each end panel of the base, 0 leaves them off"),
                param("strap_gap", "1", "each catch's rail plate, its top end below the split"),
                param("edge_odd", "12.5", "tunable: an edge piece this long, printed on its own, not placed"),
                param(
                    "notch_odd",
                    "=edge_odd",
                    "tunable: a notched bottom Y edge piece (the rack's notch, no bottom screws)",
                ),
                param("rail_odd", "=edge_odd", "tunable: a rail middle section, to go with the edge piece"),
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
                (
                    "Rail",
                    &[
                        "rail_on",
                        "key_rail",
                        "notch_width",
                        "rack_gap",
                        "notch_clear",
                        "drop_on",
                        "taper",
                        "drop_clear",
                        "drop_chamfer",
                        "rail_screws",
                    ],
                ),
                (
                    "Mounting plate",
                    &[
                        "mount_on",
                        "mount_length",
                        "mount_width",
                        "mount_fixing",
                        "mount_rows",
                        "mount_row_spacing",
                        "mount_hole_spacing",
                        "mount_bar_type",
                        "mount_bar_size",
                    ],
                ),
                ("Strap catches", &["strap_on", "strap_gap"]),
                ("Tunable parts", &["edge_odd", "notch_odd", "rail_odd"]),
            ],
        );
        with_first_order(params, &FIRST_ORDER)
    }
    fn fixed(&self) -> Vec<Named> {
        vec![
            named(
                "rail_w",
                "rail_end.rail_w",
                "the rail's modelled width (printed narrower by its printer_width_offset)",
            ),
            named("rail_depth", "rail_end.depth", "the rail's tongue, root to tip"),
            named("mount_clear", "mount_plate.clearance", "the mounting plate's gap round the rail"),
            named(
                "catch_reach",
                "strap_rail.screw_l + strap_rail.head_sink - strap_rail.rail_depth + strap_rail.tip_min",
                "a strap catch's screw, from its rails' tips to the panel's far face, short by its tip_min",
            ),
            named(
                "rail_key_hw",
                "rail_end.width / 2 + rail_end.tip_radius / tan(30) - rail_end.tip_radius - rail_end.depth / tan(60) + 1 / tan(30) - 1",
                "the rail's root half-width with its radius: the drop-on key's at the neck",
            ),
        ]
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named(
                "reach",
                "corner_size - (panel_t + skin)",
                "how far a corner reaches along an edge from the inside face",
            ),
            named("panel_l", "length - 2 * panel_gap", "the bottom, front and rear panels' length"),
            named("panel_w", "width - 2 * panel_gap", "the bottom, left and right panels' width"),
            named("side_h", "height - panel_gap", "the side panels' height"),
            named(
                "rail_dropped",
                "(width - notch_width) / 2 - reach - 1.5 * gap < min_fit ? 1 : 0",
                "1: too narrow for the notch; the rail drops below the edges, which aren't cut",
            ),
            named(
                "rail_base",
                "rail_dropped > 0 ? max(2; skin - rack_gap + notch_clear) : 2",
                "the rail's support: dropped, deep enough that the rack passes notch_clear under the edges",
            ),
            named(
                "rail_span",
                "rail_dropped > 0 ? rail_w + gap : notch_width",
                "the notch; dropped, no notch pieces: plain pieces from the corners to the end piece",
            ),
            named(
                "rail_plain",
                "(width - rail_span) / 2 - reach - 1.5 * gap",
                "a plain piece, from the corner to the notch",
            ),
            named(
                "rail_show",
                "rail_on > 0 ? (rail_plain < min_fit - 0.001 ? 0 : 1) : 0",
                "rail_on, unless the box is too narrow for even the dropped rail's pieces",
            ),
            named(
                "rail_notch",
                "(rail_span - rail_w) / 2 - 1.5 * gap",
                "a notched piece, from the notch's end to the end piece",
            ),
            named(
                "notch_depth",
                "rail_dropped > 0 ? 0 : skin - rail_base - rack_gap + notch_clear",
                "cut from the bottom Y edges' underside",
            ),
            named(
                "end_length",
                "max(corner_size; bevel * cos(45) + rail_base + rail_depth - skin + drop_on + taper + 1)",
                "an end piece's tongue, from the outside face",
            ),
            named("rail_run", "length + 2 * (panel_t + skin) - 2 * end_length", "between the end pieces"),
            named(
                "rail_screw_y",
                "(19.95 / 2 + rail_key_hw - drop_clear - drop_chamfer) / 2",
                "each screw row off the centre line: midway between the groove and the drop-on key's side",
            ),
            named("n0", "(width - rail_span) / 2", "the notch's front end"),
            named(
                "catch_base",
                "max(1; catch_reach - panel_t)",
                "a strap catch's rail plate, thick enough that its screws stop short of the panel's far face",
            ),
            named("catch_x", "panel_t + catch_base", "a strap catch's rails' root, out from the inside face"),
            named("y0", "(width - rail_w) / 2", "the end piece's front side"),
        ]
    }
    fn checks(&self) -> Vec<Check> {
        vec![check("height - reach", "the bottom is lower than its corners: raise height")]
    }
    fn parts(&self) -> Vec<Part> {
        let grey = [0.80, 0.80, 0.78];
        let catch = [("ply", "panel_t"), ("rail_base", "catch_base")];
        let panel = |name: &str, length: &str, width: &str| {
            part(name, "panel", &[("length", length), ("width", width), ("thickness", "panel_t")]).colour(PLYWOOD)
        };
        vec![
            corner(),
            part("edge_x", "edge_run", &edge_run("length - 2 * reach", "key_x", "1", "1")).print(),
            part("edge_y", "edge_run", &edge_run("width - 2 * reach", "key_y", "1", "1")).print(),
            part("edge_z", "edge_run", &edge_run("height - reach", "key_z", "1", "0")).print(),
            part(
                "rail_end",
                "rail_end",
                &with_section(&[
                    ("size", "edge_size"),
                    ("notch", "notch_depth"),
                    ("corner_size", "corner_size"),
                    ("nominal_spacing", "nominal_spacing"),
                    ("min_spacing", "min_spacing"),
                    ("screws", "rail_screws"),
                    ("base_depth", "rail_base"),
                    ("drop_on", "drop_on"),
                    ("taper", "taper"),
                    ("drop_clear", "drop_clear"),
                    ("drop_chamfer", "drop_chamfer"),
                ]),
            )
            .print(),
            part(
                "rail_plain",
                "box_edge",
                &with_section(&[
                    ("length", "rail_plain"),
                    ("size", "edge_size"),
                    ("nominal_spacing", "nominal_spacing"),
                    ("min_spacing", "min_spacing"),
                ]),
            )
            .colour(grey)
            .print(),
            part(
                "rail_notch",
                "box_edge",
                &with_section(&[
                    ("length", "rail_notch"),
                    ("size", "edge_size"),
                    ("relief", "notch_depth"),
                    ("holes_x", "0"),
                    ("nominal_spacing", "nominal_spacing"),
                    ("min_spacing", "min_spacing"),
                ]),
            )
            .colour(grey)
            .print(),
            part(
                "sections",
                "rail_run",
                &[
                    ("run", "rail_run"),
                    ("key", "key_rail"),
                    ("fallback", "<<F>>"),
                    ("small", "small"),
                    ("medium", "medium"),
                    ("large", "large"),
                    ("gap", "gap"),
                    ("min_fit", "min_fit"),
                    ("base_depth", "rail_base"),
                    ("screws", "rail_screws"),
                    ("screw_y", "rail_screw_y"),
                    ("drill_inset", "drill_inset"),
                    ("nominal_spacing", "nominal_spacing"),
                    ("min_spacing", "min_spacing"),
                    ("screw_r", "screw_r"),
                    ("head_r", "head_r"),
                    ("head_h", "head_h"),
                ],
            )
            .print(),
            // The box slides on over the plate: beside the rail the notched pieces clear
            // its top face already; beyond them its flanges step down so the plain
            // pieces pass notch_clear over them, the step's gusset only as wide as the
            // room before them.
            // Dropped, nothing is notched and the step is 0 deep: no step (a narrower one
            // would fall inside the slot's block).
            part(
                "mount_plate",
                "rail_mount_plate",
                &[
                    ("length", "mount_length"),
                    ("plate_width", "mount_width"),
                    ("fixing", "mount_fixing"),
                    ("rows", "mount_rows"),
                    ("row_spacing", "mount_row_spacing"),
                    ("hole_spacing", "mount_hole_spacing"),
                    ("bar_type", "mount_bar_type"),
                    ("bar_size", "mount_bar_size"),
                    ("step_width", "rail_dropped > 0 ? mount_width : min(mount_width; rail_span - 2 * notch_clear)"),
                    ("step_fillet", "notch_clear + gap / 2"),
                    ("step_drop", "max(0; skin + notch_clear - rail_base - mount_clear)"),
                ],
            )
            .print(),
            // The strap's catches: strap_anchor's rail plate, housing (with the strap's back) and leaves locked.
            part("strap_rail", "strap_anchor", &catch).pieces(&["rail"]).print(),
            // The housing prints with its web support; the leaves print as laid out to print.
            part("strap_housing", "strap_anchor", &catch).pieces(&["housing"]).prints(&["housing", "web_support"]),
            part("strap_leaves", "strap_anchor", &catch).pieces(&["leaf_locked"]).prints(&["leaf"]),
            // Tunable: printed on their own at any length; not placed.
            part(
                "edge_odd",
                "box_edge",
                &with_section(&[
                    ("length", "edge_odd"),
                    ("size", "edge_size"),
                    ("nominal_spacing", "nominal_spacing"),
                    ("min_spacing", "min_spacing"),
                ]),
            )
            .print(),
            part(
                "notch_odd",
                "box_edge",
                &with_section(&[
                    ("length", "notch_odd"),
                    ("size", "edge_size"),
                    ("relief", "notch_depth"),
                    ("holes_x", "0"),
                    ("nominal_spacing", "nominal_spacing"),
                    ("min_spacing", "min_spacing"),
                ]),
            )
            .print(),
            part(
                "rail_odd",
                "topeak_rail",
                &[
                    ("length", "rail_odd"),
                    ("base_width", "-1"),
                    ("end_taper", "0"),
                    ("base_depth", "rail_base"),
                    ("printer_width_offset", "0.2"),
                    ("screws", "rail_screws"),
                    ("screw_y", "rail_screw_y"),
                    ("drill_inset", "drill_inset"),
                    ("nominal_spacing", "nominal_spacing"),
                    ("min_spacing", "min_spacing"),
                    ("screw_r", "screw_r"),
                    ("head_r", "head_r"),
                    ("head_h", "head_h"),
                ],
            )
            .print(),
            panel("panel_floor", "panel_l", "panel_w"),
            panel("panel_side", "side_h", "panel_w"),
            panel("panel_front", "panel_l", "side_h"),
        ]
    }
    fn place(&self, r: &mut Placer) -> Result<usize, Error> {
        let mut out = vec![];
        for (name, fx, fy, turns) in CORNERS {
            let at = (if fx { "length" } else { "0" }, if fy { "width" } else { "0" }, "0");
            out.push(r.instance(name, "corner", at, &facing(turns.0, turns.1)?)?);
        }
        for (name, part, [x, y, z], turns) in placings()? {
            out.push(r.instance(&name, part, (x, y, z), &turns)?);
        }
        let mut plain_y = vec![];
        for (name, [x, y, z], turns) in EDGES_Y {
            plain_y.push(r.instance(name, "edge_y", (x, y, z), &facing(turns.0, turns.1)?)?);
        }
        let mut rail = vec![r.instance(
            "Rail",
            "sections",
            ("end_length - (panel_t + skin)", "width / 2", "-panel_t - rail_base"),
            &[],
        )?];
        let plate = r.instance(
            "MountPlate_on_rail",
            "mount_plate",
            ("length / 2 - mount_length / 2", "width / 2", "-panel_t - rail_base"),
            &[],
        )?;
        rail.push(r.choose("mount_on", plate, None));
        for side in ["Left", "Right"] {
            let mut notched = vec![];
            for (piece, part, start) in RAIL_ROW {
                let piece = if side == "Right" {
                    piece.replace("Front", "R_").replace("Rear", "Front").replace("R_", "Rear")
                } else {
                    piece.into()
                };
                let (at, along): ([String; 3], Facing) = match (part, start) {
                    ("rail_end", _) | (_, None) => (["0", "width / 2", "0"].map(String::from), AS_IS),
                    (_, Some(start)) => (["0".into(), start.into(), "0".into()], ALONG_Y),
                };
                let (at, (fz, fx)) = if side == "Right" {
                    // the left turned half round about z
                    let y = start.map_or("width / 2".to_string(), |s| format!("width - ({s})"));
                    (["length".into(), y, "0".into()], if along == AS_IS { ("+z", "-x") } else { ("-y", "+z") })
                } else {
                    (at, along)
                };
                let [x, y, z] = at;
                let placed = r.instance(&format!("Rail_{side}_{piece}"), part, (x, y, z), &facing(fz, fx)?)?;
                if part == "rail_notch" { notched.push(placed) } else { rail.push(placed) }
            }
            // Dropped, the notched pieces go: the plain pieces reach the end piece.
            let group = r.group(&format!("notched_{}", side.to_lowercase()), &notched);
            rail.push(r.choose("1 - rail_dropped", group, None));
        }
        let shown = r.group("rail", &rail);
        let hidden = r.group("bottom_y", &plain_y);
        out.push(r.choose("rail_show", shown, Some(hidden)));
        // A catch on each end panel: its z (from the rails' tips to the panel) out of the
        // case, its x (down the rails from their top end) down; the right half round.
        let mut catches = vec![];
        for (side, x, (fz, fx)) in [("Left", "-catch_x", ("+x", "-z")), ("Right", "length + catch_x", ("-x", "-z"))] {
            for (piece, part) in [("rail", "strap_rail"), ("housing", "strap_housing"), ("leaf_locked", "strap_leaves")]
            {
                let placed = r.instance(
                    &format!("StrapCatch_{side}_{piece}"),
                    part,
                    (x, "width / 2", "height - strap_gap"),
                    &facing(fz, fx)?,
                )?;
                catches.push(placed);
            }
        }
        let strap = r.group("strap", &catches);
        out.push(r.choose("strap_on", strap, None));
        Ok(r.group("bottom", &out))
    }
}
