//! A print support under your own control for a round part: a half cylinder of `radius`
//! on the +y side of the x axis, centred on the origin, from the face below at z = 0 to
//! the face it holds up at z = `height`.
//!
//! Concentric half-ring walls, each `wall_lines` lines wide with `gap_lines` lines
//! between them, are laid in from the rim, and a wall along the flat side ties them
//! together. They stand between two interface layers, one `layer_h` layer each. Each
//! interface layer is radial: single-line spokes from the centre, as many as make
//! `interface_density` of the rim (0.33: a line in every three), joined by a line round
//! the rim and one along the flat side. Cut off at x = `trim`, it keeps a wall along
//! the cut, and each interface layer a line, so the boundary stays closed. The top
//! layer stops `interface_gap` under the supported face, and the bottom layer starts
//! `bottom_gap` above z = 0 (0 on the bed), so the support breaks away after printing.
//!
//! The spokes are a Draft polar array, so their number follows the sheet; the number of
//! rings is fixed when the support is built (each ring is its own pair of cylinders),
//! and rings that no longer fit shrink onto the innermost -- rebuild to lay them in
//! again.

use crate::primitive::{Primitive, named, param};
use crate::record::{Builder, Node};
use crate::{Error, Named, Param, pts};

#[derive(Debug)]
pub struct SupportHalf;

impl Primitive for SupportHalf {
    fn source(&self) -> &'static str {
        include_str!("support_half.rs")
    }
    fn key(&self) -> &'static str {
        "support_half"
    }
    fn title(&self) -> &'static str {
        "Half-cylinder support"
    }
    fn params(&self) -> Vec<Param> {
        vec![
            param("radius", "5", "radius of the half cylinder"),
            param("height", "3", "face below (z = 0) to the supported face, along z"),
            param("line_w", "0.44", "print line width"),
            param("layer_h", "0.2", "print layer height: each interface layer's thickness"),
            param("wall_lines", "1", "wall width, in line widths"),
            param("gap_lines", "4", "gap between walls, in line widths"),
            param("interface_density", "0.33", "interface layers' spokes, as a share of their area"),
            param("interface_gap", "0.1", "top interface layer to the supported face"),
            param("bottom_gap", "=interface_gap", "face below to the bottom interface layer (0 on the bed)"),
            param(
                "trim",
                "=-radius",
                "cut off at x = trim, keeping x >= trim, with a wall along the cut (-radius: the whole half)",
            ),
        ]
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named("wall", "wall_lines * line_w", "wall width"),
            named("gap", "gap_lines * line_w", "gap between walls"),
            named("pitch", "wall + gap", "ring spacing"),
            named("rings", "max(1; floor((radius - 2 * wall) / pitch) + 1)", "number of half rings, in from the rim"),
            named("wall_lo", "bottom_gap + layer_h", "walls' bottom, on the bottom interface layer"),
            named("wall_hi", "height - interface_gap - layer_h", "walls' top, under the top interface layer"),
            named(
                "spokes",
                "max(2; floor(pi * radius * interface_density / line_w))",
                "interface spokes: lines covering interface_density of the rim",
            ),
            named("spoke_step", "180 deg / spokes", "angle between spokes"),
            named("reach", "radius * 1.2", "spokes' length before they are trimmed to the rim"),
            named("keep_lo", "(trim > -radius ? trim : -radius - 1)", "the kept part's low x"),
        ]
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let span = ("wall_lo", "wall_hi");
        let half = b.box_("half", ("keep_lo", "radius + 1"), ("0", "radius + 1"), ("-1", "height + 1"));
        let disc = b.cylinder("disc", "z", ("0", "0"), "radius", ("-1", "height + 1"));
        let rings = b.series(
            "rings",
            "rings",
            |b, i| {
                let outer = format!("max(radius - {i} * pitch; 2 * wall)");
                let out = b.cylinder(&format!("ring{i}_out"), "z", ("0", "0"), &outer, span);
                let inner = b.cylinder(
                    &format!("ring{i}_in"),
                    "z",
                    ("0", "0"),
                    format!("{outer} - wall"),
                    ("wall_lo - 1", "wall_hi + 1"),
                );
                Ok(b.cut(&format!("ring{i}"), out, &[inner]))
            },
            "fuse",
        )?;
        let flat = b.box_("flat", ("-radius", "radius"), ("0", "wall"), span);
        let cut = b.box_("cut_wall", ("trim", "trim + wall"), ("0", "radius"), span);
        let all = b.fuse("walls_all", &[rings, flat, cut]);
        let walls = b.common("walls", &[all, disc, half]);
        let bottom = interface(b, "bottom", ("bottom_gap", "wall_lo"), half, disc);
        let top = interface(b, "top", ("wall_hi", "height - interface_gap"), half, disc);
        Ok(b.fuse("", &[walls, bottom, top]))
    }
}

/// A radial interface layer over `span`: single-line spokes from the centre,
/// a line round the rim, one along the flat side and one along the cut,
/// trimmed to the kept part of the half cylinder.
fn interface(b: &mut Builder, side: &str, span: (&str, &str), half: Node, disc: Node) -> Node {
    // The first spoke, a line wide, at half a step from the flat side.
    let (c, s) = ("cos(spoke_step / 2)", "sin(spoke_step / 2)");
    let spoke = b.prism(
        &format!("{side}_spoke"),
        &pts![
            (format!("line_w / 2 * {s}"), format!("-line_w / 2 * {c}")),
            (format!("reach * {c} + line_w / 2 * {s}"), format!("reach * {s} - line_w / 2 * {c}")),
            (format!("reach * {c} - line_w / 2 * {s}"), format!("reach * {s} + line_w / 2 * {c}")),
            (format!("-line_w / 2 * {s}"), format!("line_w / 2 * {c}")),
        ],
        "xy",
        span,
    );
    let spokes = b.polar(&format!("{side}_spokes"), spoke, "spokes", "180 deg - spoke_step");
    let rim_out = b.cylinder(&format!("{side}_rim_out"), "z", ("0", "0"), "radius", span);
    let rim_in = b.cylinder(&format!("{side}_rim_in"), "z", ("0", "0"), "radius - line_w", ("-1", "height + 1"));
    let rim = b.cut(&format!("{side}_rim"), rim_out, &[rim_in]);
    let flat = b.box_(&format!("{side}_flat"), ("-radius", "radius"), ("0", "line_w"), span);
    let cut = b.box_(&format!("{side}_cut"), ("trim", "trim + line_w"), ("0", "radius"), span);
    let parts = b.fuse(&format!("{side}_parts"), &[spokes, rim, flat, cut]);
    b.common(&format!("{side}_interface"), &[parts, disc, half])
}
