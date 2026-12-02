//! A catch for a fitting that must come off, such as a shoulder strap or a handle:
//! `rail_count` dovetail rails `rail_width` wide and `length` long on one plate screwed
//! to a panel, a housing with a slot for each that slides on until its end wall meets
//! the rails' ends, and two leaf springs that hold it there. The fitting is fixed to
//! the housing's back (`strap_anchor` is this catch with a plate for a strap's webbing
//! there). Not yet printed.
//!
//! **Frame:** the rails' own: x along the rails from 0 to `length`, y across, the rails
//! centred on y = 0, `pitch` apart; the rails' root at z = 0, their tip faces at z =
//! -`rail_depth`, and the plate's mounting face, on the panel, at z = `rail_base`. The
//! housing's open end is at x = 0 and its end wall past x = `length`: it goes on over
//! the rails' x = `length` end and slides towards x = 0 until the end wall meets them.
//! The parts are built locked, `clearance` off the end wall. Mounted on a side, x = 0
//! is at the top: the housing comes on from below, and its end wall, at the bottom,
//! takes the fitting's pull upwards.
//!
//! **Rail:** `rail_dovetail`s on a plate `rail_base` thick and `block_w` wide, one
//! piece, so they stay parallel. Each rail has `screws_per_end` countersunk holes in
//! from each end, evenly spaced and mirrored about its middle, driven from the tip face
//! into the panel (`ply` thick): the plastic is clamped, the thread is in the wood.
//! `rail_base` follows from the screw (`screw_l`) so that its tip stops `tip_min` short
//! of the panel's far face. Beside the outer rails the plate's face has a **recess**
//! for each leaf at `detent_x`, its ends 45 deg ramps, and a 45 deg lead-in at x =
//! `length` for the leaf's bump.
//!
//! **Housing:** one block `block_w` wide with a `rail_dovetail_housing` slot per rail
//! at `clearance`, `wall` between them, `skin` behind their floors, closed by
//! `end_wall` at x = `length`, its outside edges chamfered `chamfer`. Outside each
//! outer slot, past `catch_wall`, a **chamber** for a leaf opens into the face through
//! a **window** over the plate's strip: in section a trapezoid, its back (the seat)
//! longer than the window, its ends 45 deg walls, so each end of the window is a ledge
//! the leaf's end lies under. Every gap round a leaf is `leaf_clearance`.
//!
//! **Leaves:** `spring_l` long, `spring_w` wide, `spring_t` thick, an arch rising
//! `rise0` as printed, with a 45 deg bump at its apex and 45 deg chamfers at its ends.
//! Pressed into the window, the ends pass the ledges and spring out beneath them;
//! riding the plate they lie flat on the seat; at `detent_x` the bump drops into the
//! recess, still pressing by `preload`.
//!
//! **Parts:** four objects in the result compound: `{name}_rail`, `_housing`, and the
//! leaves twice, `_leaf` as printed and `_leaf_locked` as they lie in the recesses.
//!
//! **Print:** the rail plate on its mounting face; the housing standing on its end
//! wall, the slots' flanks and the chambers' walls at 45 deg or steeper; the leaves on
//! their edges.

use super::rail_dovetail::RailDovetail;
use super::rail_dovetail_housing::RailDovetailHousing;
use super::rail15_housing::body as housing_body;
use crate::primitive::{Names, Page, Primitive, check, dim, grouped, iso_dim, named, nested_checks, param};
use crate::record::{Builder, Node, Points};
use crate::{Check, Error, Named, Param};

/// 1 / sqrt(2), as the Python's `S2`.
fn s2() -> f64 {
    1.0 / 2f64.sqrt()
}
/// The leaf's arch as 6 chords, the apex the middle point.
const SEGMENTS: usize = 6;
/// The leaves' centre lines, y.
const CATCHES: [(&str, &str); 2] = [("p", "catch_y"), ("m", "-catch_y")];

fn names(pairs: &[(&str, &str)]) -> Names {
    Names(pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect())
}

/// rail_dovetail's params over this primitive's names.
fn rail_bind() -> Names {
    names(&[
        ("width", "rail_width"),
        ("length", "length"),
        ("depth", "rail_depth"),
        ("base_depth", "rail_base"),
        ("base_width", "-1"),
        ("end_taper", "lead"),
        ("printer_width_offset", "0"),
    ])
}

/// rail_dovetail_housing's params over this primitive's names: its block wide enough
/// to cover every slot's place (only its slot is used, arrayed across one block_w wide).
fn housing_bind() -> Names {
    names(&[
        ("width", "rail_width"),
        ("clearance", "clearance"),
        ("length", "length + clearance"),
        ("depth", "rail_depth"),
        ("block_width", "block_w + (rail_count - 1) * pitch"),
        ("block_depth", "block_d"),
        ("end_taper", "slot_lead"),
        ("printer_width_offset", "0"),
    ])
}

fn first() -> Vec<Param> {
    vec![
        param("rail_width", "8", "each rail's width, between the tangents to its tip radii (rail_dovetail)"),
        param("rail_count", "4", "rails side by side, each with its own slot (rebuild after changing)"),
        param("length", "31", "rail length, x: the housing's open end at x = 0, its end wall past x = length"),
    ]
}

fn fit() -> Vec<Param> {
    vec![
        param("clearance", "0.3", "every gap between the rails and the housing, normal to the faces"),
        param("leaf_clearance", "0.3", "every gap round the leaves (chamber, window, recess)"),
        param("preload", "0.3", "the leaf still pressing in the recess, locked"),
    ]
}

fn rail() -> Vec<Param> {
    vec![
        param("rail_depth", "4", "rail depth, root to tip"),
        param("lead", "0.8", "45 deg lead-ins at the rails' ends"),
        param("slot_lead", "0.9", "45 deg lead-ins at the slots' ends, a wider mouth for entry"),
        param("detent_x", "=length / 2", "the recesses and the leaves' middles, x"),
        param("recess_depth", "1", "recess depth into the plate's face beside the outer rails (the leaves' notches)"),
        param(
            "screws_per_end",
            "2",
            "screws in from each end of each rail, up its centre, mirrored about its middle (rebuild after changing)",
        ),
        param("screw_edge", "3.8", "the end screws' centres, x in from the rail's ends"),
        param("screw_l", "12", "countersunk wood screws, from the rail's tip face into the panel"),
        param("tip_min", "1", "the screw's tip short of the panel's far face, at least"),
        param("ply", "6.5", "the panel the plate is screwed to"),
        param("clear_d", "3", "the clearance hole through the rail (the screw clamps, its thread is in the panel)"),
        param("head_d", "5.6", "the countersink at the tip face, 90 deg"),
        param("head_sink", "0.3", "the head's top below the tip face, so the housing and the leaf slide over"),
        param(
            "rail_base",
            "=max(1; screw_l + head_sink - rail_depth - ply + tip_min)",
            "the plate joining the rails, root to the mounting face: thick enough that the screw stops tip_min short of the panel's far face, at least 1",
        ),
    ]
}

fn housing() -> Vec<Param> {
    vec![
        param("end_wall", "4", "the end wall closing the housing at x = length"),
        param("wall", "4.7", "housing walls between the slots"),
        param("catch_wall", "2", "housing wall between the outer slot and its leaf's chamber"),
        param("side_wall", "2", "housing wall outside each leaf's chamber"),
        param("chamfer", "1", "45 deg chamfer on the housing's outside edges"),
        param("skin", "3", "housing behind the slots' floors"),
    ]
}

fn spring() -> Vec<Param> {
    vec![
        param("spring_l", "22", "leaf length along it (flat), x"),
        param("spring_w", "4.4", "leaf width, y"),
        param("spring_t", "1", "leaf thickness, z"),
        param(
            "end_lead",
            "=spring_t / 2",
            "the 45 deg chamfer under each end: it leads the end in past the window's edge",
        ),
        param("bump_flat", "2", "the bump's flat top, x"),
    ]
}

fn derived() -> Vec<Named> {
    vec![
        named("tip_flat", "rail_width - 2", "each rail's tip face between its radii (tip radius 1)"),
        named(
            "neck_w",
            "rail_width + 2 * (1 / tan(30) - 1) - 2 * rail_depth / tan(60)",
            "each rail's root, sharp, where the screw passes",
        ),
        named("neck_wall", "(neck_w - clear_d) / 2", "rail left each side of a screw hole at the root"),
        named("pitch", "rail_width + 2 * clearance + wall", "rail to rail, y"),
        named("y0", "-(rail_count - 1) / 2 * pitch", "the first rail's centre line, y"),
        named("catch_w", "catch_wall + spring_w + 2 * leaf_clearance + side_wall", "each leaf's share of the width, y"),
        named(
            "block_w",
            "rail_count * (rail_width + 2 * clearance) + (rail_count - 1) * wall + 2 * catch_w",
            "the housing's and the plate's width, y",
        ),
        named(
            "catch_y",
            "(rail_count - 1) / 2 * pitch + rail_width / 2 + clearance + catch_wall + spring_w / 2 + leaf_clearance",
            "each leaf's centre line, +-y",
        ),
        named("face_z", "-clearance", "the housing's face over the plate, z: the windows open in it"),
        named("rise0", "recess_depth + preload", "the leaf's arch rise as printed"),
        named("chord0", "spring_l - pi * pi * rise0 * rise0 / (4 * spring_l)", "the arch's chord as printed"),
        named(
            "slot_half",
            "spring_l / 2 + end_lead + leaf_clearance * sqrt(2)",
            "the seat's ends from detent_x: the flat leaf's ends in the corners",
        ),
        named("under", "recess_depth + spring_t + leaf_clearance", "the chamber's depth below the face"),
        named("window_half", "slot_half - under", "the window, half its length"),
        named("engage", "chord0 / 2 - window_half", "how far each end lies under its ledge, as printed"),
        named("seat_z", "face_z - under", "the seat, z"),
        named("back", "-rail_depth - clearance - skin", "the housing's back, z"),
        named("block_d", "-back - clearance", "the housing's depth below its face"),
        named("bump_h", "face_z + clearance - seat_z - spring_t", "the bump's height off the leaf"),
        named("recess_floor", "bump_flat + 2 * leaf_clearance", "the recess's flat floor, x"),
        named(
            "flat_strain",
            "pi * pi * rise0 * spring_t / (2 * spring_l * spring_l) * 100",
            "the leaf's strain pressed flat, %",
        ),
        named(
            "insert_chord",
            "sqrt((slot_half + window_half - leaf_clearance) * (slot_half + window_half - leaf_clearance) + under * under)",
            "going in one end first: that end in its corner, the other passing the far window edge",
        ),
        named(
            "insert_rise",
            "sqrt(4 * spring_l * max(0; spring_l - insert_chord) / (pi * pi))",
            "the arch's rise squeezed to pass the window",
        ),
        named(
            "insert_strain",
            "pi * pi * insert_rise * spring_t / (2 * spring_l * spring_l) * 100",
            "the leaf's strain going in, %",
        ),
        named("screw_pitch", "(length - 2 * screw_edge) / (2 * screws_per_end - 1)", "screw to screw along a rail"),
        named("screw_bite", "screw_l - (rail_depth + rail_base - head_sink)", "each screw's length in the panel"),
        named("tip_short", "ply - screw_bite", "the screw's tip short of the panel's far face"),
        named("screws", "2 * screws_per_end * rail_count", "screws through the rails, all"),
        named("top", "length + clearance + end_wall", "the end wall's outer face, x"),
    ]
}

fn own_checks() -> Vec<Check> {
    vec![
        check("rail_count - 1 + 0.000001", "rail_count must be at least 1"),
        check("screws_per_end - 1 + 0.000001", "screws_per_end must be at least 1"),
        check("1.5 - flat_strain", "the leaf is over 1.5 % strain pressed flat"),
        check("3 - insert_strain", "the leaf is over 3 % strain going in"),
        check("spring_t - 0.3 - end_lead + 0.000001", "the end chamfers leave under 0.3 of leaf"),
        check("engage - 0.5 + 0.000001", "the leaf's ends are less than 0.5 under the ledges"),
        check("detent_x - slot_half - 1 - slot_lead - chamfer", "the chamber reaches the housing's open end"),
        check("length - detent_x - slot_half", "the chamber reaches the end wall"),
        check("tip_short - tip_min + 0.001", "the screws reach within tip_min of the panel's far face"),
        check("screw_bite - 4 + 0.000001", "the screws have under 4 of thread in the panel"),
        check("screw_edge - head_d / 2 - lead - 0.2 + 0.000001", "a countersink isn't 0.2 inside the rails' lead-ins"),
        check("tip_flat - head_d + 0.000001", "the countersink is wider than the rail's tip face"),
        check("neck_wall - 0.9 + 0.000001", "under 0.9 of rail each side of a screw hole at the root"),
        check("wall - 2 + 0.000001", "under 2 of housing wall between the slots"),
        check("catch_wall - 2 + 0.000001", "under 2 of housing wall beside the outer slots"),
        check("side_wall - 1.5 + 0.000001", "under 1.5 of housing wall outside the leaves"),
        check(
            "rail_base - recess_depth - preload - 0.2 - 1 + 0.000001",
            "the plate keeps under 1 below the leaves' lead-in",
        ),
        check("spring_w - 3 + 0.000001", "the leaf is under 3 wide"),
    ]
}

#[derive(Debug)]
pub struct RailCatch;

impl Primitive for RailCatch {
    fn source(&self) -> &'static str {
        include_str!("rail_catch.rs")
    }
    fn key(&self) -> &'static str {
        "rail_catch"
    }
    fn title(&self) -> &'static str {
        "Rail catch"
    }
    fn shape_on_page(&self) -> bool {
        false
    }
    fn page(&self) -> Page {
        Page {
            section_on_page: true,
            section_cutaway: Some(["detent_x", "catch_y"]),
            section_cutaway_parts: vec!["rail", "housing", "leaf as printed", "leaf locked"],
            iso_side: "-x-y below",
            iso: vec![
                iso_dim(
                    ["0", "-block_w / 2", "rail_base"],
                    ["length", "-block_w / 2", "rail_base"],
                    "-y",
                    1.0,
                    "length",
                ),
                iso_dim(
                    ["0", "y0 - rail_width / 2", "1 - rail_depth"],
                    ["0", "y0 + rail_width / 2", "1 - rail_depth"],
                    "-x",
                    2.0,
                    "rail_width",
                ),
                iso_dim(["0", "y0", "-rail_depth"], ["0", "y0 + pitch", "-rail_depth"], "-x", 3.0, "pitch"),
            ],
            part_isos: vec![("Rail", vec!["rail"], vec![], "+x-y below"), ("Housing", vec!["housing"], vec![], "")],
            views: vec![
                dim(
                    "front",
                    "u",
                    ["0", "-block_w / 2", "rail_base"],
                    &[["length", "-block_w / 2", "rail_base"]],
                    -1.0,
                    "length",
                ),
                dim(
                    "side",
                    "u",
                    ["top", "y0 - rail_width / 2", "1 - rail_depth"],
                    &[["top", "y0 + rail_width / 2", "1 - rail_depth"]],
                    2.0,
                    "rail_width",
                ),
                dim("side", "u", ["top", "y0", "-rail_depth"], &[["top", "y0 + pitch", "-rail_depth"]], 3.0, "pitch"),
            ],
            ..Default::default()
        }
    }
    fn params(&self) -> Vec<Param> {
        grouped(&[
            ("First order", &first()),
            ("Fit", &fit()),
            ("Rail", &rail()),
            ("Housing", &housing()),
            ("Leaf spring", &spring()),
        ])
    }
    fn derived(&self) -> Vec<Named> {
        derived()
    }
    fn checks(&self) -> Vec<Check> {
        let mut c = own_checks();
        c.extend(nested_checks(&RailDovetail, &rail_bind(), None).expect("rail_dovetail is bound"));
        c.extend(nested_checks(&RailDovetailHousing, &housing_bind(), None).expect("its housing is bound"));
        c
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let parts = make_parts(b, None)?;
        Ok(b.compound("", &parts))
    }
}

/// What a primitive that builds on the housing's back (strap_anchor) adds there:
/// given the cut tools, it adds its own to them (and its own for the end at x =
/// `top`, else that edge is chamfered) and gives its solids and the z of its outer face.
pub type Back = fn(&mut Builder, &mut Vec<Node>) -> (Vec<Node>, &'static str);

/// The rail, the housing (with `back` on it: see make_housing) and the leaves,
/// printed and locked.
pub fn make_parts(b: &mut Builder, back: Option<Back>) -> Result<Vec<Node>, Error> {
    let rail = make_rail(b)?;
    let leaf = make_leaf(b, "leaf", "rise0");
    let locked = make_leaf(b, "leaf_locked", "recess_depth");
    let slots = make_slots(b)?;
    let housing = make_housing(b, slots, back);
    Ok(vec![rail, housing, leaf, locked])
}

/// (x, z) points as the "zx" plane wants them, (z, x).
pub fn zx(pts: Vec<(String, String)>) -> Points {
    pts.into_iter().map(|(x, z)| vec![z, x]).collect()
}

pub fn xz(x: impl Into<String>, z: impl Into<String>) -> (String, String) {
    (x.into(), z.into())
}

/// Rail i's centre line, y: the rails centred on y = 0, `pitch` apart.
fn rail_y(i: &str) -> String {
    format!("(({i}) - (rail_count - 1) / 2) * pitch")
}

/// A 45 deg chamfer `size` on the edge at `corner`, [(axis, sign, coord)]: everything
/// beyond the plane through the points `size` in from it.
pub fn chamfer(b: &mut Builder, suffix: &str, corner: &[(&str, i32, &str)], size: &str) -> Node {
    let mut n = [0.0; 3];
    let mut terms = vec![];
    for &(axis, sign, coord) in corner {
        n["xyz".find(axis).expect("an axis")] = f64::from(sign) * s2();
        terms.push(format!("{}({coord})", if sign > 0 { "+" } else { "-" }));
    }
    b.beyond(suffix, n, format!("({} - {size}) * {:.10}", terms.join(" "), s2()), "300")
}

/// The rails on one plate, with their screw holes and the leaves' recesses.
fn make_rail(b: &mut Builder) -> Result<Node, Error> {
    let rail = b.part(&RailDovetail, "rail_body", Some(&rail_bind()))?;
    let rails = b.array("rail_bodies", rail, "y", "rail_count", rail_y("0"), "pitch");
    let plate = b.box_("rail_plate", ("0", "length"), ("-block_w / 2", "block_w / 2"), ("0", "rail_base"));
    let (r, w) = ("recess_floor / 2", "spring_w / 2 + leaf_clearance");
    let mut tools = vec![];
    for (s, y) in CATCHES {
        // each leaf's recess in the plate's face, and a 45 deg lead-in at its x = length end
        let span = (format!("{y} - ({w})"), format!("{y} + {w}"));
        let recess = zx(vec![
            xz(format!("detent_x - {r} - recess_depth - 1"), "-1"),
            xz(format!("detent_x + {r} + recess_depth + 1"), "-1"),
            xz(format!("detent_x + {r}"), "recess_depth"),
            xz(format!("detent_x - {r}"), "recess_depth"),
        ]);
        tools.push(b.prism(&format!("recess_{s}"), &recess, "zx", span.clone()));
        let lead = "recess_depth + preload + 0.2"; // deeper than the leaf's bump stands out, free
        let pts = zx(vec![
            xz(format!("length - ({lead})"), "-0.01"),
            xz("length + 1", "-0.01"),
            xz("length + 1", format!("{lead} + 1")),
        ]);
        tools.push(b.prism(&format!("plate_lead_{s}"), &pts, "zx", span));
    }
    // one screw's hole, from the tip face (z = -rail_depth) through to the mounting face, gridded
    // screws_per_end along each rail from each end, and across the rails
    for (end, x, step) in [("a", "screw_edge", "screw_pitch"), ("b", "length - screw_edge", "-screw_pitch")] {
        let hole =
            b.cylinder(&format!("hole_{end}"), "z", (x, "0"), "clear_d / 2", ("-rail_depth - 1", "rail_base + 1"));
        let sink = b.cylinder(
            &format!("sink_{end}"),
            "z",
            (x, "0"),
            "head_d / 2",
            ("-rail_depth - 1", "-rail_depth + head_sink"),
        );
        let csk = b.cone(
            &format!("csk_{end}"),
            "z",
            (x, "0"),
            "head_d / 2",
            "clear_d / 2",
            ("-rail_depth + head_sink", "-rail_depth + head_sink + (head_d - clear_d) / 2"),
        );
        let screw = b.fuse(&format!("screw_{end}"), &[hole, sink, csk]);
        let first = rail_y("0");
        tools.push(b.grid(
            &format!("screws_{end}"),
            screw,
            &[("x", "screws_per_end", "0", step), ("y", "rail_count", first.as_str(), "pitch")],
        ));
    }
    let body = b.fuse("rail_rails", &[rails, plate]);
    Ok(b.cut("rail", body, &tools))
}

/// The leaf's profile in (x, z) at arch rise `rise` (an expression), its chord
/// following from its length; clockwise from the bottom-left chamfer.
fn leaf_outline(rise: &str) -> Vec<(String, String)> {
    let n = SEGMENTS;
    let chord = format!("(spring_l - pi * pi * ({rise}) * ({rise}) / (4 * spring_l))");
    let xs: Vec<String> = (0..=n).map(|i| format!("detent_x + {chord} * ({i} / {n} - 0.5)")).collect();
    let zs: Vec<String> = (0..=n).map(|i| format!("seat_z + ({rise}) * sin(180 * {i} / {n})")).collect();
    let (t, e, f, h) = ("spring_t", "end_lead", "bump_flat / 2", "bump_h");
    let top = format!("seat_z + ({rise}) + {t}");
    let mut pts = vec![xz(format!("{} + {e}", xs[0]), zs[0].clone())];
    pts.extend((1..n).map(|i| xz(xs[i].clone(), zs[i].clone())));
    pts.extend([
        xz(format!("{} - {e}", xs[n]), zs[n].clone()),
        xz(xs[n].clone(), format!("{} + {e}", zs[n])),
        xz(format!("{} - ({t} - {e})", xs[n]), format!("{} + {t}", zs[n])),
    ]);
    pts.extend((n / 2 + 1..n).rev().map(|i| xz(xs[i].clone(), format!("{} + {t}", zs[i]))));
    pts.extend([
        xz(format!("detent_x + {f} + {h}"), top.clone()),
        xz(format!("detent_x + {f}"), format!("{top} + {h}")),
        xz(format!("detent_x - {f}"), format!("{top} + {h}")),
        xz(format!("detent_x - {f} - {h}"), top),
    ]);
    pts.extend((1..n / 2).rev().map(|i| xz(xs[i].clone(), format!("{} + {t}", zs[i]))));
    pts.extend([
        xz(format!("{} + ({t} - {e})", xs[0]), format!("{} + {t}", zs[0])),
        xz(xs[0].clone(), format!("{} + {e}", zs[0])),
    ]);
    pts
}

/// Both leaves, at arch rise `rise` (an expression), as one object.
fn make_leaf(b: &mut Builder, suffix: &str, rise: &str) -> Node {
    let leaves: Vec<Node> = CATCHES
        .iter()
        .map(|(s, y)| {
            let span = (format!("{y} - spring_w / 2"), format!("{y} + spring_w / 2"));
            b.prism(&format!("{suffix}_{s}"), &zx(leaf_outline(rise)), "zx", span)
        })
        .collect();
    b.fuse(suffix, &leaves)
}

/// A rail_dovetail_housing's slot, as a cut tool, arrayed across y: one per rail.
fn make_slots(b: &mut Builder) -> Result<Node, Error> {
    let (_block, slot) = b.part_with(&RailDovetailHousing, "housing_slot", &housing_bind(), housing_body)?;
    Ok(b.array("housing_slots", slot, "y", "rail_count", rail_y("0"), "pitch"))
}

/// One block `block_w` wide, as a rail_dovetail_housing's block is, with the `slots`
/// cut in it, and `back` on its back (see `Back`).
fn make_housing(b: &mut Builder, slots: Node, back: Option<Back>) -> Node {
    let kind = if back.is_none() { "plain" } else { "back" };
    let block = b.box_(
        &format!("housing_block_{kind}"),
        ("0", "length + clearance"),
        ("-block_w / 2", "block_w / 2"),
        ("-clearance - block_d", "-clearance"),
    );
    let xe = "length + clearance + end_wall";
    let wall =
        b.box_("housing_end_wall", ("length + clearance", xe), ("-block_w / 2", "block_w / 2"), ("back", "-clearance"));
    let w = "spring_w / 2 + leaf_clearance";
    // each chamber a trapezoid: the seat the leaf's length, then straight 45 deg walls to the window's edges
    // (and on 1 past the face); printed standing on its end wall, both 45 deg
    let shape = || {
        zx(vec![
            xz("detent_x - slot_half", "seat_z"),
            xz("detent_x + slot_half", "seat_z"),
            xz("detent_x + window_half - 1", "face_z + 1"),
            xz("detent_x - window_half + 1", "face_z + 1"),
        ])
    };
    let mut tools: Vec<Node> = CATCHES
        .iter()
        .map(|(s, y)| b.prism(&format!("chamber_{s}"), &shape(), "zx", (format!("{y} - ({w})"), format!("{y} + {w}"))))
        .collect();
    let slotted = b.cut(&format!("housing_slotted_{kind}"), block, &[slots]);
    let mut body = vec![slotted, wall];
    let mut outer = "back";
    if let Some(back) = back {
        let (more, z) = back(b, &mut tools);
        body.extend(more);
        outer = z;
    }
    let z_face = ("z", 1, "-clearance");
    let z_back = ("z", -1, outer);
    let (x_open, x_end) = (("x", -1, "0"), ("x", 1, xe));
    for (side, sign, y) in [("p", 1, "block_w / 2"), ("m", -1, "-block_w / 2")] {
        let y = ("y", sign, y);
        for (name, corner) in [
            (format!("back_{side}"), [y, z_back]),
            (format!("face_{side}"), [y, z_face]),
            (format!("open_{side}"), [x_open, y]),
            (format!("end_{side}"), [x_end, y]),
        ] {
            tools.push(chamfer(b, &format!("ch_{name}"), &corner, "chamfer"));
        }
    }
    for (name, corner) in [("open_back", [x_open, z_back]), ("end_face", [x_end, z_face])] {
        tools.push(chamfer(b, &format!("ch_{name}"), &corner, "chamfer"));
    }
    if back.is_none() {
        tools.push(chamfer(b, "ch_end_back", &[x_end, z_back], "chamfer"));
    }
    let fused = b.fuse("housing_body", &body);
    b.cut("housing", fused, &tools)
}
