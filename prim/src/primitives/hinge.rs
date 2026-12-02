//! The library's hinge: VerticalHinge3 (and 3b, the same hinge 13 long with 2 rings and
//! 7.5 side plates), the hinge printed and confirmed for the hybrid case. Print in
//! place, standing on end: two sides of interleaved rings on a pin, each side with a
//! leaf to screw to a panel.
//!
//! **Frame:** the axis along z from 0 to `length`. Side A's leaf runs along +x and side
//! B's along -x; their mounting faces are at +y, `face` (`r_out` + `backset`) from the
//! axis.
//!
//! **Rings and pin:** the rings are `pitch` (`length / rings`) apart, side A's the first
//! and every other one, `ring_gap` between them. The pin is a stack of flared slices,
//! one per ring, `pin_gap` from the rings' bores and `pin_gap / √2` across the 45 degree
//! flares: the tightest clearance printed in place. Each leaf is cut clear of the other
//! side's rings over half a turn, so the hinge rolls from folded flat to open flat.
//!
//! **Screws:** one countersunk hole per ring on each leaf, at z = `pitch / 2` and every
//! `pitch` on, in the middle of the side plate (`plate / 2 + side_a / 2` from the axis
//! on side A), countersunk from the leaf's face away from the panel.
//!
//! **Chamfer:** the leaves' square edges carry a 45 degree `chamfer`, cut flat into the
//! box, so it holds as the hinge resizes.
//!
//! **Sides:** `side_b` defaults to `side_a`; set it shorter where side B's leaf has to
//! clear something (the T hinge under a corner). The result is a compound of three
//! solids, `{name}_side_a`, `{name}_side_b` and the pins (labelled `{name}_pins`), so a
//! project can place the sides apart.

use crate::primitive::{Page, Primitive, check, dim, grouped, iso_dim, named, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param, pts};

#[derive(Debug)]
pub struct Hinge;

impl Primitive for Hinge {
    fn source(&self) -> &'static str {
        include_str!("hinge.rs")
    }
    fn key(&self) -> &'static str {
        "hinge"
    }
    fn title(&self) -> &'static str {
        "Hinge"
    }
    fn params(&self) -> Vec<Param> {
        grouped(&[
            (
                "Main",
                &[
                    param("length", "40", "along the axis"),
                    param("rings", "4", "rings, side A's the first and every other; at least 2"),
                    param("side_a", "18", "side A's side plate, beyond the tab (VerticalHinge3 18, 3b 7.5)"),
                    param("side_b", "=side_a", "side B's side plate: shorter to clear something on that side"),
                ],
            ),
            (
                "Rings and pin",
                &[
                    param("pin_d", "6", "pin shaft diameter"),
                    param("pin_gap", "0.5", "pin to ring, radial; pin_gap / √2 across the pin's 45 degree flares"),
                    param("ring_wall", "3", "ring wall"),
                    param("ring_gap", "0.1", "between rings, along the axis"),
                    param("shear", "0.05", "width of a ring's pointed end"),
                ],
            ),
            (
                "Leaves and screws",
                &[
                    param("plate", "14", "the two tabs' width together, across the axis"),
                    param("plate_t", "5", "leaf thickness"),
                    param("plate_gap", "1", "between the two leaves' tabs"),
                    param("backset", "1", "added to the rings' outside radius: the axis to the mounting face"),
                    param("chamfer", "0.5", "45 degree chamfer on the leaves' square edges"),
                    param("head_r", "3.05", "countersink radius and depth, at the leaf's face away from the panel"),
                    param("screw_r", "1.7", "screw hole radius"),
                    param("screw_len", "20", "screw hole tool's length"),
                ],
            ),
        ])
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named("pitch", "length / rings", "ring pitch"),
            named("r_pin", "pin_d / 2", "pin radius"),
            named("r_in", "pin_d / 2 + pin_gap", "ring bore radius"),
            named("r_out", "pin_d / 2 + pin_gap + ring_wall", "ring outside radius"),
            named("face", "pin_d / 2 + pin_gap + ring_wall + backset", "axis to the mounting faces"),
        ]
    }
    fn checks(&self) -> Vec<Check> {
        vec![
            check("rings - 1.5", "a hinge needs at least two rings"),
            check("length / rings - ring_gap - ring_wall", "the rings are too short for their wall"),
            check("plate / 2 - plate_gap / 2 + side_a - 2 * chamfer", "side A's leaf is too short"),
            check("plate / 2 - plate_gap / 2 + side_b - 2 * chamfer", "side B's leaf is too short"),
            check("plate_t - 2 * chamfer", "the leaves are too thin for their chamfer"),
            check("plate_t - head_r", "the countersinks are deeper than the leaves"),
            check("side_a / 2 - head_r - chamfer", "side A's countersinks break out of its leaf's end"),
            check("side_b / 2 - head_r - chamfer", "side B's countersinks break out of its leaf's end"),
            check("length / rings - 2 * head_r", "the countersinks run into each other"),
        ]
    }
    fn shape_on_page(&self) -> bool {
        false
    }
    fn page(&self) -> Page {
        Page {
            section_on_page: true,
            // The front right quarter cut away at the axis: the pin in its rings.
            section_cutaway: Some(["0", "0"]),
            section_cutaway_parts: vec!["side A", "side B", "the pins"],
            review_notes: vec!["`plate` is to be renamed: the name is relevant to internal processes only."],
            iso: vec![
                iso_dim(
                    ["plate / 2 + side_a", "face", "0"],
                    ["plate / 2 + side_a", "face", "length"],
                    "+x",
                    2.0,
                    "length",
                ),
                iso_dim(["-plate / 2", "face", "length"], ["plate / 2", "face", "length"], "+y", 1.0, "plate"),
                iso_dim(["plate / 2", "face", "length"], ["plate / 2 + side_a", "face", "length"], "+y", 1.0, "side_a"),
                iso_dim(
                    ["-(plate / 2 + side_b)", "face", "length"],
                    ["-plate / 2", "face", "length"],
                    "+y",
                    1.0,
                    "side_b",
                ),
            ],
            views: vec![
                dim(
                    "top",
                    "u",
                    ["-(plate / 2 + side_b)", "face", "length"],
                    &[["-plate / 2", "face", "length"]],
                    -1.0,
                    "side_b",
                ),
                dim("top", "u", ["-plate / 2", "face", "length"], &[["plate / 2", "face", "length"]], -1.0, "plate"),
                dim(
                    "top",
                    "u",
                    ["plate / 2", "face", "length"],
                    &[["plate / 2 + side_a", "face", "length"]],
                    -1.0,
                    "side_a",
                ),
                dim(
                    "top",
                    "u",
                    ["-plate_gap / 2", "face", "length"],
                    &[["plate_gap / 2", "face", "length"]],
                    -2.0,
                    "plate_gap",
                ),
                dim(
                    "top",
                    "v",
                    ["plate / 2 + side_a", "face - plate_t", "length"],
                    &[["plate / 2 + side_a", "face", "length"]],
                    -1.0,
                    "plate_t",
                ),
                dim(
                    "top",
                    "v",
                    ["plate / 2 + side_a", "r_out", "length"],
                    &[["plate / 2 + side_a", "face", "length"]],
                    -2.0,
                    "backset",
                ),
                dim(
                    "top",
                    "a",
                    ["-r_pin * 0.7071067812", "-r_pin * 0.7071067812", "length"],
                    &[["r_pin * 0.7071067812", "r_pin * 0.7071067812", "length"]],
                    -3.0,
                    "pin_d",
                ),
                dim("top", "a", ["0", "-r_in", "length"], &[["0", "-r_out", "length"]], -2.0, "ring_wall"),
                dim("front", "v", ["r_out", "-r_out", "0"], &[["r_out", "-r_out", "pitch"]], -1.0, "pitch"),
                dim(
                    "side",
                    "u",
                    ["plate / 2 + side_a", "face - plate_t", "length - pitch / 2"],
                    &[["plate / 2 + side_a", "face - plate_t + head_r", "length - pitch / 2"]],
                    -1.0,
                    "head_r",
                ),
                dim(
                    "side",
                    "u",
                    ["plate / 2 + side_a", "face - plate_t", "length - pitch / 2"],
                    &[["plate / 2 + side_a", "face - plate_t + screw_len", "length - pitch / 2"]],
                    -2.0,
                    "screw_len",
                ),
            ],
            ..Page::default()
        }
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let (pitch, r_pin, r_in, r_out) = ("(pitch)", "(r_pin)", "(r_in)", "(r_out)");
        let r_mid = format!("({r_in} + ring_wall / 2)");
        let r_clear = format!("({r_out} + pin_gap)");
        let r_flare = format!("({r_pin} + ring_wall / 2)");
        let tip = "shear / 2";
        let top = format!("({pitch} - ring_gap)");
        let rise = "(ring_wall / 2)";
        let ring = b.revolve(
            "ring",
            &pts![
                (r_mid, "0"),
                (r_out, rise),
                (r_out, format!("{top} - {rise} + {tip}")),
                (format!("{r_mid} + {tip}"), top),
                (format!("{r_mid} - {tip}"), top),
                (r_in, format!("{top} - {rise} + {tip}")),
                (r_in, rise),
            ],
            ("0", "360"),
        );
        let slice = b.revolve(
            "pin",
            &pts![
                ("0", "0"),
                (r_flare, "0"),
                (r_pin, rise),
                (r_pin, format!("{pitch} - {rise}")),
                (r_flare, pitch),
                ("0", pitch)
            ],
            ("0", "360"),
        );
        // The roll clearance round one ring, half way round: the other side's leaf.
        let (low, high) = ("(-pin_gap)".to_string(), format!("({top} + pin_gap)"));
        let flank = format!("({r_clear} - {r_mid} + {tip})");
        let clearance = pts![
            (format!("{r_mid} - {tip}"), low),
            (format!("{r_mid} + {tip}"), low),
            (r_clear, format!("{low} + {flank}")),
            (r_clear, format!("{high} - {flank}")),
            (format!("{r_mid} + {tip}"), high),
            (format!("{r_mid} - {tip}"), high),
            (r_pin, format!("{high} - {flank}")),
            (r_pin, format!("{low} + {flank}")),
        ];
        let two = format!("2 * {pitch}");
        let (count_a, count_b) = ("ceil(rings / 2)", "floor(rings / 2)");
        let rings_a = b.array("rings_a", ring, "z", count_a, "0", &two);
        let rings_b = b.array("rings_b", ring, "z", count_b, pitch, &two);
        let pins = b.array("pins", slice, "z", "rings", "0", pitch);
        let clear_a = b.revolve("clear_a", &clearance, ("90", "270"));
        let around_a = b.array("around_a", clear_a, "z", count_a, "0", &two);
        let clear_b = b.revolve("clear_b", &clearance, ("-90", "90"));
        let around_b = b.array("around_b", clear_b, "z", count_b, pitch, &two);
        let core = b.cylinder("core", "z", ("0", "0"), &r_mid, ("0", "length"));
        let mut tabs = vec![];
        for (side, sign) in [("a", 1), ("b", -1)] {
            let reach = format!("(plate / 2 + side_{side})");
            let x = if sign > 0 {
                ("plate_gap / 2".to_string(), reach.clone())
            } else {
                (format!("-{reach}"), "-plate_gap / 2".to_string())
            };
            let y = ("face - plate_t".to_string(), "face".to_string());
            let leaf = b.box_(&format!("leaf_{side}"), x.clone(), y.clone(), ("0", "length"));
            let screw_x = format!("{}(plate / 2 + side_{side} / 2)", if sign > 0 { "" } else { "-" });
            let y0 = "(face - plate_t)";
            let shank = b.cylinder(
                &format!("screw_{side}_shank"),
                "y",
                (&screw_x, "0"),
                "screw_r",
                (y0, format!("{y0} + screw_len")),
            );
            let head = b.cone(
                &format!("screw_{side}_head"),
                "y",
                (&screw_x, "0"),
                "head_r",
                "0",
                (y0, format!("{y0} + head_r")),
            );
            let screw = b.fuse(&format!("screw_{side}"), &[shank, head]);
            let holes = b.array(&format!("holes_{side}"), screw, "z", "rings", format!("{pitch} / 2"), pitch);
            let around = if side == "a" { around_b } else { around_a };
            let mut tools = vec![core, around, holes];
            tools.extend(chamfers(b, &format!("leaf_{side}"), [x, y]));
            tabs.push(b.cut(&format!("tab_{side}"), leaf, &tools));
        }
        let side_a = b.fuse("side_a", &[rings_a, tabs[0]]);
        let side_b = b.fuse("side_b", &[rings_b, tabs[1]]);
        Ok(b.compound("", &[side_a, side_b, pins]))
    }
}

/// The 45 degree `chamfer` on the twelve edges of the box spanning `x`, `y`
/// and z 0..length, as flat cuts.
pub fn chamfers(b: &mut Builder, name: &str, [x, y]: [(String, String); 2]) -> Vec<Node> {
    // As the Python works it out, 1 / sqrt(2).
    let s = 1.0 / 2f64.sqrt();
    let z = ("0".to_string(), "length".to_string());
    let span = |axis: &str| match axis {
        "x" => &x,
        "y" => &y,
        _ => &z,
    };
    let mut tools = vec![];
    for (first, second) in [("x", "y"), ("y", "z"), ("x", "z")] {
        for (i, s1) in [-1i32, 1].into_iter().enumerate() {
            for (j, s2) in [-1i32, 1].into_iter().enumerate() {
                let f1 = if i == 0 { &span(first).0 } else { &span(first).1 };
                let f2 = if j == 0 { &span(second).0 } else { &span(second).1 };
                let mut normal = [0.0; 3];
                normal["xyz".find(first).unwrap()] = f64::from(s1) * s;
                normal["xyz".find(second).unwrap()] = f64::from(s2) * s;
                let d = format!("(({s1}) * ({f1}) + ({s2}) * ({f2}) - chamfer) * {s:.10}");
                tools.push(b.beyond(&format!("{name}_chamfer_{first}{second}{i}{j}"), normal, d, "1000"));
            }
        }
    }
    tools
}
