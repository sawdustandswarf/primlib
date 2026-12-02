//! A strap anchor: a shoulder strap's end, held on a case by a `rail_catch` so that it
//! comes off. The catch's rails screw to the panel; its housing carries a plate on its
//! back that the strap's webbing (`web_w` wide) loops round and pinches itself under,
//! so it needs no sewing or buckle. The catch's size (`block_w` by `length`), deeper by
//! the strap plate. Five parts, each its own object in the result compound
//! (`{name}_rail`, `_housing`, `_leaf`, `_leaf_locked`, `_web_support`). Not yet
//! printed.
//!
//! **Frame:** `rail_catch`'s: x along the rails from 0 to `length`, y across, the
//! rails' root at z = 0 and their tip faces at z = -`rail_depth`. Mounted on a side, x
//! = 0 is at the top: the housing comes on from below, and its end wall, at the bottom,
//! takes the strap's pull upwards.
//!
//! **Catch:** the rails, the housing and the leaf springs are `rail_catch`'s, with its
//! parameters; its page describes them.
//!
//! **Strap's back:** a plate `plate_t` thick, `web_gap` off the housing's back on two
//! side pads, with a slot through it at 45 deg near x = 0. The webbing goes down the
//! gap, round the plate's end at x = `length`, up the outside and in through the slot,
//! and up the gap beside itself: pulled, the standing part pinches the tail over the
//! plate's inner edge (`pinch_chamfer`). The plate's end is chamfered `wrap_chamfer`
//! both sides, where the webbing wraps round.
//!
//! **Print:** the rail plate on its mounting face; the housing standing on its end
//! wall, the strap plate with it; `_web_support`, a one-line wall under the slot's
//! roof, is printed with it and broken out; the leaves on their edges.

use super::rail_catch::{RailCatch, chamfer, make_parts, xz, zx};
use crate::primitive::{Page, Primitive, check, dim, grouped, iso_dim, named, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param};

fn strap() -> Vec<Param> {
    vec![
        param("web_w", "50", "webbing width"),
        param("web_t", "2", "webbing thickness (one layer)"),
        param("plate_t", "4", "the strap plate's thickness, z"),
        param(
            "web_slot_x",
            "4",
            "the webbing's slot through the plate: its edge at the plate's inner face, x from x = 0",
        ),
        param("web_slot_h", "5", "the slot's height along x (it runs through at 45 deg)"),
        param("wrap_chamfer", "2", "45 deg chamfers on the plate's end at x = length, where the webbing wraps round"),
        param(
            "pinch_chamfer",
            "1",
            "45 deg chamfer on the plate's inner edge at x = 0, where the standing part bends over the tail",
        ),
        param(
            "support_inset",
            "1.5",
            "the slot's roof cut back at 45 deg this far from the plate's outer face (its knife edge off)",
        ),
        param(
            "support_t",
            "0.4",
            "a temporary wall, one line wide, across the slot under the roof's lowest edge: break it out",
        ),
    ]
}

#[derive(Debug)]
pub struct StrapAnchor;

impl Primitive for StrapAnchor {
    fn source(&self) -> &'static str {
        include_str!("strap_anchor.rs")
    }
    fn key(&self) -> &'static str {
        "strap_anchor"
    }
    fn title(&self) -> &'static str {
        "Strap anchor"
    }
    fn shape_on_page(&self) -> bool {
        false
    }
    fn page(&self) -> Page {
        Page {
            section_on_page: true,
            section_cutaway: Some(["0", "0"]),
            section_cutaway_parts: vec!["rail", "housing", "leaf as printed", "leaf locked", "web support"],
            iso_side: "-x-y below",
            iso: vec![
                iso_dim(["0", "-web_w / 2", "zo"], ["0", "web_w / 2", "zo"], "-x", 2.0, "web_w"),
                iso_dim(
                    ["0", "-block_w / 2", "rail_base"],
                    ["length", "-block_w / 2", "rail_base"],
                    "-y",
                    1.0,
                    "length",
                ),
            ],
            views: vec![
                dim(
                    "front",
                    "u",
                    ["0", "-block_w / 2", "rail_base"],
                    &[["length", "-block_w / 2", "rail_base"]],
                    -1.0,
                    "length",
                ),
                dim("front", "v", ["top", "-block_w / 2", "zo"], &[["top", "-block_w / 2", "zi"]], -1.0, "plate_t"),
                dim("front", "v", ["top", "-block_w / 2", "zi"], &[["top", "-block_w / 2", "back"]], -2.0, "web_gap"),
                dim("side", "u", ["top", "-web_w / 2", "zo"], &[["top", "web_w / 2", "zo"]], 1.0, "web_w"),
            ],
            ..Default::default()
        }
    }
    fn params(&self) -> Vec<Param> {
        let mut p = RailCatch.params();
        p.extend(grouped(&[("Strap's back", &strap())]));
        p
    }
    fn derived(&self) -> Vec<Named> {
        let mut d = RailCatch.derived();
        d.extend([
            named("web_gap", "2 * web_t + 0.5", "the webbing's gap between the housing's back and the strap plate"),
            named(
                "pad_w",
                "(block_w - web_w) / 2 - 0.5",
                "the side pads joining the strap plate to the housing, each, y",
            ),
            named("zi", "back - web_gap", "the strap plate's inner face, z"),
            named("zo", "zi - plate_t", "the strap plate's outer face, z"),
        ]);
        d
    }
    fn checks(&self) -> Vec<Check> {
        let mut c = RailCatch.checks();
        c.extend([
            check(
                "plate_t - 1 - support_inset - support_t",
                "the slot's cut and its support wall don't stay inside the strap plate",
            ),
            check(
                "web_w / 2 + 0.5 - ((rail_count - 1) / 2 * pitch + rail_width / 2 + clearance) + 0.000001",
                "the strap's pads don't stand on the walls outside the outer slots",
            ),
        ]);
        c
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let mut parts = make_parts(b, Some(strap_back))?;
        parts.push(make_web_support(b));
        Ok(b.compound("", &parts))
    }
}

/// The strap's back, for rail_catch's make_housing: a plate `plate_t` thick, standing
/// `web_gap` off the housing's back on two side pads, the full length; a slot through
/// it at 45 deg near x = 0. Adds the slot and its chamfers to `tools`; returns the
/// plate and the pads, and the plate's outer face, z.
fn strap_back(b: &mut Builder, tools: &mut Vec<Node>) -> (Vec<Node>, &'static str) {
    let xe = "length + clearance + end_wall";
    let web = ("-web_w / 2 - 0.5", "web_w / 2 + 0.5");
    let plate = b.box_("strap_plate", ("0", xe), ("-block_w / 2", "block_w / 2"), ("zo", "zi"));
    let mut out = vec![plate];
    for (s, y) in [("p", ("web_w / 2 + 0.5", "block_w / 2")), ("m", ("-block_w / 2", "-web_w / 2 - 0.5"))] {
        out.push(b.box_(&format!("strap_pad_{s}"), ("0", xe), y, ("zi - 0.01", "back + 0.01")));
    }
    let slot = zx(vec![
        xz("web_slot_x - 1", "zi + 1"),
        xz("web_slot_x + web_slot_h - 1", "zi + 1"),
        xz("web_slot_x + web_slot_h + plate_t + 1", "zo - 1"),
        xz("web_slot_x + plate_t + 1", "zo - 1"),
    ]);
    tools.push(b.prism("web_slot", &slot, "zx", web));
    // the roof's knife edge at the outer face cut back at 45 deg, so its lowest edge is
    // support_inset in, where the temporary wall (_web_support, print only) holds it
    let xr = "web_slot_x + plate_t - support_inset";
    let corner = zx(vec![
        xz(xr, "zo + support_inset"),
        xz(format!("{xr} + support_inset + 1"), "zo - 1"),
        xz(format!("{xr} - support_inset - 1"), "zo - 1"),
    ]);
    tools.push(b.prism("web_slot_corner", &corner, "zx", web));
    // the standing part's bend over the tail: the plate's inner edge at x = 0 at 45 deg
    let pinch =
        zx(vec![xz("pinch_chamfer", "zi + 0.01"), xz("-1", "zi + 0.01"), xz("-1", "zi + 0.01 - pinch_chamfer - 1")]);
    tools.push(b.prism("ch_pinch", &pinch, "zx", web));
    // a lead-in for threading: the housing's back edge at x = 0 at 45 deg, between the pads
    let lead = zx(vec![xz("chamfer", "back - 0.01"), xz("-1", "back - 0.01"), xz("-1", "back + chamfer + 1")]);
    tools.push(b.prism("ch_web_lead", &lead, "zx", web));
    // the webbing wraps round the plate's end at x = length: 45 deg both sides
    tools.push(chamfer(b, "ch_wrap_out", &[("x", 1, xe), ("z", -1, "zo")], "wrap_chamfer"));
    let pts = zx(vec![
        xz(format!("{xe} - wrap_chamfer"), "zi + 0.01"),
        xz(format!("{xe} + 1"), "zi + 0.01"),
        xz(format!("{xe} + 1"), "zi + 0.01 - wrap_chamfer - 1"),
    ]);
    // the gap only, not through the pads
    tools.push(b.prism("ch_wrap_in", &pts, "zx", web));
    (out, "zo")
}

/// The temporary wall: `support_t` thick (one line), across the whole slot, from its
/// floor up to the roof's lowest edge. Printed with the housing and broken out after;
/// not part of the housing in use.
fn make_web_support(b: &mut Builder) -> Node {
    let xr = "web_slot_x + plate_t - support_inset";
    b.box_(
        "web_support",
        (format!("{xr} - support_t"), format!("{xr} + web_slot_h + 0.01")),
        ("-web_w / 2 - 0.5", "web_w / 2 + 0.5"),
        ("zo + support_inset", "zo + support_inset + support_t"),
    )
}
