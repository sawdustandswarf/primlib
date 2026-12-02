//! The mate to a `topeak_rail`, made to fix to a bike rack: a `topeak_rail_housing`
//! block `block_width` wide on a plate `plate_width` wide and `length` long (140 by 150
//! at the defaults), screwed or tied to the rack. A box with the rail slides on along
//! x. Not yet printed.
//!
//! **Frame:** the rail's: centred on y = 0, x from 0 to `length`, the rail's root at z
//! = 0, so the top face is at z = -`clearance`. A `topeak_rail` built at the same
//! origin sits in it, mated.
//!
//! **Plate:** the block carries the housing's slot and guide, with `plate_thickness`
//! under the slot's floor; the flanges either side are `flange_thickness` thick and
//! level with the top face.
//!
//! **Step:** beyond `step_width` (the middle, across y) the flanges can step down by
//! `step_drop`, keeping their thickness, to clear deeper parts of the box that pass
//! over them as it slides on; by default there's no step. A 45 degree gusset under each
//! step keeps the section through it the full depth, and another, `step_fillet` across,
//! fills the step's top corner. If the fixings reach beyond the step, every screw head
//! or tie channel is sunk by `step_drop` as well.
//!
//! **Fixings:** `rows` rows along x, `row_spacing` apart across y, centred, each with
//! as many fixings as fit `hole_spacing` apart, centred. Each fixing has a boss under
//! the flange: `boss_width` across at its foot, at least `boss_depth` down from the top
//! face, deeper where the fixing needs it (a screw head and 1 mm, or the tie channel,
//! the bar's groove and 1 mm, below any step), its sides at 45 degrees up to the
//! flange. `fixing` switches live between screws (0) and cable ties (1). `fixing`,
//! `hole_type` and `bar_type` switch by arithmetic (0 or 1, and 0, 1 or 2), not
//! conditionals, so a saved file switches the same way.
//!
//! **Screws** (`fixing` 0) go down through the bosses into the rack, their heads
//! `head_sink` under the top face so the rail slides over them: `hole_type` 0 none, 1
//! countersunk (90 degrees, `head_r`), 2 counterbored (`bore_r`, `bore_depth`).
//!
//! **Cable ties** (`fixing` 1, no screw holes): each row sits on a bar of the rack, in
//! a groove along x under the bosses, round or square (`bar_type`), `bar_size` across
//! less `bar_squeeze` per side so it grips, sunk `bar_depth` into it (two thirds of its
//! radius by default). Above the groove the boss keeps at least `plate_thickness` under
//! the tie channel: if the bar sits deeper, the bosses grow deeper. At each fixing two
//! slots go down beside the bar, `tie_gap` off it, and a channel `tie_channel` deep
//! crosses the top face between them, so the tie stays clear of the rail.
//!
//! **Print:** standing on its x = 0 end, so the slot prints as the housing does.
//! Everything is cut to print that way without supports: the bosses are cones, the
//! holes are teardrops pointing up (+x), the tie slots peak at 45 degrees, and the tie
//! channel's upper side slopes at 45.

use super::box_edge::away;
use super::rail15::taper;
use super::topeak_rail_housing::{TopeakRailHousing, body as housing_body};
use crate::primitive::{Page, Primitive, check, dim, grouped, iso_dim, named, param};
use crate::record::{Builder, Node, Points};
use crate::{Check, Error, Named, Param};

fn plate() -> Vec<Param> {
    vec![
        param("clearance", "0.30", "the gap between the printed rail and the slot, normal to every face, per side"),
        param("length", "150", "along x, the rail's direction"),
        param("plate_width", "140", "across, y: the flanges reach out to this"),
        param("block_width", "80", "the slot's block, across y, as thick as the slot needs"),
        param("plate_thickness", "3", "the attachment plate's thickness under the slot's floor"),
        param("flange_thickness", "5", "the flanges either side of the block, down from the top face"),
        param(
            "step_width",
            "=plate_width",
            "across y, the middle that stays at the top face; beyond it the flanges step down (the default: no step)",
        ),
        param(
            "step_drop",
            "0",
            "how far the flanges beyond step_width step down, the same thickness, to clear what passes over them",
        ),
        param(
            "step_fillet",
            "=step_drop",
            "the 45 degree gusset in the step's top corner, across (at most step_drop); one goes under the step as well, step_drop across",
        ),
        taper(),
        param(
            "printer_width_offset",
            "0",
            "added to the slot's width in the model, half to each side; not part of the fit",
        ),
    ]
}

fn fixings() -> Vec<Param> {
    vec![
        param("fixing", "0", "0 screws, 1 cable ties; switches live"),
        param("rows", "2", "rows of fixings along x, centred across y"),
        param("row_spacing", "120", "between the rows, across y"),
        param("hole_spacing", "50", "along each row: as many as fit, centred"),
        param("boss_width", "20", "each boss's foot, across: the boss widens from it at 45 deg up to the flange"),
        param(
            "boss_depth",
            "=depth + plate_thickness",
            "the least material at each fixing, down from the top face (the default is level with the block's underside); a boss grows deeper where its screw head, or its tie channel and bar groove, need it",
        ),
    ]
}

fn screws() -> Vec<Param> {
    vec![
        param("hole_type", "1", "0 none, 1 countersunk, 2 counterbored; switches live"),
        param("screw_r", "2.2", "the hole's radius (M4)"),
        param("head_r", "4.2", "the countersink's radius at the top"),
        param("bore_r", "4.2", "the counterbore's radius"),
        param("bore_depth", "4.5", "the counterbore's depth, down from the top face"),
        param("head_sink", "0.5", "the head's top below the top face, so the rail slides over it"),
    ]
}

fn ties() -> Vec<Param> {
    vec![
        param("bar_type", "0", "the rack's bars: 0 round, 1 square; switches live"),
        param("bar_size", "10", "the bar's diameter, or its width across"),
        param("bar_depth", "=bar_size / 3", "how deep the bar sits in its groove: two thirds of its radius by default"),
        param("bar_squeeze", "0.2", "the bar's groove is this much under the bar, per side, so it grips"),
        param("tie_width", "5", "the tie slots along x (a 4.8 mm tie)"),
        param("tie_thickness", "2", "the tie slots across y"),
        param("tie_gap", "1", "between the bar's side and each tie slot"),
        param("tie_channel", "1.5", "the tie's channel across the top face, deep"),
    ]
}

/// The gussets' size in the step's top corner: at most the drop, never 0.
const CORNER: &str = "max(min(step_fillet; step_drop); 0.01)";

#[derive(Debug)]
pub struct RailMountPlate;

impl Primitive for RailMountPlate {
    fn page(&self) -> Page {
        Page {
            // Under "Section", cut across at the first fixings: the slot, the block,
            // the flanges and a boss and its hole in each row.
            section_on_page: true,
            section_cutaway: Some(["first_x", "plate_width"]),
            // The housing's profile corners: construction only (its own page has them).
            page_hidden: vec![
                "t_tip",
                "t_root",
                "tip_hw",
                "root_hw",
                "width_check",
                "grow",
                "floor_hw",
                "mouth_hw",
                "lip_end",
            ],
            iso: vec![
                iso_dim(["0", "-plate_width / 2", "top"], ["length", "-plate_width / 2", "top"], "-y", 1.0, "length"),
                iso_dim(
                    ["length", "-plate_width / 2", "top"],
                    ["length", "plate_width / 2", "top"],
                    "+x",
                    2.0,
                    "plate_width",
                ),
            ],
            views: vec![
                dim(
                    "front",
                    "u",
                    ["0", "-plate_width / 2", "foot"],
                    &[["length", "-plate_width / 2", "foot"]],
                    2.0,
                    "length",
                ),
                dim(
                    "front",
                    "u",
                    ["first_x", "first_y", "foot"],
                    &[["first_x + hole_spacing", "first_y", "foot"]],
                    1.0,
                    "hole_spacing",
                ),
                dim(
                    "side",
                    "u",
                    ["length", "-plate_width / 2", "foot"],
                    &[["length", "plate_width / 2", "foot"]],
                    2.0,
                    "plate_width",
                ),
                dim(
                    "side",
                    "u",
                    ["length", "first_y", "foot"],
                    &[["length", "first_y + row_spacing", "foot"]],
                    1.0,
                    "row_spacing",
                ),
                dim(
                    "side",
                    "u",
                    ["length", "-block_width / 2", "top"],
                    &[["length", "block_width / 2", "top"]],
                    -1.0,
                    "block_width",
                ),
                dim(
                    "side",
                    "v",
                    ["length", "plate_width / 2", "top - flange_thickness"],
                    &[["length", "plate_width / 2", "top"]],
                    -1.0,
                    "flange_thickness",
                ),
            ],
            fits: vec![("topeak_rail", "a rail slid in, built at the same origin")],
            ..Page::default()
        }
    }
    fn shape_on_page(&self) -> bool {
        false
    }
    fn source(&self) -> &'static str {
        include_str!("rail_mount_plate.rs")
    }
    fn derived_on_page(&self) -> bool {
        true
    }
    fn key(&self) -> &'static str {
        "rail_mount_plate"
    }
    fn title(&self) -> &'static str {
        "Rail mount plate"
    }
    fn params(&self) -> Vec<Param> {
        grouped(&[("Plate", &plate()), ("Fixings", &fixings()), ("Screws", &screws()), ("Cable ties", &ties())])
    }
    fn fixed(&self) -> Vec<Named> {
        TopeakRailHousing.fixed()
    }
    fn derived(&self) -> Vec<Named> {
        let mut d = TopeakRailHousing.derived();
        d.extend([
            named("block_depth", "depth + plate_thickness", "the block, down from the top face"),
            named("top", "-clearance", "the top face"),
            named("per_row", "max(1; floor((length - boss_width) / hole_spacing) + 1)", "fixings per row"),
            named("first_x", "length / 2 - (per_row - 1) * hole_spacing / 2", "the first fixing along x"),
            named("first_y", "-(rows - 1) * row_spacing / 2", "the first row across y"),
            named("inner_y", "mod(rows; 2) > 0 ? 0 : row_spacing / 2", "the innermost row off the centre"),
            named("tie_y", "bar_size / 2 + tie_gap + tie_thickness / 2", "each tie slot's centre off its row"),
            named(
                "reach",
                "fixing > 0 ? tie_y + tie_thickness / 2 : (hole_type == 2 ? bore_r : head_r)",
                "a fixing's cut, half across y",
            ),
            named("bar_r", "bar_size / 2 - bar_squeeze", "the bar groove's half-width"),
            named(
                "sunk",
                "(rows - 1) * row_spacing / 2 + reach > step_width / 2 ? step_drop : 0",
                "the fixings' seats below the top face: the step's drop if any reach past it",
            ),
            named("seat", "top - sunk", "the face the screw heads and ties sit under"),
            named("screw_need", "max(head_sink + head_r - screw_r; bore_depth) + 1", "under a seat: a head and 1 mm"),
            named(
                "tie_need",
                "tie_channel + plate_thickness + bar_depth",
                "under a seat: the tie's channel, plate_thickness, and the bar's groove",
            ),
            named(
                "boss_reach",
                "max(boss_depth; max(sunk + fixing * tie_need + (1 - fixing) * screw_need; step_drop + flange_thickness + 0.5))",
                "the bosses' depth from the top face: boss_depth, or deeper where the fixing needs it",
            ),
            named("foot", "-clearance - boss_reach", "the bosses' feet"),
        ]);
        d
    }
    fn checks(&self) -> Vec<Check> {
        let mut c = TopeakRailHousing.checks();
        c.extend([
            check("plate_width - block_width", "plate_width must be more than block_width"),
            check("flange_thickness", "flange_thickness must be positive"),
            check("block_depth - flange_thickness", "the flanges are thicker than the block"),
            check("boss_depth - flange_thickness", "boss_depth must be more than flange_thickness"),
            check("rows", "rows must be at least 1"),
            check("hole_spacing", "hole_spacing must be positive"),
            check("length - boss_width", "length must be more than boss_width"),
            check(
                "inner_y - reach - mouth_hw - 1",
                "the innermost row cuts into the slot: raise row_spacing, or use an even number of rows",
            ),
            check(
                "plate_width / 2 - (rows - 1) * row_spacing / 2 - reach - 1",
                "the outer rows' holes or tie slots leave under 1 mm to the plate's edge",
            ),
            check("head_r - screw_r", "head_r must be more than screw_r"),
            check("bore_r - screw_r", "bore_r must be more than screw_r"),
            check("fixing > 0 ? flange_thickness - tie_channel - 1 : 1", "the tie channel is too deep"),
            check("bar_r", "bar_squeeze leaves no groove"),
            check("bar_depth", "bar_depth must be positive"),
            check("bar_r - bar_depth + 0.000001", "bar_depth must be no more than the bar's radius"),
            check("fixing * (1 - fixing) == 0 ? 1 : 0", "fixing must be 0 or 1"),
            check("bar_type * (1 - bar_type) == 0 ? 1 : 0", "bar_type must be 0 or 1"),
            check("hole_type * (1 - hole_type) * (2 - hole_type) == 0 ? 1 : 0", "hole_type must be 0, 1 or 2"),
            check("step_width - block_width", "step_width must be at least block_width"),
            check("plate_width - step_width + 0.000001", "step_width must be no more than plate_width"),
            check("step_drop + 0.000001", "step_drop can't be negative"),
        ]);
        c
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let (block, slot) = housing_body(b)?;
        let flange = ("-clearance - flange_thickness", "-clearance");
        let low = ("-clearance - step_drop - flange_thickness", "-clearance - step_drop");
        let mut parts = vec![b.box_("flange_mid", ("0", "length"), ("-step_width / 2", "step_width / 2"), flange)];
        for (k, ys) in steps() {
            parts.push(b.box_(&format!("flange_{k}"), ("0", "length"), ys, low));
        }
        parts.extend(gussets(b));
        let flanges = b.fuse("flanges", &parts);
        let boss = b.cone(
            "boss",
            "z",
            ("0", "0"),
            "boss_width / 2",
            "boss_width / 2 + boss_reach - flange_thickness + 0.5",
            ("foot", "-clearance - flange_thickness + 0.5"),
        );
        let bosses = grid(b, "bosses", boss);
        // The bosses widen past the plate's edges and ends: keep what's inside.
        let mut outline =
            vec![b.box_("outline_mid", ("0", "length"), ("-step_width / 2", "step_width / 2"), ("foot - 1", "1"))];
        for (k, ys) in steps() {
            outline.push(b.box_(&format!("outline_{k}"), ("0", "length"), ys, ("foot - 1", "-clearance - step_drop")));
        }
        let outline = b.fuse("outline", &outline);
        let mut solid = vec![block, flanges, bosses];
        solid.extend(top_gussets(b));
        let solid = b.fuse("solid", &solid);
        let mut all = vec![outline];
        for (k, ys) in corners() {
            let z = ("-clearance - step_drop - 0.01".to_string(), format!("-clearance - step_drop + {CORNER} + 0.02"));
            all.push(b.box_(&format!("outline_corner_{k}"), ("0", "length"), ys, z));
        }
        let all = b.fuse("outline_all", &all);
        let plate = b.common("plate", &[solid, all]);
        let tool = fixing_tool(b);
        let fixings = grid(b, "fixings", tool);
        let grooves = grooves(b);
        Ok(b.cut("", plate, &[slot, fixings, grooves]))
    }
}

/// Under each step, along x: a 45 degree gusset from the upper flange's underside,
/// `step_drop` inside the step, down to the lower flange's underside at the step, so the
/// section through the step is the full flange_thickness + step_drop, not just where the
/// two flanges overlap. With no step it sits far off.
fn gussets(b: &mut Builder) -> Vec<Node> {
    let (g, off) = ("max(step_drop; 0.01)", away("step_drop"));
    let under = "-clearance - flange_thickness";
    let mut out = vec![];
    for (k, sign) in [("lo", "-"), ("hi", "")] {
        let y = |e: &str| format!("{sign}(step_width / 2 + ({e})) + {off}");
        let pts: Points = vec![
            vec![y(&format!("-{g}")), format!("{under} + 0.01")],
            vec![y("0.01"), format!("{under} + 0.01")],
            vec![y("0.01"), format!("{under} - {g}")],
        ];
        out.push(b.prism(&format!("gusset_{k}"), &pts, "yz", ("0", "length")));
    }
    out
}

/// Across y, round each step's top corner: what the top gussets may fill.
fn corners() -> [(&'static str, (String, String)); 2] {
    [
        ("lo", (format!("-(step_width / 2 + {CORNER} + 0.01)"), "-(step_width / 2 - 0.01)".into())),
        ("hi", ("step_width / 2 - 0.01".into(), format!("step_width / 2 + {CORNER} + 0.01"))),
    ]
}

/// In each step's top corner, along x: a 45 degree gusset `step_fillet` across, from
/// the step's face out over the lower flange. With no step it sits far below, where the
/// outline drops it.
fn top_gussets(b: &mut Builder) -> Vec<Node> {
    let (g, off) = (CORNER, away("step_drop"));
    let low = format!("-clearance - step_drop - {off}");
    let mut out = vec![];
    for (k, sign) in [("lo", "-"), ("hi", "")] {
        let y = |e: &str| format!("{sign}(step_width / 2 + ({e}))");
        let pts: Points = vec![
            vec![y("-0.01"), format!("{low} - 0.01")],
            vec![y(g), format!("{low} - 0.01")],
            vec![y("-0.01"), format!("{low} + {g} + 0.01")],
        ];
        out.push(b.prism(&format!("top_gusset_{k}"), &pts, "yz", ("0", "length")));
    }
    out
}

/// The flanges beyond step_width, each side: overlapping the middle a little, so with no
/// step they're never empty.
fn steps() -> [(&'static str, (&'static str, &'static str)); 2] {
    [("lo", ("-plate_width / 2", "-step_width / 2 + 0.01")), ("hi", ("step_width / 2 - 0.01", "plate_width / 2"))]
}

/// A hole along z, radius `r` at (0, `y`), with a 45 degree point towards +x, so it
/// prints standing on its x = 0 end.
fn teardrop(b: &mut Builder, suffix: &str, r: &str, span: (&str, &str), y: &str) -> Node {
    let root2 = 2f64.sqrt();
    let c = format!("({r}) * {:.10}", 1.0 / root2);
    let pts: Points = vec![
        vec![c.clone(), format!("({y}) - {c}")],
        vec![format!("({r}) * {root2:.10}"), y.into()],
        vec![c.clone(), format!("({y}) + {c}")],
        vec!["0".into(), y.into()],
    ];
    let point = b.prism(&format!("{suffix}_point"), &pts, "xy", span);
    let round = b.cylinder(&format!("{suffix}_round"), "z", ("0", y), r, span);
    b.fuse(suffix, &[round, point])
}

/// One fixing's cuts at (0, 0): the screw hole and its countersink or counterbore, or
/// the two tie slots and their channel. What isn't in use sits far off and cuts
/// nothing, so `fixing` and `hole_type` switch live.
fn fixing_tool(b: &mut Builder) -> Node {
    // Plain arithmetic, no conditional inside the comparison away() makes: FreeCAD
    // drops the brackets round one when it saves, changing what it means.
    let screw = away("(1 - fixing) * hole_type");
    let sink = away("(1 - fixing) * hole_type * (2 - hole_type)");
    let bore = away("(1 - fixing) * hole_type * (hole_type - 1)");
    let head_top = "seat - head_sink";
    let mut parts = vec![
        teardrop(b, "shank", "screw_r", ("foot - 1", "1"), &screw),
        teardrop(b, "sink_top", "head_r", (head_top, "1"), &sink),
    ];
    let cone_span = (format!("{head_top} - (head_r - screw_r)"), head_top.to_string());
    parts.push(b.cone("sink", "z", ("0", sink.as_str()), "screw_r", "head_r", cone_span));
    parts.push(teardrop(b, "bore", "bore_r", ("seat - bore_depth", "1"), &bore));
    let off = away("fixing");
    for (side, sign) in [("lo", "-"), ("hi", "")] {
        let yc = format!("{sign}tie_y + {off}");
        let pts: Points = vec![
            vec!["-tie_width / 2".into(), format!("{yc} - tie_thickness / 2")],
            vec!["tie_width / 2".into(), format!("{yc} - tie_thickness / 2")],
            vec!["tie_width / 2 + tie_thickness / 2".into(), yc.clone()],
            vec!["tie_width / 2".into(), format!("{yc} + tie_thickness / 2")],
            vec!["-tie_width / 2".into(), format!("{yc} + tie_thickness / 2")],
        ];
        parts.push(b.prism(&format!("tie_{side}"), &pts, "xy", ("foot - 1", "1")));
    }
    // The channel across the top, in (z, x): its upper (+x) side at 45 degrees.
    let ch = "tie_channel";
    let pts: Points = vec![
        vec!["seat - tie_channel".into(), "-tie_width / 2".into()],
        vec!["seat - tie_channel".into(), "tie_width / 2".into()],
        vec!["seat".into(), format!("tie_width / 2 + {ch}")],
        vec!["1".into(), format!("tie_width / 2 + {ch} + 1 - seat")],
        vec!["1".into(), "-tie_width / 2".into()],
    ];
    let span = (format!("-tie_y - tie_thickness / 2 + {off}"), format!("tie_y + tie_thickness / 2 + {off}"));
    parts.push(b.prism("channel", &pts, "zx", span));
    b.fuse("fixing", &parts)
}

/// `base`, made at (0, 0), at every fixing: `per_row` along x, `rows` across y.
fn grid(b: &mut Builder, suffix: &str, base: Node) -> Node {
    let along = b.array(&format!("{suffix}_row"), base, "x", "per_row", "first_x", "hole_spacing");
    b.array(suffix, along, "y", "rows", "first_y", "row_spacing")
}

/// The bars' grooves along each row, under the bosses: round or square, the one not in
/// use far off, so `bar_type` switches live; none with screws.
fn grooves(b: &mut Builder) -> Node {
    let (rnd, sq) = (away("fixing * (1 - bar_type)"), away("fixing * bar_type"));
    let round =
        b.cylinder("groove_round", "x", (rnd.as_str(), "foot + bar_depth - bar_r"), "bar_r", ("-1", "length + 1"));
    let square = b.box_(
        "groove_square",
        ("-1", "length + 1"),
        (format!("{sq} - bar_r"), format!("{sq} + bar_r")),
        ("foot - 1", "foot + bar_depth"),
    );
    let groove = b.fuse("groove", &[round, square]);
    b.array("grooves", groove, "y", "rows", "first_y", "row_spacing")
}
