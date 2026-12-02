//! A rotary latch for a box lid: a hex knob on the body reaches over the lid joint and
//! turns over an arc of 15 mm rail on the lid. Two plates `plate_w` wide screw to the
//! case, one either side of the joint; the knob is `knob_af` across the flats and
//! stands `knob_len` off the case. Five parts, each its own object in the result
//! compound (`{name}_base`, `_knob`, `_cap`, `_lid`, `_bridge`).
//!
//! **Frame:** the case surface is z = 0, the knob's axis is z (out of the case), y is
//! up towards the lid and x across; the pin's axis is the origin, the joint at y =
//! `joint_y`.
//!
//! **Base** (on the body): a plate `plate_w` wide and `plate_t` thick from `plate_bot`
//! up to the gap at the joint, four countersunk M3 at x = ±`screw_x`, the pin (as big
//! as fits: `wall_in` of knob between its bore and the groove, with a 45 deg root and a
//! pilot hole for the cap screw) and two V ribs the knob's flat back runs on, cut off
//! at the plate's edge. Both plates' outer edges (all but those at the joint) are
//! chamfered at 45 deg from `plate_edge` up to the face.
//!
//! **Knob:** one piece, a hexagon `knob_af` across the flats, its corners rounded to
//! `knob_corner_r` and its edges round to the touch: the back edge a quarter round
//! `knob_back_r`, the front edge a round `knob_front_r` up to 45 deg and a 45 deg
//! chamfer from there to the face. The rounds are a ruled loft through rounded hexagons
//! inset along the round, every 15 deg. Its back carries the `rail15_housing` slot at
//! `clearance`, revolved all round about the pin at radius `rail_r`, with one notch
//! through the slot's outer wall at 12 o'clock, `notch_x` either side, where the rail
//! drops in. The slot is concentric with the pin all round, so the knob locks turned
//! `turn` either way.
//!
//! **Cap:** a disc `cap_d` across and `cap_t` thick in the knob's counterbore,
//! countersunk for an M3 into the pin's pilot hole: it holds the knob on the pin.
//!
//! **Lid** (on the box lid): a plate `plate_w` wide, `lid_h` high and `plate_t` thick
//! like the base's, with four countersunk M3 lined up with the base's and the outer V
//! rib (`ring_r2`) where it crosses the plate, so the knob runs on it too. It carries
//! the `rail15` profile revolved over `rail_span` at radius `rail_r`, standing on its
//! support (the rail's root is level with the ribs' tips less `clearance`), cut off at
//! the plate's lower edge. Rail and rib are concentric with the pin. The fixed
//! parameters are the rail's (`rail15`).
//!
//! **Bridge:** a print aid, one layer (`bridge_t`) across the gap between the plates
//! and `bridge_lap` under each, so the two plates print as one piece in their mounted
//! places. Screw both on, then cut it along the joint.
//!
//! **Print:** the plates back face down, joined by the bridge. The knob front face
//! down: the slot's flanks lean 30 deg and the front edge's chamfer is 45 deg, so it
//! needs no supports. The cap flat.

use super::rail15::{fixed, left, rail_points, right, shape};
use crate::primitive::{Page, Primitive, check, dim, grouped, iso_dim, named, param};
use crate::record::{Builder, Node, Points};
use crate::{Check, Error, Named, Param};

fn latch() -> Vec<Param> {
    vec![
        param("knob_af", "56", "knob, a hexagon: across the flats (a flat at 12 o'clock, open)"),
        param("knob_len", "11", "the plate's face to the knob's front face, z"),
        param("knob_corner_r", "4", "knob: its six corners rounded to this, seen from the front"),
        param(
            "knob_front_r",
            "2",
            "knob: the front edge's round, up to 45 deg, then a 45 deg chamfer (prints on the bed)",
        ),
        param("knob_back_r", "1", "knob: the back edge's round, a full quarter"),
        param("rail_r", "15", "the rail's centre line, radius about the pin"),
        param("rail_span", "60", "the rail's arc, centred at 12 o'clock, deg"),
        param("turn", "90", "knob turn from open to locked, either way, deg"),
        param("joint_y", "7.35", "axis to the lid joint: the middle of the gap between the plates"),
        param("clearance", "0.2", "every gap between parts, normal to the faces"),
    ]
}

fn base() -> Vec<Param> {
    vec![
        param("plate_t", "3", "both plates' thickness, z"),
        param("plate_w", "84", "both plates' width, x"),
        param("plate_edge", "0.5", "both plates: the square edge left under the 45 deg chamfer on their outer edges"),
        param("plate_bot", "-28", "base plate's lower edge, y"),
        param("screw_x", "36", "axis to every screw, x (both plates: the screws line up)"),
        param("screw_y1", "0", "base plate's upper screws, y"),
        param("screw_y2", "-20", "base plate's lower screws, y"),
        param("screw_d", "3.4", "M3 clearance hole"),
        param("head_d", "6", "M3 countersink diameter at the face"),
        param("root_r", "1", "pin root, 45 deg"),
        param("wall_in", "1.5", "knob wall between bore and groove: sets the pin, as big as fits"),
        param("pilot_d", "2.5", "pilot hole in the pin for the M3 cap screw"),
        param("pilot_l", "6", "pilot hole depth"),
        param("ring_r1", "7", "inner V rib's tip radius"),
        param("ring_r2", "23.5", "outer V rib's tip radius (outside the groove; on both plates)"),
        param("ring_h", "1", "V rib height (45 deg flanks)"),
        param("tip_w", "0.2", "V rib tip's flat"),
        param("cap_d", "15", "cap diameter"),
        param("cap_t", "2", "cap thickness"),
    ]
}

fn rail() -> Vec<Param> {
    vec![
        param("depth", "4", "rail15 depth, root to tip"),
        param("base_depth", "1", "rail15 support under the root, down into the lid plate"),
    ]
}

fn lid() -> Vec<Param> {
    vec![
        param("lid_h", "25", "lid plate height, y, up from its lower edge"),
        param("lid_screw_in", "6", "lid plate's screws, in from its lower and upper edges, y"),
    ]
}

fn print() -> Vec<Param> {
    vec![
        param("bridge_t", "0.2", "alignment bridge: one layer"),
        param("bridge_lap", "1", "alignment bridge: how far it runs under each plate"),
    ]
}

#[derive(Debug)]
pub struct RotaryLatch;

impl Primitive for RotaryLatch {
    fn source(&self) -> &'static str {
        include_str!("rotary_latch.rs")
    }
    fn key(&self) -> &'static str {
        "rotary_latch"
    }
    fn title(&self) -> &'static str {
        "Rotary latch"
    }
    fn shape_on_page(&self) -> bool {
        false
    }
    fn page(&self) -> Page {
        Page {
            section_on_page: true,
            // Cut away right of the axis and in front of the rail's outside: the
            // knob on its pin, the rail in its slot and the cap.
            section_cutaway: Some(["0", "rail_r + width"]),
            section_cutaway_parts: vec!["base", "knob", "cap", "lid", "bridge"],
            page_hidden: vec!["printer_width_offset", "t_tip", "t_root", "tip_hw", "root_hw", "width_check"],
            iso: vec![
                iso_dim(["-plate_w / 2", "plate_bot", "0"], ["plate_w / 2", "plate_bot", "0"], "-y", 1.0, "plate_w"),
                iso_dim(
                    ["plate_w / 2", "plate_bot", "0"],
                    ["plate_w / 2", "plate_bot", "plate_t"],
                    "+x",
                    1.0,
                    "plate_t",
                ),
                iso_dim(["knob_rc", "0", "plate_t"], ["knob_rc", "0", "z_front"], "+x", 2.0, "knob_len"),
            ],
            // The two plates alone, as they screw on and print: the ribs, the
            // pin and the rail, which the knob hides.
            part_isos: vec![(
                "Base and lid plates",
                vec!["base", "lid"],
                vec![
                    iso_dim(
                        ["-plate_w / 2", "plate_bot", "0"],
                        ["plate_w / 2", "plate_bot", "0"],
                        "-y",
                        1.0,
                        "plate_w",
                    ),
                    iso_dim(
                        ["plate_w / 2", "lid_bot", "0"],
                        ["plate_w / 2", "lid_bot + lid_h", "0"],
                        "+x",
                        1.0,
                        "lid_h",
                    ),
                ],
                "",
            )],
            views: vec![
                // The plates and the knob, from above.
                dim(
                    "top",
                    "u",
                    ["-plate_w / 2", "plate_bot", "0"],
                    &[["plate_w / 2", "plate_bot", "0"]],
                    2.0,
                    "plate_w",
                ),
                dim("top", "u", ["0", "plate_bot", "0"], &[["screw_x", "screw_y2", "0"]], 1.0, "screw_x"),
                dim("top", "v", ["plate_w / 2", "plate_bot", "0"], &[["plate_w / 2", "0", "0"]], -2.0, "plate_bot"),
                dim(
                    "top",
                    "v",
                    ["plate_w / 2", "lid_bot", "0"],
                    &[["plate_w / 2", "lid_bot + lid_h", "0"]],
                    -2.0,
                    "lid_h",
                ),
                dim("top", "v", ["plate_w / 2", "0", "0"], &[["plate_w / 2", "joint_y", "0"]], -3.0, "joint_y"),
                dim(
                    "top",
                    "v",
                    ["knob_af / 2 * tan(30)", "-knob_af / 2", "z_front"],
                    &[["knob_af / 2 * tan(30)", "knob_af / 2", "z_front"]],
                    -1.0,
                    "knob_af",
                ),
                // The rail, hidden under the knob: its radius and its arc.
                dim(
                    "top",
                    "a",
                    ["0", "0", "z_front"],
                    &[["rail_r * sin(rail_span / 2)", "rail_r * cos(rail_span / 2)", "z_front"]],
                    -1.0,
                    "rail_r",
                ),
                dim(
                    "top",
                    "angle",
                    ["0", "0", "z_front"],
                    &[
                        ["-rail_r * sin(rail_span / 2)", "rail_r * cos(rail_span / 2)", "z_front"],
                        ["rail_r * sin(rail_span / 2)", "rail_r * cos(rail_span / 2)", "z_front"],
                    ],
                    2.0,
                    "rail_span",
                ),
                // Heights, from the front.
                dim(
                    "front",
                    "v",
                    ["-plate_w / 2", "plate_bot", "0"],
                    &[["-plate_w / 2", "plate_bot", "plate_t"]],
                    1.0,
                    "plate_t",
                ),
                dim("front", "v", ["knob_rc", "0", "plate_t"], &[["knob_rc", "0", "z_front"]], -1.0, "knob_len"),
            ],
            ..Default::default()
        }
    }
    fn params(&self) -> Vec<Param> {
        grouped(&[
            ("Latch", &latch()),
            ("Base and knob", &base()),
            ("Rail", &rail()),
            ("Lid plate", &lid()),
            ("Print", &print()),
        ])
    }
    fn fixed(&self) -> Vec<Named> {
        fixed()
    }
    fn derived(&self) -> Vec<Named> {
        let mut d = vec![named("printer_width_offset", "0", "rail15: no offset (its print measured 14.95)")];
        d.extend(shape());
        d.extend([
            named("base_hw", "root_hw + t_root", "rail15: support half-width"),
            named(
                "pin_d",
                "2 * (rail_r - width / 2 - clearance - wall_in - clearance)",
                "pin diameter: the largest leaving wall_in between bore and slot",
            ),
            named("knob_rc", "knob_af / 2 / cos(30)", "knob's corners, radius (its sweep)"),
            named("gap_r", "clearance * sqrt(2)", "radial gap that is clearance normal to a 45 deg face"),
            named("z_body", "plate_t + ring_h", "the knob's back face"),
            named("z_front", "plate_t + knob_len", "the knob's front face"),
            named("z_pin_top", "z_front - cap_t", "the pin's end"),
            named("z_shoulder", "z_pin_top - clearance * (sqrt(2) - 1)", "counterbore floor at its wall"),
            named("bore_r", "pin_d / 2 + clearance", "knob bore radius"),
            named("cap_wall", "cap_d / 2 - bore_r", "cap overlap on the counterbore's floor"),
            named("grow", "clearance / tan(angle / 2)", "slot: how far clearance moves the sharp corners"),
            named("floor_hw", "tip_hw + grow", "slot floor half-width, sharp"),
            named("mouth_hw", "root_hw + grow", "slot mouth half-width, sharp"),
            named("root_z", "z_body - clearance", "rail root: the lid plate's face"),
            named("z_floor", "root_z + depth + clearance", "slot floor"),
            named("groove_in", "rail_r - width / 2 - clearance", "slot's inner wall at its widest"),
            named("groove_out", "rail_r + width / 2 + clearance", "slot's outer wall at its widest"),
            named("mouth_in", "rail_r - mouth_hw", "slot mouth, inner edge"),
            named("mouth_out", "rail_r + mouth_hw", "slot mouth, outer edge (the lip)"),
            named("notch_x", "(rail_r + width / 2) * sin(rail_span / 2) + clearance", "notch half-width"),
            named("notch_a", "asin(notch_x / mouth_out) / 1deg", "notch edge's angle from 12 o'clock at the lip"),
            named("margin", "turn - notch_a - rail_span / 2", "locked: the rail's end past the notch's edge, deg"),
            named("base_top", "joint_y - clearance", "base plate's upper edge"),
            named("lid_bot", "joint_y + clearance", "lid plate's lower edge"),
            named("rail_low", "(rail_r - base_hw) * cos(rail_span / 2)", "the rail root's lowest point"),
        ]);
        d
    }
    fn checks(&self) -> Vec<Check> {
        vec![
            check("knob_af / 2 - 0.3 - ring_r2 - tip_w / 2", "the outer rib isn't under the knob"),
            check("ring_r2 - tip_w / 2 - mouth_out - 0.3", "the outer rib isn't outside the slot"),
            check("mouth_in - 0.3 - ring_r1 - tip_w / 2", "the inner rib isn't inside the slot"),
            check("ring_r1 - tip_w / 2 - pin_d / 2 - gap_r - 0.5", "the inner rib doesn't clear the bore"),
            check("cap_wall - 1.5 + 0.000001", "the cap overlaps the floor by less than 1.5"),
            check("z_pin_top - plate_t - pilot_l", "the pilot hole reaches the plate"),
            check("wall_in", "wall_in must be positive"),
            check("knob_af / 2 - groove_out - 2.5 + 0.000001", "less than 2.5 of wall outside the slot"),
            check("z_front - z_floor - 2 + 0.000001", "less than 2 of knob in front of the slot"),
            check("rail_low - lid_bot + 0.000001", "the rail's root reaches below the lid plate"),
            check(
                "base_top - pin_d / 2 - root_r - 0.5 + 0.000001",
                "the base plate doesn't reach 0.5 past the pin's root",
            ),
            check("margin - 3 + 0.000001", "locked, the rail isn't 3 deg past the notch"),
            check("screw_x - head_d / 2 - knob_rc", "the screw heads are under the knob's corners"),
            check(
                "-plate_bot - ring_r2 - tip_w / 2 - ring_h - 0.5 + 0.000001",
                "the base plate doesn't carry the outer rib",
            ),
            check("screw_y2 - head_d / 2 - plate_bot", "the lower base screws are off the plate"),
            check("base_top - screw_y1 - head_d / 2", "the upper base screws are off the plate"),
            check(
                "lid_bot + lid_h - ring_r2 - tip_w / 2 - ring_h - 0.5 + 0.000001",
                "the lid plate doesn't carry the outer rib",
            ),
            check("base_depth - (root_z - plate_t)", "the rail's support doesn't reach the lid plate"),
            check("lid_h - 2 * lid_screw_in - head_d", "the lid plate's screws overlap"),
            check("lid_screw_in - head_d / 2", "the lid plate's screws are off its edge"),
            check("knob_front_r", "knob_front_r must be positive"),
            check("knob_back_r", "knob_back_r must be positive"),
            check("knob_corner_r - knob_front_r", "knob_corner_r must be more than knob_front_r"),
            check("knob_corner_r - knob_back_r", "knob_corner_r must be more than knob_back_r"),
            check("z_front - z_floor - knob_front_r", "the front round reaches the slot's floor"),
            check("plate_edge + 0.000001", "plate_edge can't be negative"),
            check("plate_t - plate_edge", "plate_edge must be less than plate_t"),
            check(
                "plate_w / 2 - (plate_t - plate_edge) - screw_x - head_d / 2 - 0.5 + 0.000001",
                "the side chamfers come within 0.5 of the screw heads",
            ),
            check(
                "screw_y2 - head_d / 2 - plate_bot - (plate_t - plate_edge) - 0.5 + 0.000001",
                "the base plate's lower chamfer comes within 0.5 of its screw heads",
            ),
            check(
                "lid_screw_in - head_d / 2 - (plate_t - plate_edge) - 0.5 + 0.000001",
                "the lid plate's upper chamfer comes within 0.5 of its screw heads",
            ),
            check(
                "-plate_bot + plate_edge - z_body - ring_r2 - tip_w / 2 - 0.3",
                "the base plate's lower chamfer comes within 0.3 of the outer rib",
            ),
            check(
                "lid_bot + lid_h + plate_edge - z_body - ring_r2 - tip_w / 2 - 0.3",
                "the lid plate's upper chamfer comes within 0.3 of the outer rib",
            ),
            check("bridge_t", "bridge_t must be positive"),
        ]
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let parts = [make_base(b), make_knob(b), make_cap(b), make_lid(b), make_bridge(b)];
        Ok(b.compound("", &parts))
    }
}

/// An M3 clearance hole along z through a part whose face is at `top`,
/// countersunk at that face.
fn countersunk(b: &mut Builder, suffix: &str, top: &str, x: &str, y: &str) -> [Node; 2] {
    let sink = format!("({top}) - (head_d - screw_d) / 2");
    let up = format!("({top}) + 1");
    let shank = b.cylinder(&format!("{suffix}_shank"), "z", (x, y), "screw_d / 2", ("-1", up.as_str()));
    let cone = b.cone(&format!("{suffix}_sink"), "z", (x, y), "screw_d / 2", "head_d / 2 + 1", (sink, up));
    [shank, cone]
}

/// Cut tools for a plate's 45 deg chamfers: its two sides and its far edge (at y =
/// `far_y`, `sign` 1 above the joint, -1 below), each from `plate_edge` up to the face.
fn edge_chamfers(b: &mut Builder, suffix: &str, far_y: &str, sign: i32) -> [Node; 3] {
    let k = 0.5f64.sqrt();
    let side = format!("(plate_w / 2 + plate_edge) * {k}");
    let sf = f64::from(sign);
    [
        b.beyond(&format!("{suffix}_chamfer_r"), [k, 0.0, k], &side, "500"),
        b.beyond(&format!("{suffix}_chamfer_l"), [-k, 0.0, k], &side, "500"),
        b.beyond(
            &format!("{suffix}_chamfer_far"),
            [0.0, sf * k, k],
            format!("({sign} * ({far_y}) + plate_edge) * {k}"),
            "500",
        ),
    ]
}

/// A rib of V section, its tip (`tip_w` flat) at radius `r` on z_body; 45
/// deg flanks down into the plate.
fn v_rib(b: &mut Builder, suffix: &str, r: &str) -> Node {
    let span = ("plate_t - 0.01", "z_body");
    let out = b.cone(
        &format!("{suffix}_out"),
        "z",
        ("0", "0"),
        format!("{r} + tip_w / 2 + ring_h + 0.01"),
        format!("{r} + tip_w / 2"),
        span,
    );
    let inner = b.cone(
        &format!("{suffix}_in"),
        "z",
        ("0", "0"),
        format!("{r} - tip_w / 2 - ring_h - 0.01"),
        format!("{r} - tip_w / 2"),
        span,
    );
    b.cut(suffix, out, &[inner])
}

/// rail15 (y, z[, radius]) points, root at z = 0 and tip at -depth, to (r,
/// z) about the pin: y along the radius from rail_r, the tip out of the case.
fn to_rz(pts: Points) -> Points {
    pts.into_iter()
        .map(|p| {
            let mut q = vec![format!("rail_r + ({})", p[0]), format!("root_z - ({})", p[1])];
            q.extend(p[2..].iter().cloned());
            q
        })
        .collect()
}

/// The rail15_housing slot at `clearance` (end_taper 0): the rail grown by
/// the clearance normal to every face, the floor radius concentric, the lip
/// sharp from a clearance of 0.2 up; reaching 1 past the mouth.
fn slot_points() -> Points {
    let lip_end = "mouth_hw + t_root + 1";
    let lip = "root_radius - clearance";
    let (fz, fr) = ("-depth - clearance", "tip_radius + clearance");
    let s = |v: &str| v.to_string();
    to_rz(vec![
        vec![left("floor_hw"), s(fz), s(fr)],
        vec![right("floor_hw"), s(fz), s(fr)],
        vec![right("mouth_hw"), s("-clearance"), s(lip)],
        vec![right(lip_end), s("-clearance")],
        vec![right(lip_end), s("-clearance + 1")],
        vec![left(lip_end), s("-clearance + 1")],
        vec![left(lip_end), s("-clearance")],
        vec![left("mouth_hw"), s("-clearance"), s(lip)],
    ])
}

fn make_base(b: &mut Builder) -> Node {
    let plate = b.box_("base_plate", ("-plate_w / 2", "plate_w / 2"), ("plate_bot", "base_top"), ("0", "plate_t"));
    let shaft = b.cylinder("base_pin_shaft", "z", ("0", "0"), "pin_d / 2", ("plate_t - 0.5", "z_pin_top"));
    let root = b.cone(
        "base_pin_root",
        "z",
        ("0", "0"),
        "pin_d / 2 + root_r + 0.5",
        "pin_d / 2",
        ("plate_t - 0.5", "plate_t + root_r"),
    );
    let pin_body = b.fuse("base_pin_body", &[shaft, root]);
    let pilot = b.cylinder("base_pilot", "z", ("0", "0"), "pilot_d / 2", ("z_pin_top - pilot_l", "z_pin_top + 1"));
    let pin = b.cut("base_pin", pin_body, &[pilot]);
    let rib1 = v_rib(b, "base_rib1", "ring_r1");
    let rib2 = v_rib(b, "base_rib2", "ring_r2");
    let rings = b.fuse("base_rib_rings", &[rib1, rib2]);
    let clip = b.box_("base_rib_clip", ("-plate_w", "plate_w"), ("plate_bot", "base_top"), ("0", "z_body + 1"));
    let ribs = b.common("base_ribs", &[rings, clip]);
    let mut holes = vec![];
    for (i, (sx, y)) in
        [("-", "screw_y1"), ("", "screw_y1"), ("-", "screw_y2"), ("", "screw_y2")].into_iter().enumerate()
    {
        holes.extend(countersunk(b, &format!("base_hole{i}"), "plate_t", &format!("{sx}screw_x"), y));
    }
    let body = b.fuse("base_body", &[plate, pin, ribs]);
    holes.extend(edge_chamfers(b, "base", "plate_bot", -1));
    b.cut("base", body, &holes)
}

/// The knob's outline inset by `d`: a hexagon `d` in from knob_af on every flat,
/// corners on +-x (a flat at 12 o'clock), rounded concentrically.
fn knob_outline(d: &str) -> Points {
    let a = format!("(knob_af / 2 - ({d}))");
    let (c, r) = (format!("{a} / cos(30)"), format!("knob_corner_r - ({d})"));
    vec![
        vec![c.clone(), "0".into(), r.clone()],
        vec![format!("{c} / 2"), a.clone(), r.clone()],
        vec![format!("-{c} / 2"), a.clone(), r.clone()],
        vec![format!("-{c}"), "0".into(), r.clone()],
        vec![format!("-{c} / 2"), format!("-{a}"), r.clone()],
        vec![format!("{c} / 2"), format!("-{a}"), r],
    ]
}

fn make_knob(b: &mut Builder) -> Node {
    // Back to front: the back round (a quarter, every 15 deg), the sides,
    // the front round to 45 deg and its 45 deg chamfer to the face.
    let mut sections: Vec<(Points, String)> = (0..=6)
        .map(|k| 90 - 15 * k)
        .map(|t| {
            (knob_outline(&format!("knob_back_r * (1 - cos({t}))")), format!("z_body + knob_back_r * (1 - sin({t}))"))
        })
        .collect();
    sections.extend((0..=3).map(|k| 15 * k).map(|t| {
        (knob_outline(&format!("knob_front_r * (1 - cos({t}))")), format!("z_front - knob_front_r * (1 - sin({t}))"))
    }));
    sections.push((knob_outline("knob_front_r * (2 - sqrt(2))"), "z_front".into()));
    let hexagon = b.loft("knob_body", &sections, "xy");
    let centre = ("0", "0");
    let mut cuts = vec![
        b.cylinder("knob_bore", "z", centre, "bore_r", ("plate_t - 1", "z_front + 1")),
        b.cone(
            "knob_bore_chamfer",
            "z",
            centre,
            "pin_d / 2 + root_r + gap_r + 1",
            "pin_d / 2 + gap_r",
            ("plate_t - 1", "plate_t + root_r"),
        ),
        b.cylinder("knob_counterbore", "z", centre, "cap_d / 2 + clearance", ("z_shoulder", "z_front + 1")),
        b.cone(
            "knob_counterbore_floor",
            "z",
            centre,
            "bore_r - 0.5",
            "cap_d / 2 + clearance",
            ("z_shoulder - (cap_d / 2 + clearance - bore_r) - 0.5", "z_shoulder"),
        ),
        b.revolve("knob_slot", &slot_points(), ("0", "360")),
    ];
    let big = "knob_rc + 2";
    // Notch: the band the rail drops through, keeping the slot's inner side
    // (the rail only ever moves towards the axis).
    let notch = b.box_("knob_notch_box", ("-notch_x", "notch_x"), ("0", big), ("z_body - 1", "z_floor"));
    let keep = b.cylinder("knob_notch_keep", "z", centre, "mouth_in", ("z_body - 2", "z_floor + 2"));
    cuts.push(b.cut("knob_notch", notch, &[keep]));
    b.cut("knob", hexagon, &cuts)
}

fn make_cap(b: &mut Builder) -> Node {
    let disc = b.cylinder("cap_disc", "z", ("0", "0"), "cap_d / 2", ("z_pin_top", "z_front"));
    let hole = countersunk(b, "cap_hole", "z_front", "0", "0");
    b.cut("cap", disc, &hole)
}

/// The lid plate, its rail and its outer rib, concentric with the pin.
fn make_lid(b: &mut Builder) -> Node {
    let arc = b.revolve(
        "lid_rail_arc",
        &to_rz(rail_points("base_hw + 1", "0")),
        ("90 - rail_span / 2", "90 + rail_span / 2"),
    );
    let clip = b.box_("lid_rail_clip", ("-knob_af", "knob_af"), ("-knob_af", "lid_bot"), ("-1", "root_z"));
    let rail = b.cut("lid_rail", arc, &[clip]);
    let plate = b.box_("lid_plate", ("-plate_w / 2", "plate_w / 2"), ("lid_bot", "lid_bot + lid_h"), ("0", "plate_t"));
    let rib2 = v_rib(b, "lid_rib2", "ring_r2");
    let clip = b.box_("lid_rib_clip", ("-plate_w", "plate_w"), ("lid_bot", "lid_bot + lid_h"), ("0", "z_body + 1"));
    let rib = b.common("lid_rib", &[rib2, clip]);
    let mut holes = vec![];
    let rows = [
        ("-", "lid_bot + lid_screw_in"),
        ("", "lid_bot + lid_screw_in"),
        ("-", "lid_bot + lid_h - lid_screw_in"),
        ("", "lid_bot + lid_h - lid_screw_in"),
    ];
    for (i, (sx, y)) in rows.into_iter().enumerate() {
        holes.extend(countersunk(b, &format!("lid_hole{i}"), "plate_t", &format!("{sx}screw_x"), y));
    }
    let body = b.fuse("lid_body", &[plate, rail, rib]);
    holes.extend(edge_chamfers(b, "lid", "lid_bot + lid_h", 1));
    b.cut("lid", body, &holes)
}

fn make_bridge(b: &mut Builder) -> Node {
    b.box_(
        "bridge",
        ("-plate_w / 2", "plate_w / 2"),
        ("base_top - bridge_lap", "lid_bot + bridge_lap"),
        ("0", "bridge_t"),
    )
}
