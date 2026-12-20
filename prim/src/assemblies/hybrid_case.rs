//! HYBRID CASE: a box `length` by `width` by `height` inside, of plywood
//! panels `panel_t` thick held by eight printed corners (`box_corner`) and
//! sixteen keyed edge runs (`edge_run`), split at `split_height` into the
//! base and a lid that opens by `open_angle` about the hinge line along the
//! rear.
//!
//! Its halves are assemblies of their own, split at the joint:
//! `hybrid_case_bottom` (the base, with the rail) and `hybrid_case_top` (the
//! lid), each in its own frame from its floor; the top is placed at
//! `split_height` and turns with the latch plates. The base carries the
//! mounting plate (`mount_on`, `rail_mount_plate`) on its rail and the
//! shoulder strap's catches (`strap_on`, `strap_anchor`) on its end panels,
//! `strap_gap` under the split. Its tunable parts (`edge_odd`, `notch_odd`,
//! `rail_odd`, `hinge_odd`) print on their own and aren't placed. **The hinge row**
//! (`key_hinge`, `hinge_run`) runs between the rear Z edges at the split, and
//! **two rotary latches** sit on the front across it, `latch_spacing` apart:
//! they cross the split, so they are the case's (docs/PLAN.md, C6).

use crate::composite::{Composite, Kind, Part, Placer, facing, part};
use crate::primitive::{check, named, param, with_first_order, with_groups};
use crate::{Check, Error, Named, Param};

/// What a user tailors the case with: its sizes, the lid, the plywood, each
/// edge's and row's key, the rail and the latches.
const FIRST_ORDER: [&str; 14] = [
    "length",
    "width",
    "height",
    "split_height",
    "open_angle",
    "panel_t",
    "key_x",
    "key_y",
    "key_z_lower",
    "key_z_upper",
    "rail_on",
    "key_rail",
    "key_hinge",
    "latch_spacing",
];

/// box_edge's and box_corner's section and screws, bound from the case's names.
const SECTION: [&str; 7] = ["panel_t", "skin", "panel_gap", "bevel", "chamfer", "glue", "glue_ridge"];
const SCREWS: [&str; 5] = ["drill_inset", "screw_r", "head_r", "head_h", "screw_len"];

/// Where a part's own +z and +x point in the box (`facing`).
pub(crate) type Facing = (&'static str, &'static str);

/// No turn: a part's own +z and +x the box's.
pub(crate) const AS_IS: Facing = ("+z", "+x");

/// A placement: (name, part, at, turns).
pub(crate) type Placing = (String, &'static str, [String; 3], Vec<(&'static str, &'static str)>);

pub(crate) fn placing(name: &str, part: &'static str, at: [&str; 3], (z, x): Facing) -> Result<Placing, Error> {
    Ok((name.into(), part, at.map(String::from), facing(z, x)?))
}

/// A panel lies flat (length along x, width along y, thickness up z) and is
/// turned into its wall: a side panel stands with its thickness out along
/// -x, a front or rear one along -y. (The halves' panels.)
pub(crate) const SIDE: Facing = ("-x", "+z");
pub(crate) const FRONT: Facing = ("-y", "+x");

pub(crate) const PLYWOOD: [f64; 3] = [0.85, 0.72, 0.52];

/// With the rail on, each bottom Y edge is these, front to rear: (piece,
/// part, start along the left edge from the front). The end piece sits at
/// the rail's centre line; the others are box_edge's turned along +y, their
/// -x wall down. The right edge is the left turned half round about z.
pub(crate) const RAIL_ROW: [(&str, &str, Option<&str>); 5] = [
    ("PlainFront", "rail_plain", Some("reach + gap")),
    ("NotchFront", "rail_notch", Some("n0 + gap / 2")),
    ("End", "rail_end", None),
    ("NotchRear", "rail_notch", Some("y0 + rail_w + gap")),
    ("PlainRear", "rail_plain", Some("width - n0 + gap / 2")),
];
/// box_edge's z along +y, its -x wall down, its -y wall out.
pub(crate) const ALONG_Y: Facing = ("+y", "+z");

/// `first`, then the case's section and screws, each bound to its own name.
pub(crate) fn with_section<'a>(first: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut b = first.to_vec();
    b.extend(SECTION.iter().chain(&SCREWS).map(|n| (*n, *n)));
    b
}

/// An edge run's binds: `run` long, keyed by `key`, its gaps at the ends.
pub(crate) fn edge_run<'a>(run: &'a str, key: &'a str, lead_gap: &'a str, end_gap: &'a str) -> Vec<(&'a str, &'a str)> {
    with_section(&[
        ("run", run),
        ("key", key),
        ("fallback", "<<F>>"),
        ("small", "small"),
        ("medium", "medium"),
        ("large", "large"),
        ("gap", "gap"),
        ("min_fit", "min_fit"),
        ("lead_gap", lead_gap),
        ("end_gap", end_gap),
        ("size", "edge_size"),
        ("nominal_spacing", "nominal_spacing"),
        ("min_spacing", "min_spacing"),
    ])
}

/// The corner part, box_corner bound from a case's (or half's) names.
pub(crate) fn corner() -> Part {
    part(
        "corner",
        "box_corner",
        &with_section(&[("size", "corner_size"), ("drill_rows", "drill_rows"), ("drill_spacing", "drill_spacing")]),
    )
    .colour([0.25, 0.30, 0.38])
    .print()
}

/// The params the halves share with the case, each bound to the case's own.
const SHARED: [&str; 27] = [
    "length",
    "width",
    "panel_t",
    "corner_size",
    "skin",
    "panel_gap",
    "bevel",
    "chamfer",
    "glue",
    "glue_ridge",
    "drill_rows",
    "drill_spacing",
    "drill_inset",
    "screw_r",
    "head_r",
    "head_h",
    "screw_len",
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
];
const RAIL: [&str; 10] = [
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
];
const MOUNT: [&str; 9] = [
    "mount_on",
    "mount_length",
    "mount_width",
    "mount_fixing",
    "mount_rows",
    "mount_row_spacing",
    "mount_hole_spacing",
    "mount_bar_type",
    "mount_bar_size",
];
const STRAP: [&str; 5] = ["strap_on", "strap_gap", "edge_odd", "notch_odd", "rail_odd"];

/// A half's binds: the shared names, then its height and Z key, then `more`.
fn half<'a>(height: &'a str, key_z: &'a str, more: &[&'a str]) -> Vec<(&'a str, &'a str)> {
    let mut b: Vec<(&str, &str)> = SHARED.iter().map(|n| (*n, *n)).collect();
    b.extend([("height", height), ("key_z", key_z)]);
    b.extend(more.iter().map(|n| (*n, *n)));
    b
}

#[derive(Debug)]
pub struct HybridCase;

impl Composite for HybridCase {
    fn key(&self) -> &'static str {
        "hybrid_case"
    }
    fn title(&self) -> &'static str {
        "Hybrid case"
    }
    fn kind(&self) -> Kind {
        Kind::Assembly
    }
    fn titles(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("length", "Inside length"),
            ("width", "Inside width"),
            ("height", "Inside height"),
            ("split_height", "Lid split height"),
            ("open_angle", "Lid opening angle"),
            ("panel_t", "Panel thickness"),
            ("key_x", "Edge pieces along the length"),
            ("key_y", "Edge pieces along the width"),
            ("key_z_lower", "Edge pieces, base corners"),
            ("key_z_upper", "Edge pieces, lid corners"),
            ("rail_on", "Rail fitted"),
            ("key_rail", "Rail pieces"),
            ("key_hinge", "Hinge pieces"),
            ("latch_spacing", "Latch spacing"),
        ]
    }

    fn params(&self) -> Vec<Param> {
        let params = with_groups(
            vec![
                param("length", "350", "inside, along x"),
                param("width", "260", "inside, along y"),
                param("height", "180", "inside, along z"),
                param("split_height", "110", "where the lid splits off, from the inside floor"),
                param("open_angle", "0", "how far the lid is open, degrees; 0 shut"),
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
                param("key_z_lower", "'F", "the Z edges' pieces below the split, from the bottom corner"),
                param("key_z_upper", "'F", "the Z edges' pieces above the split, from the split"),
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
                param("hinge_odd", "13", "tunable: a T hinge this long (its ring pitch and leaves), printed whole"),
                param(
                    "key_hinge",
                    "'TFT",
                    "the hinge row, from the left rear Z edge: S, M, L, F, and T the little one",
                ),
                param("hinge_pitch", "10", "the hinges' ring pitch; rings: the length over it, at least 2"),
                param("hinge_side", "18", "each hinge leaf beyond its tab"),
                param("hinge_little", "13", "the T hinge's length"),
                param("hinge_pitch_little", "6.5", "the T hinge's ring pitch"),
                param("latch_spacing", "=length / 3", "between the two latch knobs' axes, centred"),
            ],
            &[
                ("Box", &["length", "width", "height", "split_height", "open_angle", "panel_t"]),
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
                        "key_z_lower",
                        "key_z_upper",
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
                ("Tunable parts", &["edge_odd", "notch_odd", "rail_odd", "hinge_odd"]),
                (
                    "Hinges and latches",
                    &["key_hinge", "hinge_pitch", "hinge_side", "hinge_little", "hinge_pitch_little", "latch_spacing"],
                ),
            ],
        );
        with_first_order(params, &FIRST_ORDER)
    }
    fn fixed(&self) -> Vec<Named> {
        vec![
            named(
                "hinge_face",
                "hinges.F.face",
                "the hinge's axis to its mounting faces: the lid's hinge line behind the rear panels",
            ),
            named("hinge_half", "hinges.F.plate / 2", "a hinge's axis to its leaf's side plate"),
            named("latch_plate", "latch_base.plate_w", "rotary_latch's plate width"),
            named("latch_joint", "latch_base.joint_y", "rotary_latch's split line above its origin"),
        ]
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named(
                "reach",
                "corner_size - (panel_t + skin)",
                "how far a corner reaches along an edge from the inside face",
            ),
            named("hinge_y", "width + panel_t + hinge_face", "the hinge line, front to back"),
            named(
                "edge_reach",
                "edge_size - (panel_t + skin)",
                "how far an edge reaches along a wall from the inside face",
            ),
            named("hinge_run", "length - 2 * edge_reach", "the hinge row, between the rear Z edges"),
            named(
                "hinge_a_little",
                "min(hinge_side; height - split_height - reach - gap - hinge_half)",
                "the T hinge's lid leaf: as the others, or short of the top corner by the gap",
            ),
            named(
                "hinge_b_little",
                "min(hinge_side; split_height - reach - gap - hinge_half)",
                "the T hinge's base leaf: as the others, or short of the bottom corner by the gap",
            ),
        ]
    }
    fn checks(&self) -> Vec<Check> {
        vec![
            check("split_height - reach", "the split is inside the bottom corners: raise split_height"),
            check("height - split_height - reach", "the split is inside the top corners: lower split_height"),
            check(
                "height - split_height - edge_reach - hinge_half - hinge_side >= 0 ? 1 : 0",
                "the lid is too short for the hinge leaves: lower split_height or hinge_side",
            ),
            check(
                "split_height - edge_reach - hinge_half - hinge_side >= 0 ? 1 : 0",
                "the base is too short for the hinge leaves: raise split_height or lower hinge_side",
            ),
            check("hinge_a_little >= 0 ? 1 : 0", "the lid is too short for the T hinge"),
            check("hinge_b_little >= 0 ? 1 : 0", "the base is too short for the T hinge"),
            check("latch_spacing >= latch_plate + gap ? 1 : 0", "the latches overlap: raise latch_spacing"),
            check(
                "(length - latch_spacing - latch_plate) / 2 >= edge_reach ? 1 : 0",
                "a latch reaches a front Z edge: lower latch_spacing",
            ),
        ]
    }
    fn parts(&self) -> Vec<Part> {
        vec![
            part(
                "bottom",
                "hybrid_case_bottom",
                &half("split_height", "key_z_lower", &[&RAIL[..], &MOUNT[..], &STRAP[..]].concat()),
            ),
            part("top", "hybrid_case_top", &half("height - split_height", "key_z_upper", &[])),
            part(
                "hinges",
                "hinge_run",
                &[
                    ("run", "hinge_run"),
                    ("key", "key_hinge"),
                    ("fallback", "<<TFT>>"),
                    ("small", "small"),
                    ("medium", "medium"),
                    ("large", "large"),
                    ("little", "hinge_little"),
                    ("gap", "gap"),
                    ("min_fit", "min_fit"),
                    ("pitch", "hinge_pitch"),
                    ("pitch_little", "hinge_pitch_little"),
                    ("side", "hinge_side"),
                    ("side_a_little", "hinge_a_little"),
                    ("side_b_little", "hinge_b_little"),
                    ("open_angle", "-open_angle"),
                ],
            ),
            // Tunable: printed on its own, whole, at any length; not placed.
            part(
                "hinge_odd",
                "hinge",
                &[
                    ("length", "hinge_odd"),
                    ("rings", "max(2; floor(hinge_odd / hinge_pitch_little + 0.5))"),
                    ("side_a", "hinge_a_little"),
                    ("side_b", "hinge_b_little"),
                ],
            )
            .print(),
            part("latch_base", "rotary_latch", &[]).pieces(&["base"]).print(),
            part("latch_knob", "rotary_latch", &[]).pieces(&["knob"]).colour([0.93, 0.66, 0.18]).print(),
            part("latch_cap", "rotary_latch", &[]).pieces(&["cap"]).print(),
            part("latch_lid", "rotary_latch", &[]).pieces(&["lid"]).print(),
        ]
    }
    fn place(&self, r: &mut Placer) -> Result<usize, Error> {
        let mut base = vec![r.instance("Bottom", "bottom", ("0", "0", "0"), &[])?];
        let mut lid = vec![r.instance("Top", "top", ("0", "0", "split_height"), &[])?];
        // The hinge row on the hinge line; its lid halves turn on its own joint, as the lid's.
        base.push(r.instance("Hinge", "hinges", ("edge_reach", "hinge_y", "split_height"), &[])?);
        for (side, sign) in [("Left", "-"), ("Right", "+")] {
            let at = (format!("length / 2 {sign} latch_spacing / 2"), "-panel_t", "split_height - latch_joint");
            for piece in ["base", "knob", "cap", "lid"] {
                let placed = r.instance(
                    &format!("Latch_{side}_{piece}"),
                    &format!("latch_{piece}"),
                    at.clone(),
                    &facing("-y", "+x")?,
                )?;
                if piece == "lid" { lid.push(placed) } else { base.push(placed) }
            }
        }
        let shut = r.group("lid", &lid);
        base.push(r.joint("open", shut, ("0", "hinge_y", "split_height"), "x", "-open_angle")?);
        Ok(r.group("case", &base))
    }
}
