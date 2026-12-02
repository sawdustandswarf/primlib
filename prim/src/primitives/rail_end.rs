//! The end of the hybrid case's Topeak rail: the bottom Y edge over the rail's width (a
//! box_edge, notched by `notch` underneath to clear the rack, no screws through its
//! lower wall) fused to a topeak_rail tongue that runs from the case's outside face in
//! under the bottom panel, so the rail's end is one piece with the edge above it.
//!
//! **The drop-on entry:** the edges' 45 degree bevel is carried down through the
//! support and tongue; from its foot on the tip, over `drop_on`, the tongue's flanks
//! are cut back to a straight key (its tip edges chamfered by `drop_chamfer`,
//! `drop_clear` inside the neck each side) that drops into the rack; over `taper` the
//! cut narrows to nothing.
//!
//! The tongue is `end_length` long: the corner's size, or what the entry needs if
//! longer. Its two screw rows run up into the bottom panel, the first and last holes
//! `end_inset` from its ends, past the bevel's foot by a head and 1 mm; they are cut
//! again after the fuse, as the edge's wall lies over them.
//!
//! **Frame:** x from the left panel's inside face (the outside face at -(panel_t +
//! skin)), y = 0 on the rail's centre line, z = 0 the inside floor: the case's left
//! end. The right end is the same turned half round about z. As the original hybrid
//! case model builds it.

use super::box_edge::BoxEdge;
use super::rail15::shape;
use super::topeak_rail::{TopeakRail, fixed, screw_rows};
use crate::primitive::{Names, Primitive, check, grouped, named, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param, pts};

fn edge() -> Vec<Param> {
    vec![
        param("size", "27", "the edge's section, each way, from the outside face"),
        param("panel_t", "6.5", "the panels' thickness"),
        param("skin", "5", "the wall over the panels' outsides"),
        param("panel_gap", "3", "the web's width"),
        param("bevel", "15", "the 45 degree bevel across each outside edge"),
        param("chamfer", "0.5", "on the outward square edges"),
        param("glue", "0", "the glue line's pockets behind the ridges; 0 for none"),
        param("glue_ridge", "0.6", "the ridges the panels sit on"),
        param(
            "notch",
            "3.85",
            "the edge's underside cut back by this over the rail's width, to clear the rack (box_edge's relief)",
        ),
        param("corner_size", "40", "the case's corner across each wall: the end piece is at least this long"),
    ]
}

fn screws() -> Vec<Param> {
    vec![
        param("drill_inset", "6", "the edge's screw row from the inside corner, past the web"),
        param("nominal_spacing", "30", "the longest pitch along a row"),
        param("min_spacing", "7", "under this between the end holes, a single middle hole"),
        param("screw_r", "1.4", "the screw hole"),
        param("head_r", "2.75", "the countersink at the outside face"),
        param("head_h", "2.7", "the countersink's depth"),
        param("screw_len", "20", "the edge's holes' length from the outside face"),
        param("screws", "1", "1 for the tongue's two rows of screws up into the bottom panel; 0 none"),
    ]
}

fn rail() -> Vec<Param> {
    vec![
        param("base_depth", "2", "the rail's support, against the bottom panel"),
        param("printer_width_offset", "0.2", "topeak_rail's: added to its width in the model"),
        param("drop_on", "15", "after the bevel: the tongue cut back to a straight key that drops into the rack"),
        param("taper", "10", "after the drop-on: the tongue widens back to full size"),
        param("drop_clear", "0.5", "the key inside the tongue's neck, each side"),
        param("drop_chamfer", "1", "45 degrees on the key's tip edges"),
    ]
}

/// Each of `p`'s params bound to the name of the same name, but `over`.
fn same(p: &dyn Primitive, over: &[(&str, &str)]) -> Names {
    Names(
        p.params()
            .into_iter()
            .map(|q| {
                let e = over.iter().find(|(k, _)| *k == q.name).map_or(q.name.clone(), |(_, v)| v.to_string());
                (q.name, e)
            })
            .collect(),
    )
}

#[derive(Debug)]
pub struct RailEnd;

impl Primitive for RailEnd {
    fn source(&self) -> &'static str {
        include_str!("rail_end.rs")
    }
    fn derived_on_page(&self) -> bool {
        false
    }
    fn key(&self) -> &'static str {
        "rail_end"
    }
    fn title(&self) -> &'static str {
        "Rail end"
    }
    fn params(&self) -> Vec<Param> {
        grouped(&[("Edge", &edge()), ("Screws", &screws()), ("Rail", &rail())])
    }
    fn fixed(&self) -> Vec<Named> {
        fixed()
    }
    fn derived(&self) -> Vec<Named> {
        let mut d = shape();
        d.extend([
            named("key_hw", "root_hw + t_root - root_radius", "the drop-on key's half-width, at the neck"),
            named("widest", "tip_hw + printer_width_offset / 2", "the tongue's sharp corner, as modelled"),
            named("rail_w", "width + printer_width_offset", "the rail's modelled width: the edge piece's length"),
            named(
                "screw_y",
                "(groove_width / 2 + key_hw - drop_clear - drop_chamfer) / 2",
                "each screw row off the centre line: midway between the groove and the key's side",
            ),
            named(
                "end_length",
                "max(corner_size; bevel * cos(45) + base_depth + depth - skin + drop_on + taper + 1)",
                "the tongue, from the outside face",
            ),
            named(
                "end_inset",
                "bevel * cos(45) - skin + base_depth + depth + head_r + 1",
                "the screw rows' end holes from the tongue's ends",
            ),
            named("end_span", "end_length - 2 * end_inset", "between the end holes"),
            named("end_holes", "end_span < min_spacing ? 1 : ceil(end_span / nominal_spacing) + 1", "holes per row"),
            named("x0", "-(panel_t + skin)", "the outside face"),
            named("face", "-panel_t - base_depth", "the tongue's root"),
            named("tip", "face - depth", "the tongue's tip"),
            named("z0", "x0 + bevel * cos(45)", "the bevel at the outside face"),
            named("foot", "x0 + z0 - tip", "the bevel's foot on the tip"),
            named("x1", "foot + drop_on", "the drop-on's end"),
            named("x2", "x1 + taper", "the taper's end"),
            named("key", "key_hw - drop_clear", "the key's half-width"),
            named("out", "widest + 1", "past the tongue's side"),
        ]);
        d
    }
    fn checks(&self) -> Vec<Check> {
        vec![
            check("notch >= 0 ? 1 : 0", "notch must not be negative"),
            check("end_span", "the tongue is too short for its screw rows"),
            check("drop_on", "drop_on must be positive"),
            check("taper", "taper must be positive"),
        ]
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let edge_bind =
            same(&BoxEdge, &[("length", "rail_w"), ("relief", "notch"), ("holes_x", "0"), ("holes_y", "1")]);
        let edge = b.part(&BoxEdge, "edge", Some(&edge_bind))?;
        let tongue_bind = same(
            &TopeakRail,
            &[("length", "end_length"), ("base_width", "-1"), ("end_taper", "0"), ("drill_inset", "end_inset")],
        );
        let tongue = b.part(&TopeakRail, "tongue", Some(&tongue_bind))?;
        // box_edge runs along its z, walls to -x and -y: here along +y, its -x
        // wall down, its -y wall out to -x; across the rail's width, centred.
        let turned = b.turn(edge, "x", "-90");
        let turned = b.turn(turned, "y", "-90");
        let edge = b.move_(turned, [None, Some("-rail_w / 2"), None]);
        let tongue = b.move_(tongue, [Some("x0"), None, Some("face")]);
        let body = b.fuse("body", &[edge, tongue]);
        let rows = screw_rows(b, "end_length", "end_inset", "end_holes", "end_span");
        let holes = b.move_(rows, [Some("x0"), None, Some("face")]);
        let mut tools = vec![];
        for (k, sign) in [("lo", "-"), ("hi", "")] {
            let y = |e: &str| format!("{sign}({e})");
            tools.push(b.prism(
                &format!("{k}_key"),
                &pts![
                    (y("key"), "face"),
                    (y("out"), "face"),
                    (y("out"), "tip - 1"),
                    (y("key - drop_chamfer - 1"), "tip - 1"),
                    (y("key"), "tip + drop_chamfer"),
                ],
                "yz",
                ("x0 - 1", "x1"),
            ));
            tools.push(b.prism(
                &format!("{k}_taper"),
                &pts![("x1", y("key")), ("x2", y("widest")), ("x2", y("out")), ("x1", y("out"))],
                "xy",
                ("tip - 1", "face"),
            ));
        }
        // The bevel: everything outside the plane through (x0, z0) at 45 degrees.
        tools.push(b.prism(
            "bevel",
            &pts![("tip - 1", "x0 - 1"), ("tip - 1", "foot + 1"), ("z0 + 1", "x0 - 1")],
            "zx",
            ("-out", "out"),
        ));
        tools.push(holes);
        Ok(b.cut("", body, &tools))
    }
}
