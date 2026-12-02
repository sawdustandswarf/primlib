//! A print support under your own control, filling a rectangle `length` (x) by `width`
//! (y), its corner at the origin, from the face below at z = 0 to the face it holds up
//! at z = `height`.
//!
//! Concentric rectangular walls, each `wall_lines` lines wide with `gap_lines` lines
//! between them, stand between two interface layers, one `layer_h` layer each. As many
//! rings as fit the short side are laid in from the outside, the innermost leaving at
//! least a gap across the middle; when the middle is wider than a gap and a line, a
//! middle line runs along the long side, so no span is much wider than a gap.
//!
//! Each interface layer is single-line strips across the short side,
//! `interface_density` of the area (0.33: a line in every three), laid in from both
//! ends, with a middle strip when the middle gap is wider than the strip spacing, and a
//! line round the outside joining the strips' ends. The top layer stops `interface_gap`
//! under the supported face, and the bottom layer starts `bottom_gap` above z = 0 (0 on
//! the bed), so the support breaks away after printing.
//!
//! Built from the rings' sides, mitred at the corners: a Draft array of stripes in from
//! each end, kept where that end is the nearest side of the rectangle (two triangles
//! per direction), plus the middle line, which lies on the innermost ring when there is
//! none; the interface strips are Draft arrays in from each end the same way.

use crate::primitive::{Primitive, named, param};
use crate::record::{Builder, Node};
use crate::{Error, Named, Param, pts};

#[derive(Debug)]
pub struct SupportRect;

impl Primitive for SupportRect {
    fn source(&self) -> &'static str {
        include_str!("support_rect.rs")
    }
    fn key(&self) -> &'static str {
        "support_rect"
    }
    fn title(&self) -> &'static str {
        "Rectangle support"
    }
    fn params(&self) -> Vec<Param> {
        vec![
            param("length", "20", "length of the support, along x"),
            param("width", "10", "width of the support, along y"),
            param("height", "3", "face below (z = 0) to the supported face, along z"),
            param("line_w", "0.44", "print line width"),
            param("layer_h", "0.2", "print layer height: each interface layer's thickness"),
            param("wall_lines", "1", "wall width, in line widths"),
            param("gap_lines", "4", "gap between walls, in line widths"),
            param("interface_density", "0.33", "interface layers' strips, as a share of their area"),
            param("interface_gap", "0.1", "top interface layer to the supported face"),
            param("bottom_gap", "=interface_gap", "face below to the bottom interface layer (0 on the bed)"),
        ]
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named("wall", "wall_lines * line_w", "wall width"),
            named("gap", "gap_lines * line_w", "gap between walls"),
            named("pitch", "wall + gap", "ring spacing"),
            named("long_x", "(length >= width ? 1 : 0)", "1 if the long side is along x"),
            named("short", "(long_x > 0 ? width : length)", "short side"),
            named("long", "(long_x > 0 ? length : width)", "long side"),
            named(
                "rings",
                "max(1; floor((short / 2 - wall - gap / 2) / pitch) + 1)",
                "number of rings: as many as leave a gap across the middle",
            ),
            named("inset", "(rings - 1) * pitch", "innermost ring in from the outside"),
            named("hollow", "short - 2 * (inset + wall)", "middle, across the short side"),
            named("middle", "(hollow > gap + wall ? 1 : 0)", "1 if there is a middle line"),
            named("mid_lo", "(middle > 0 ? (short - wall) / 2 : inset)", "middle line's side, across the short side"),
            named("wall_lo", "bottom_gap + layer_h", "walls' bottom, on the bottom interface layer"),
            named("wall_hi", "height - interface_gap - layer_h", "walls' top, under the top interface layer"),
            named("strip_pitch", "line_w / interface_density", "interface strip spacing"),
            named("strip_gap", "strip_pitch - line_w", "gap between interface strips"),
            named(
                "strips",
                "max(1; floor((long / 2 - line_w - strip_gap / 2) / strip_pitch) + 1)",
                "interface strips in from each end: as many as leave a gap across the middle",
            ),
            named("strip_in", "(strips - 1) * strip_pitch", "innermost strip in from its end"),
            named(
                "strip_mid",
                "(long - 2 * (strip_in + line_w) > strip_pitch ? (long - line_w) / 2 : strip_in)",
                "middle strip's side along the long side (on the innermost strip if none)",
            ),
        ]
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let span = ("wall_lo", "wall_hi");
        let mut stripes_x = vec![];
        for (end, start, step) in [("lo", "0", "pitch"), ("hi", "length - wall", "-pitch")] {
            let stripe = b.box_(&format!("stripe_x_{end}"), ("0", "wall"), ("0", "width"), span);
            stripes_x.push(b.array(&format!("stripes_x_{end}"), stripe, "x", "rings", start, step));
        }
        let mut stripes_y = vec![];
        for (end, start, step) in [("lo", "0", "pitch"), ("hi", "width - wall", "-pitch")] {
            let stripe = b.box_(&format!("stripe_y_{end}"), ("0", "length"), ("0", "wall"), span);
            stripes_y.push(b.array(&format!("stripes_y_{end}"), stripe, "y", "rings", start, step));
        }
        // Where each end is the nearest side: a triangle on it, apex at the
        // 45 deg mitre lines' meeting point (outside the rectangle if need be).
        let near_x = [
            b.prism("near_x_lo", &pts![("0", "0"), ("width / 2", "width / 2"), ("0", "width")], "xy", span),
            b.prism(
                "near_x_hi",
                &pts![("length", "0"), ("length", "width"), ("length - width / 2", "width / 2")],
                "xy",
                span,
            ),
        ];
        let near_y = [
            b.prism("near_y_lo", &pts![("0", "0"), ("length", "0"), ("length / 2", "length / 2")], "xy", span),
            b.prism(
                "near_y_hi",
                &pts![("0", "width"), ("length / 2", "width - length / 2"), ("length", "width")],
                "xy",
                span,
            ),
        ];
        let mut all = vec![];
        for (a, stripes, near) in [("x", stripes_x, near_x), ("y", stripes_y, near_y)] {
            let st = b.fuse(&format!("stripes_{a}"), &stripes);
            let nr = b.fuse(&format!("near_{a}"), &near);
            all.push(b.common(&format!("sides_{a}"), &[st, nr]));
        }
        all.push(b.box_(
            "middle_line",
            ("long_x > 0 ? inset + wall : mid_lo", "long_x > 0 ? length - inset - wall : mid_lo + wall"),
            ("long_x > 0 ? mid_lo : inset + wall", "long_x > 0 ? mid_lo + wall : width - inset - wall"),
            span,
        ));
        all.push(interface(b, "bottom", ("bottom_gap", "wall_lo")));
        all.push(interface(b, "top", ("wall_hi", "height - interface_gap")));
        Ok(b.fuse("", &all))
    }
}

/// An interface layer over `span`: strips across the short side, in from
/// both ends along the long side, the middle strip, and a line round the
/// outside joining them.
fn interface(b: &mut Builder, side: &str, span: (&str, &str)) -> Node {
    // Each strip in x and y; the arrays run along whichever is the long side.
    let strip_x = ("0", "long_x > 0 ? line_w : length");
    let strip_y = ("0", "long_x > 0 ? width : line_w");
    let mut parts = vec![];
    for (end, start, step) in [("lo", "0", "strip_pitch"), ("hi", "long - line_w", "-strip_pitch")] {
        let strip = b.box_(&format!("{side}_strip_{end}"), strip_x, strip_y, span);
        let (sx, sy) = (format!("long_x > 0 ? {start} : 0"), format!("long_x > 0 ? 0 : {start}"));
        parts.push(b.grid(
            &format!("{side}_strips_{end}"),
            strip,
            &[("x", "long_x > 0 ? strips : 1", &sx, step), ("y", "long_x > 0 ? 1 : strips", &sy, step)],
        ));
    }
    parts.push(b.box_(
        &format!("{side}_strip_mid"),
        ("long_x > 0 ? strip_mid : 0", "long_x > 0 ? strip_mid + line_w : length"),
        ("long_x > 0 ? 0 : strip_mid", "long_x > 0 ? width : strip_mid + line_w"),
        span,
    ));
    // A line round the outside, joining the strips' ends.
    let out = b.box_(&format!("{side}_border_out"), ("0", "length"), ("0", "width"), span);
    let inner = b.box_(
        &format!("{side}_border_in"),
        ("line_w", "length - line_w"),
        ("line_w", "width - line_w"),
        ("-1", "height + 1"),
    );
    parts.push(b.cut(&format!("{side}_border"), out, &[inner]));
    b.fuse(&format!("{side}_interface"), &parts)
}
