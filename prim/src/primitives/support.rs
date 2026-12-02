//! A print support under your own control: a wall `length` (x) by `width` (y) by
//! `thickness` (z), its corner at the origin, pierced by a row of diamond holes. Put it
//! between the bed (or a lower part) at z = 0 and the part it holds up at z =
//! `thickness`; after printing, cut through the necks to separate them.
//!
//! Sizes are in print units, from `line_w` and `layer_h`. Between the holes the wall is
//! a row of hourglasses, narrowing at mid-height to a neck `neck_lines` lines wide --
//! the cut points. At 0 the hourglasses meet in lines, and the result is two solids,
//! above and below the necks, touching only there. The holes are at least `gap_lines`
//! lines wide at the necks: as many hourglasses as fit share `length` evenly. A skin of
//! `skin_layers` layers along the bottom and top ties them into one wall and gives the
//! part above a full face to print on.
//!
//! The flanks are at 45 deg and meet at the neck, so a hole is a square diamond, as
//! tall as it is wide; the wall is at least a hole and both skins tall, and the top
//! skin takes whatever height is left, so the wall is exactly `thickness` tall.
//!
//! Built as a box minus a fused Draft array of `count` + 1 diamond holes, each a sketch
//! in the xz plane extruded along y; the first and last are centred on the ends, so the
//! wall ends in half holes.

use crate::primitive::{Primitive, check, named, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param, pts};

#[derive(Debug)]
pub struct Support;

impl Primitive for Support {
    fn source(&self) -> &'static str {
        include_str!("support.rs")
    }
    fn key(&self) -> &'static str {
        "support"
    }
    fn title(&self) -> &'static str {
        "Support"
    }
    fn params(&self) -> Vec<Param> {
        vec![
            param("length", "30", "length of the wall, along x"),
            param("width", "1.2", "width of the wall, along y"),
            param("thickness", "1.4", "bed (or lower part) to the supported face, along z"),
            param("line_w", "0.44", "print line width"),
            param("layer_h", "0.2", "print layer height"),
            param("neck_lines", "0", "neck width at mid-height, in line widths (where it is cut)"),
            param("gap_lines", "2", "least hole width at mid-height, in line widths"),
            param("skin_layers", "1", "bottom skin, and least top skin, in layers"),
        ]
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named("neck", "neck_lines * line_w", "neck width"),
            named("skin", "skin_layers * layer_h", "bottom skin thickness"),
            named(
                "count",
                "floor(length / (neck + gap_lines * line_w))",
                "number of hourglasses: as many as fit with the least gap",
            ),
            named("pitch", "length / count", "hourglass width and hole spacing"),
            named("half_w", "(pitch - neck) / 2", "half width of a hole at mid-height"),
            named("hole_h", "2 * half_w", "hole height, its flanks at 45 deg"),
            named("min_thickness", "2 * skin + hole_h", "thinnest wall: a hole and both skins"),
            named("mid", "skin + hole_h / 2", "height of the necks' middle"),
            named("hole_top", "skin + hole_h", "top tip of the holes"),
            named("top_skin", "thickness - hole_top", "top skin thickness"),
        ]
    }
    fn checks(&self) -> Vec<Check> {
        vec![
            check("length", "length must be positive"),
            check("width", "width must be positive"),
            check("line_w", "line_w must be positive"),
            check("layer_h", "layer_h must be positive"),
            check("neck_lines + 0.000001", "neck_lines must not be negative"),
            check("gap_lines", "gap_lines must be positive"),
            check("skin_layers", "skin_layers must be positive"),
            check("count", "length is too short for one neck and gap"),
            check(
                "thickness - min_thickness + 0.000001",
                "thickness is less than a 45 deg hole and both skins (min_thickness); make it thicker, or reduce gap_lines or skin_layers",
            ),
        ]
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let wall = b.box_("wall", ("0", "length"), ("0", "width"), ("0", "thickness"));
        // The first hole, centred on x = 0; the "zx" plane takes (z, x) points.
        let hole = b.prism(
            "hole",
            &pts![("skin", "0"), ("mid", "half_w"), ("hole_top", "0"), ("mid", "-half_w")],
            "zx",
            ("-1", "width + 1"),
        );
        let holes = b.array("holes", hole, "x", "count + 1", "0", "pitch");
        Ok(b.cut("", wall, &[holes]))
    }
}
