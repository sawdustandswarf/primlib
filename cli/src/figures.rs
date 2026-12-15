//! The pages' drawings as SVG, as `make_docs.py` draws them: a section
//! through an axis (`section_svg`), a plan or section of loops and lines
//! (`shape_svg`), and the dimensioned third angle views (`views_svg`).

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use crate::docs::{esc, num};
use crate::draw::P2;

thread_local! {
    /// One clip path id per section drawing.
    static CLIPS: Cell<usize> = const { Cell::new(0) };
    /// The parameters the drawing labelled by letter (`make_docs.LETTERED`).
    static LETTERED: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
}

/// The parameters labelled by letter since the last call, for the drawing's
/// table; clears them.
pub fn take_lettered() -> BTreeSet<String> {
    LETTERED.with(|l| std::mem::take(&mut *l.borrow_mut()))
}

/// How a layer is drawn: "self" (this part) or "mate".
fn layer(style: &str) -> (&'static str, &'static str) {
    if style == "mate" { ("var(--mate)", "var(--mate-edge)") } else { ("var(--solid)", "var(--edge)") }
}

/// A layer of a section: its points, its style, and the prefix of its
/// vertex numbers (None: not numbered).
pub type Layer<'a> = (&'a [P2], &'a str, Option<&'a str>);

/// A meridian section through the axis, each profile mirrored about it; or,
/// with `mirror` false, whole sections drawn as they are. `window` (r0, r1,
/// z0, z1) zooms in; `gap` (p, q, text) dimensions a gap.
pub fn section_svg(layers: &[Layer], window: Option<[f64; 4]>, gap: Option<(P2, P2, String)>, mirror: bool) -> String {
    let all = || layers.iter().flat_map(|(pts, ..)| pts.iter());
    let (r_lo, r_hi, z_lo, z_hi, scale) = match window {
        Some([r0, r1, z0, z1]) => (r0, r1, z0, z1, 360.0 / (r1 - r0).max(z1 - z0)),
        None => {
            let r_hi = all().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
            let r_lo = if mirror { -r_hi } else { all().map(|p| p[0]).fold(f64::INFINITY, f64::min) };
            let z_lo = all().map(|p| p[1]).fold(f64::INFINITY, f64::min);
            let z_hi = all().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max);
            let scale = (if mirror { 300.0 } else { 600.0 }) / (r_hi - r_lo).max(z_hi - z_lo);
            (r_lo, r_hi, z_lo, z_hi, scale)
        }
    };
    let pad = 44.0;
    let (w, h) = ((r_hi - r_lo) * scale + 2.0 * pad, (z_hi - z_lo) * scale + 2.0 * pad);
    let xy = |r: f64, z: f64| (pad + (r - r_lo) * scale, pad + (z_hi - z) * scale);
    let poly = |pts: &[P2], sign: f64| {
        pts.iter()
            .map(|p| {
                let (x, y) = xy(sign * p[0], p[1]);
                format!("{x:.2},{y:.2}")
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let cx = xy(0.0, 0.0).0;
    let clip = CLIPS.with(|c| {
        let n = c.get();
        c.set(n + 1);
        format!("clip{n}")
    });
    let mut out = format!(
        "<svg viewBox=\"0 0 {w:.0} {h:.0}\" width=\"{w:.0}\" role=\"img\" aria-label=\"section through the axis\"><clipPath id=\"{clip}\"><rect x=\"{}\" y=\"{}\" width=\"{:.2}\" height=\"{:.2}\"/></clipPath><g clip-path=\"url(#{clip})\">",
        pad / 2.0,
        pad / 2.0,
        w - pad,
        h - pad
    );
    for (pts, style, _) in layers {
        let (fill, stroke) = layer(style);
        for sign in if mirror { vec![1.0, -1.0] } else { vec![1.0] } {
            out.push_str(&format!(
                "<polygon points=\"{}\" fill=\"{fill}\" fill-opacity=\"0.85\" stroke=\"{stroke}\" stroke-width=\"1.5\" stroke-linejoin=\"round\"/>",
                poly(pts, sign)
            ));
        }
    }
    if mirror {
        out.push_str(&format!(
            "<line x1=\"{cx:.2}\" y1=\"0\" x2=\"{cx:.2}\" y2=\"{h:.2}\" stroke=\"var(--axis)\" stroke-dasharray=\"8 4 2 4\"/>"
        ));
        for (pts, style, prefix) in layers {
            let Some(prefix) = prefix else { continue };
            for (i, p) in pts.iter().enumerate() {
                let (x, y) = xy(p[0], p[1]);
                let colour = layer(style).1;
                out.push_str(&format!(
                    "<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"2.5\" fill=\"{colour}\"/><text x=\"{:.2}\" y=\"{:.2}\" font-size=\"11\" fill=\"{colour}\">{prefix}{i}</text>",
                    x + 6.0,
                    y - 5.0
                ));
            }
        }
    }
    if let Some((p, q, text)) = gap {
        let ((x1, y1), (x2, y2)) = (xy(p[0], p[1]), xy(q[0], q[1]));
        out.push_str(&format!(
            "<line x1=\"{x1:.2}\" y1=\"{y1:.2}\" x2=\"{x2:.2}\" y2=\"{y2:.2}\" stroke=\"var(--fg)\" stroke-width=\"1.5\"/><text x=\"{:.2}\" y=\"{:.2}\" font-size=\"13\" fill=\"var(--fg)\">{}</text>",
            x1.max(x2) + 8.0,
            (y1 + y2) / 2.0 + 4.0,
            esc(&text)
        ));
    }
    out.push_str("</g></svg>");
    out
}

/// An enlarged section around the gap a → b, dimensioned.
pub fn detail_figure(layers: &[Layer], d: f64, a: P2, b: P2, caption: &str, mirror: bool) -> String {
    let half = (6.0 * d).max(0.6);
    let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let window = [mid[0] - half, mid[0] + half, mid[1] - half, mid[1] + half];
    format!(
        "<p></p><figure>{}<figcaption>{caption}, {} mm square.</figcaption></figure>",
        section_svg(layers, Some(window), Some((a, b, format!("{} mm", num(d)))), mirror),
        num(2.0 * half)
    )
}

/// Filled groups of closed loops (each group one even-odd path), with thin
/// lines over them; (u, v), v up.
pub fn shape_svg(groups: &[Vec<Vec<P2>>], lines: &[Vec<P2>]) -> String {
    let (width, max_height) = (640.0, 420.0);
    let every = groups.iter().flatten().flatten().chain(lines.iter().flatten());
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for p in every {
        for i in 0..2 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    let scale = (width / (hi[0] - lo[0]).max(1e-9)).min(max_height / (hi[1] - lo[1]).max(1e-9));
    let pad = 16.0;
    let (w, h) = ((hi[0] - lo[0]) * scale + 2.0 * pad, (hi[1] - lo[1]) * scale + 2.0 * pad);
    let xy = |p: &P2| format!("{:.2},{:.2}", pad + (p[0] - lo[0]) * scale, pad + (hi[1] - p[1]) * scale);
    let mut out = format!("<svg viewBox=\"0 0 {w:.0} {h:.0}\" width=\"{w:.0}\" role=\"img\">");
    for group in groups {
        let d: Vec<String> =
            group.iter().map(|pts| format!("M {} Z", pts.iter().map(xy).collect::<Vec<_>>().join(" L "))).collect();
        out.push_str(&format!(
            "<path d=\"{}\" fill=\"var(--solid)\" fill-rule=\"evenodd\" stroke=\"var(--edge)\" stroke-width=\"1.5\" stroke-linejoin=\"round\"/>",
            d.join(" ")
        ));
    }
    for pts in lines {
        out.push_str(&format!(
            "<polyline points=\"{}\" fill=\"none\" stroke=\"var(--edge)\" stroke-width=\"0.8\"/>",
            pts.iter().map(xy).collect::<Vec<_>>().join(" ")
        ));
    }
    out.push_str("</svg>");
    out
}

/// Third angle projection (`.claude/skills/primlib-drawing`): each view's
/// (u, v) in model coordinates, seen along -(u × v). The front view looks
/// from the front (-y); the top view goes above it, the right side view to
/// its right.
pub const VIEWS: [(&str, [f64; 3], [f64; 3], &str); 3] = [
    ("front", [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], "FRONT VIEW"),
    ("top", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], "TOP VIEW"),
    ("side", [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], "RIGHT SIDE VIEW"),
];

/// The isometric view's (u, v): from the front, right and above.
pub const ISO: ([f64; 3], [f64; 3]) = (
    [std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2, 0.0],
    [-0.408_248_290_463_863_1, 0.408_248_290_463_863_1, 0.816_496_580_927_726_1],
);

/// Isometric views by where they're seen from (`make_docs.ISO_VIEWS`): the
/// usual one; one from +x, +y and above, looking into a corner whose walls
/// run towards -x and -y; and that one modified, seen from lower (25 degrees
/// above the horizontal, not 35.26), so faces sloping down and out aren't
/// edge on; and two from below, z still up the page, for a part whose
/// features face -z. Their (u, v), the words for it, and whether it's modified.
/// An isometric view's (u, v).
pub type IsoAxes = ([f64; 3], [f64; 3]);

pub const ISO_VIEWS: [(&str, IsoAxes, &str, bool); 5] = [
    ("+x-y", ISO, "from the front, right and above", false),
    (
        "+x+y",
        (
            [-std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2, 0.0],
            [-0.408_248_290_463_863_1, -0.408_248_290_463_863_1, 0.816_496_580_927_726_1],
        ),
        "from +x, +y and above",
        false,
    ),
    (
        "+x+y low",
        (
            [-std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2, 0.0],
            [-0.298_836_238_730_119_83, -0.298_836_238_730_119_83, 0.906_307_787_036_649_9],
        ),
        "from +x, +y and above, seen from 25° above the horizontal rather than isometric's 35.26°",
        true,
    ),
    // From below, z still up the page: for a part whose features face -z.
    (
        "+x-y below",
        (
            [std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2, 0.0],
            [0.408_248_290_463_863_1, -0.408_248_290_463_863_1, 0.816_496_580_927_726_1],
        ),
        "from the front, right and below",
        false,
    ),
    (
        "-x-y below",
        (
            [std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2, 0.0],
            [-0.408_248_290_463_863_1, -0.408_248_290_463_863_1, 0.816_496_580_927_726_1],
        ),
        "from the front, left and below",
        false,
    ),
];

/// Where the isometric view's light comes from.
const ISO_LIGHT: [f64; 3] = [-0.4, -0.6, 1.0];

// Line types after ISO 128, in drawing units (px): wide lines twice the
// width of narrow ones; dashes and chains in proportion to the line.
const LINE_VISIBLE: &str =
    "stroke=\"var(--fg)\" stroke-width=\"1.6\" stroke-linejoin=\"round\" stroke-linecap=\"round\"";
const LINE_HIDDEN: &str = "stroke=\"var(--fg)\" stroke-width=\"0.8\" stroke-dasharray=\"6 2\"";
const LINE_CENTRE: &str = "stroke=\"var(--fg)\" stroke-width=\"0.6\" stroke-dasharray=\"16 2.5 1.5 2.5\"";
const LINE_THIN: &str = "stroke=\"var(--fg)\" stroke-width=\"0.6\"";
/// Shading, where a view asks for it: the part, and the adjacent parts lighter.
const SHADE_SELF: &str = "color-mix(in srgb, var(--fg) 22%, var(--panel))";
const SHADE_PART: &str = "color-mix(in srgb, var(--fg) 9%, var(--panel))";
/// An adjacent part (ISO 128-2 type 05.1): long dash, two short dashes.
const LINE_PART: &str = "stroke=\"var(--fg)\" stroke-width=\"0.6\" stroke-dasharray=\"16 2.5 1.5 2.5 1.5 2.5\"";
const FONT: &str = "font-family=\"osifont, ISOCPEUR, 'DejaVu Sans', Arial, sans-serif\"";
const TEXT: f64 = 11.0; // lettering height
const ROW: f64 = 18.0; // from a view to its first dimension line, and between rows
const OVERSHOOT: f64 = 6.0; // a centre line past its feature
const VIEW_GAP: f64 = 40.0; // between views
const TITLE_ROOM: f64 = 22.0; // under each view, for its title
const BORDER: f64 = 4.0; // the border's inset
const MARGIN: f64 = 16.0; // inside the border
const BLOCK_W: f64 = 290.0; // the title block
const BLOCK_H: f64 = 74.0;
/// The datum origin symbol's radius on the views (px).
const ORIGIN_R: f64 = 6.0;
const LETTERS: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ"; // no I or O

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(u: [f64; 3], v: [f64; 3]) -> [f64; 3] {
    [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
}

fn view_axes(view: &str) -> ([f64; 3], [f64; 3]) {
    let (_, u, v, _) = VIEWS.iter().find(|(n, ..)| *n == view).expect("a view");
    (*u, *v)
}

fn uv(view: &str, p: [f64; 3]) -> P2 {
    let (u, v) = view_axes(view);
    [dot3(u, p), dot3(v, p)]
}

/// A dimension worked out: (view, kind, p1, p2s, at, label), points in
/// model coordinates.
pub type Dim = (String, String, [f64; 3], Vec<[f64; 3]>, f64, String);

/// An isometric dimension worked out: (p1, p2, side, at, label), points
/// and the side (a unit vector) in model coordinates.
/// (p1, p2, side, at, label, along): `along`, an axis to measure along only.
pub type IsoDim = ([f64; 3], [f64; 3], [f64; 3], f64, String, Option<[f64; 3]>);

/// One view's lines: (seen, hidden), each (u, v) polylines.
pub type ViewLines = (Vec<Vec<P2>>, Vec<Vec<P2>>);

/// A round feature's axis: (unit axis, its point nearest the origin, the
/// span along it from there, the largest radius).
pub type CentreAxis = ([f64; 3], [f64; 3], f64, f64, f64);

/// A dimension laid out in a view: (kind, its line's ends, the points it
/// measures, its label), in (u, v).
/// (kind, ends, roots, label, size: an angle's arc length, model units).
type Item<'a> = (&'a str, Vec<P2>, Vec<P2>, String, f64);

/// The dimensions laid out: each view's items, and its extent with them.
type Laid<'a> = (BTreeMap<&'a str, Vec<Item<'a>>>, BTreeMap<&'a str, [f64; 4]>);

/// A reference letter for each parameter on a page, in order
/// (`make_docs.letters_for`).
pub fn letters_for(names: &[String]) -> BTreeMap<String, String> {
    let abc: Vec<char> = LETTERS.chars().collect();
    names
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let l = if i < abc.len() { abc[i].to_string() } else { format!("{}{}", abc[i % abc.len()], i / abc.len()) };
            (n.clone(), l)
        })
        .collect()
}

/// ⌀ for a diameter, R for a radius measured from its centre.
fn prefix(kind: &str, name: &str) -> &'static str {
    if name.contains("diam") {
        "⌀"
    } else if kind == "a" && name.contains("radius") {
        "R"
    } else {
        ""
    }
}

/// A dimension's text: the parameter's name if it fits in `room` (px),
/// else its reference letter; ⌀ or R before it.
fn dim_label(kind: &str, name: &str, letters: Option<&BTreeMap<String, String>>, room: f64) -> String {
    let pre = prefix(kind, name);
    let text = if pre.is_empty() { name.to_string() } else { format!("{pre} {name}") };
    match letters.and_then(|l| l.get(name)) {
        Some(letter) if 0.6 * TEXT * text.chars().count() as f64 + 4.0 > room => {
            LETTERED.with(|l| l.borrow_mut().insert(name.to_string()));
            format!("{pre}{letter}")
        }
        _ => text,
    }
}

/// An ISO arrowhead marker: closed, filled, narrow.
fn arrow(id: &str, colour: &str) -> String {
    format!(
        "<marker id=\"{id}\" viewBox=\"0 0 10 10\" refX=\"10\" refY=\"5\" markerUnits=\"userSpaceOnUse\" markerWidth=\"9\" markerHeight=\"9\" orient=\"auto-start-reverse\"><path d=\"M 0 3.2 L 10 5 L 0 6.8 z\" fill=\"{colour}\"/></marker>"
    )
}

/// Text in the drawings' lettering.
fn text(x: f64, y: f64, s: &str, angle: f64, anchor: &str, size: f64, extra: &str) -> String {
    let turn = if angle != 0.0 { format!(" transform=\"rotate({angle:.1} {x:.2} {y:.2})\"") } else { String::new() };
    format!(
        "<text x=\"{x:.2}\" y=\"{y:.2}\" text-anchor=\"{anchor}\" font-size=\"{size}\" {FONT} fill=\"var(--fg)\"{extra}{turn}>{}</text>",
        esc(s)
    )
}

/// The angle (degrees) to write along a line, read from below or from the
/// right.
fn readable(x0: f64, y0: f64, x1: f64, y1: f64) -> f64 {
    let mut angle = (y1 - y0).atan2(x1 - x0).to_degrees();
    if angle >= 90.0 || angle < -90.0 {
        angle -= if angle > 0.0 { 180.0 } else { -180.0 };
    }
    angle
}

/// A dimension in px: extension lines from `roots` (a small gap off the
/// part, a little past the dimension line), the dimension line between
/// `ends` with an arrowhead at each, and `label` above it.
/// A dimension line from `a` to `b` in px, an arrowhead's tip on each end
/// (`make_docs.dim_line`). With no room for both heads between the ends,
/// the heads go outside, pointing in, and the line runs on out past them.
pub fn dim_line(a: (f64, f64), b: (f64, f64), style: &str, marker: &str, head: f64) -> String {
    let ((x0, y0), (x1, y1)) = (a, b);
    let length = (x1 - x0).hypot(y1 - y0);
    if length >= 2.0 * head + 2.0 {
        return format!(
            "<path d=\"M {x0:.2} {y0:.2} L {x1:.2} {y1:.2}\" fill=\"none\" {style} marker-start=\"url(#{marker})\" marker-end=\"url(#{marker})\"/>"
        );
    }
    let (dx, dy) = if length > 1e-9 { ((x1 - x0) / length, (y1 - y0) / length) } else { (1.0, 0.0) };
    let tail = head + 6.0;
    format!(
        "<path d=\"M {:.2} {:.2} L {x0:.2} {y0:.2}\" fill=\"none\" {style} marker-end=\"url(#{marker})\"/><path d=\"M {x0:.2} {y0:.2} L {x1:.2} {y1:.2}\" fill=\"none\" {style}/><path d=\"M {:.2} {:.2} L {x1:.2} {y1:.2}\" fill=\"none\" {style} marker-end=\"url(#{marker})\"/>",
        x0 - tail * dx,
        y0 - tail * dy,
        x1 + tail * dx,
        y1 + tail * dy
    )
}

fn linear(out: &mut String, roots: &[(f64, f64)], ends: [(f64, f64); 2], label: &str) {
    for (&(x0, y0), &(x1, y1)) in roots.iter().zip(&ends) {
        let length = (x1 - x0).hypot(y1 - y0);
        if length < 4.0 {
            continue;
        }
        let (dx, dy) = ((x1 - x0) / length, (y1 - y0) / length);
        out.push_str(&format!(
            "<path d=\"M {:.2} {:.2} L {:.2} {:.2}\" {LINE_THIN}/>",
            x0 + 2.0 * dx,
            y0 + 2.0 * dy,
            x1 + 3.0 * dx,
            y1 + 3.0 * dy
        ));
    }
    let [(x0, y0), (x1, y1)] = ends;
    out.push_str(&dim_line((x0, y0), (x1, y1), LINE_THIN, "vdim", 9.0));
    let angle = readable(x0, y0, x1, y1);
    let a = angle.to_radians();
    let (mx, my) = ((x0 + x1) / 2.0 + 3.0 * a.sin(), (y0 + y1) / 2.0 - 3.0 * a.cos());
    out.push_str(&text(mx, my, label, angle, "middle", TEXT, ""));
}

/// A radius in px: a line from the centre to the arc, an arrowhead on the
/// arc, on out to a short shelf and the label.
fn leader(out: &mut String, (x0, y0): (f64, f64), (x1, y1): (f64, f64), label: &str) {
    let length = (x1 - x0).hypot(y1 - y0).max(1e-9);
    let (dx, dy) = ((x1 - x0) / length, (y1 - y0) / length);
    let (kx, ky) = (x1 + 14.0 * dx, y1 + 14.0 * dy);
    let side = if dx >= 0.0 { 1.0 } else { -1.0 };
    out.push_str(&format!(
        "<path d=\"M {x0:.2} {y0:.2} L {x1:.2} {y1:.2}\" fill=\"none\" {LINE_THIN} marker-end=\"url(#vdim)\"/>"
    ));
    out.push_str(&format!(
        "<path d=\"M {x1:.2} {y1:.2} L {kx:.2} {ky:.2} H {:.2}\" fill=\"none\" {LINE_THIN}/>",
        kx + 8.0 * side
    ));
    out.push_str(&text(kx + 10.0 * side, ky + 4.0, label, 0.0, if side > 0.0 { "start" } else { "end" }, TEXT, ""));
}

/// The axes of the round features, from their whole circles (`circles`:
/// centre, unit normal, radius); coaxial circles share one
/// (`make_docs.centre_axes`).
pub fn centre_axes(circles: &[([f64; 3], [f64; 3], f64)]) -> Vec<CentreAxis> {
    let mut out: Vec<CentreAxis> = vec![];
    for &(p, n, r) in circles {
        let n = if n.iter().find(|x| x.abs() > 1e-9).is_some_and(|&x| x < 0.0) { n.map(|x| -x) } else { n };
        let t = dot3(p, n);
        let foot = [p[0] - n[0] * t, p[1] - n[1] * t, p[2] - n[2] * t];
        let near = |a: [f64; 3], b: [f64; 3], tol: f64| (0..3).all(|i| (a[i] - b[i]).abs() < tol);
        match out.iter_mut().find(|g| near(g.0, n, 1e-3) && near(g.1, foot, 1e-2)) {
            Some(g) => {
                g.2 = g.2.min(t);
                g.3 = g.3.max(t);
                g.4 = g.4.max(r);
            }
            None => out.push((n, foot, t, t, r)),
        }
    }
    out
}

/// The third angle projection symbol centred at (cx, cy) (px): a truncated
/// cone's end view on the left and its side view, narrow end towards it,
/// on the right, with their centre lines.
fn projection_symbol(cx: f64, cy: f64) -> String {
    let (big, small, half) = (8.0, 4.5, 18.0);
    let ex = cx - half + big;
    let (cone_l, cone_r) = (cx + half - 22.0, cx + half);
    format!(
        "<g fill=\"none\"><circle cx=\"{ex:.2}\" cy=\"{cy:.2}\" r=\"{big:.2}\" {LINE_THIN} stroke-width=\"1\"/><circle cx=\"{ex:.2}\" cy=\"{cy:.2}\" r=\"{small:.2}\" {LINE_THIN} stroke-width=\"1\"/><path d=\"M {cone_l:.2} {:.2} L {cone_r:.2} {:.2} L {cone_r:.2} {:.2} L {cone_l:.2} {:.2} Z\" {LINE_THIN} stroke-width=\"1\"/><path d=\"M {:.2} {cy:.2} H {:.2} M {ex:.2} {:.2} V {:.2}\" {LINE_THIN} stroke-dasharray=\"6 1.5 1 1.5\"/></g>",
        cy - small,
        cy - big,
        cy + big,
        cy + small,
        ex - big - 3.0,
        cone_r + 3.0,
        cy - big - 3.0,
        cy + big + 3.0
    )
}

/// The title block, its lower right corner at (right, bottom) (px): the
/// part's title and key, the units, and the projection symbol.
fn title_block(right: f64, bottom: f64, title: &str, key: &str) -> String {
    let (x0, y0) = (right - BLOCK_W, bottom - BLOCK_H);
    let (split, mid, low) = (x0 + BLOCK_W - 100.0, y0 + 30.0, y0 + 52.0);
    let mut out = format!(
        "<path d=\"M {x0:.2} {bottom:.2} V {y0:.2} H {right:.2} M {split:.2} {y0:.2} V {bottom:.2} M {x0:.2} {mid:.2} H {split:.2} M {x0:.2} {low:.2} H {split:.2}\" fill=\"none\" stroke=\"var(--fg)\" stroke-width=\"1.2\"/>"
    );
    // Smaller for a title too long for its row (bold capitals, wider than TEXT's).
    let size = 13f64.min((split - x0 - 16.0) / (0.68 * title.chars().count().max(1) as f64));
    out.push_str(&text(x0 + 8.0, y0 + 20.0, &title.to_uppercase(), 0.0, "start", size, " font-weight=\"700\""));
    out.push_str(&text(x0 + 8.0, low - 7.0, key, 0.0, "start", 10.0, ""));
    out.push_str(&text(split - 8.0, low - 7.0, "DIMENSIONS IN mm", 0.0, "end", 9.0, ""));
    out.push_str(&format!("<g class=\"approval\" data-x=\"{:.2}\" data-y=\"{:.2}\"></g>", x0 + 8.0, bottom - 7.0));
    out.push_str(&projection_symbol(split + 50.0, y0 + 18.0));
    out.push_str(&text(split + 50.0, bottom - 7.0, "3rd ANGLE PROJECTION", 0.0, "middle", 7.5, ""));
    out
}

/// What a drawing of views is of: its reference letters, and its title and
/// key for the title block.
pub struct Sheet<'a> {
    pub letters: Option<&'a BTreeMap<String, String>>,
    pub title: &'a str,
    pub key: &'a str,
    /// Where to draw the datum origin symbol, if at all (model coordinates).
    pub origin: Option<[f64; 3]>,
    /// The part's triangles (corners, outward normal) to tone the faces seen
    /// in each view with, the adjacent parts lighter, under everything else;
    /// none for no shading.
    pub shade: &'a [([[f64; 3]; 3], [f64; 3])],
}

/// The title block's approval filled in with `line` (`make_docs.approve`);
/// a drawing without a place for one as it was.
pub fn approve(svg: &str, line: &str) -> String {
    let open = "<g class=\"approval\" data-x=\"";
    let Some(i) = svg.find(open) else { return svg.to_string() };
    let end = svg[i..].find("></g>").map_or(svg.len(), |j| i + j + 5);
    let attrs = &svg[i + open.len()..end];
    let number = |s: &str| s.split('"').next().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
    let (x, y) = (number(attrs), attrs.split("data-y=\"").nth(1).map_or(0.0, number));
    format!("{}<g class=\"approval\">{}</g>{}", &svg[..i], text(x, y, line, 0.0, "start", 9.0, ""), &svg[end..])
}

/// The views in third angle projection (`make_docs.views_svg`): visible
/// edges wide, hidden ones dashed, the round features' centre lines,
/// `dims`, the views' titles, the border and the title block; a single
/// view alone, without titles, border or block.
/// The datum origin symbol at (ox, oy) on the drawing (primlib-drawing, "The
/// origin"): a circle quartered, the upper right and lower left quarters
/// filled (`make_docs.origin_symbol`).
fn origin_symbol(ox: f64, oy: f64) -> String {
    let r = ORIGIN_R;
    format!(
        "<path d=\"M {ox:.2} {oy:.2} H {:.2} A {r} {r} 0 0 0 {ox:.2} {:.2} Z M {ox:.2} {oy:.2} H {:.2} A {r} {r} 0 0 0 {ox:.2} {:.2} Z\" fill=\"var(--axis)\"/><circle cx=\"{ox:.2}\" cy=\"{oy:.2}\" r=\"{r}\" fill=\"none\" stroke=\"var(--axis)\" stroke-width=\"0.8\"/><path d=\"M {:.2} {oy:.2} H {:.2} M {ox:.2} {:.2} V {:.2}\" stroke=\"var(--axis)\" stroke-width=\"0.8\"/>",
        ox + r,
        oy - r,
        ox - r,
        oy + r,
        ox - r,
        ox + r,
        oy - r,
        oy + r
    )
}

pub fn views_svg(
    views: &BTreeMap<&str, ViewLines>,
    dims: &[Dim],
    axes: &[CentreAxis],
    sheet: &Sheet,
    width: f64,
    max_height: f64,
) -> String {
    let order: Vec<&str> = VIEWS.iter().map(|v| v.0).filter(|n| views.contains_key(n)).collect();
    let mut boxes: BTreeMap<&str, [f64; 4]> = BTreeMap::new();
    for &name in &order {
        let (seen, hidden) = &views[name];
        let pts: Vec<&P2> = seen.iter().chain(hidden).flatten().collect();
        boxes.insert(
            name,
            [
                pts.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min),
                pts.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max),
                pts.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min),
                pts.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max),
            ],
        );
    }
    // Adjacent parts are in the view: dimensions go beyond them too.
    for (view, kind, p1, p2, ..) in dims {
        if kind == "part"
            && let Some(b) = boxes.get_mut(view.as_str())
        {
            for q in std::iter::once(p1).chain(p2) {
                let [u, v] = uv(view, *q);
                *b = [b[0].min(u), b[1].max(u), b[2].min(v), b[3].max(v)];
            }
        }
    }
    let single = order.len() == 1;
    let base = if views.contains_key("front") { "front" } else { order[0] };
    let with = |other: &'static str| -> Vec<&str> {
        [base, other].into_iter().filter(|&n| n == base || (base == "front" && views.contains_key(n))).collect()
    };
    let (wide, tall) = (with("side"), with("top"));
    let inset = MARGIN + if single { 0.0 } else { BORDER };
    let titles = if single { 0.0 } else { TITLE_ROOM };
    let below = if single { 0.0 } else { BLOCK_H + 8.0 };

    // The dimensions laid out `step` (model units) a row.
    let lay = |step: f64| -> Laid {
        let mut items: BTreeMap<&str, Vec<Item>> = order.iter().map(|&n| (n, vec![])).collect();
        let mut ext = boxes.clone();
        for (view, kind, p1, p2, at, label) in dims {
            let view = order.iter().copied().find(|n| n == view).expect("a drawn view");
            let a = uv(view, *p1);
            let b = if kind == "angle" { a } else { p2.first().map_or(a, |q| uv(view, *q)) };
            let [u_lo, u_hi, v_lo, v_hi] = boxes[view];
            let e = ext.get_mut(view).expect("a box");
            let mut grow = |q: P2, du: f64, dv: f64| {
                e[0] = e[0].min(q[0] - du);
                e[1] = e[1].max(q[0] + du);
                e[2] = e[2].min(q[1] - dv);
                e[3] = e[3].max(q[1] + dv);
            };
            let list = items.get_mut(view).expect("a view");
            match kind.as_str() {
                "mark" | "line" => {
                    list.push((if kind == "mark" { "mark" } else { "line" }, vec![a, b], vec![], String::new(), 0.0))
                }
                "part" => {
                    let ends: Vec<P2> = std::iter::once(a).chain(p2.iter().map(|q| uv(view, *q))).collect();
                    for &q in &ends {
                        grow(q, 0.0, 0.0);
                    }
                    list.push(("part", ends, vec![], String::new(), 0.0));
                }
                "angle" => {
                    let legs: Vec<P2> = p2.iter().map(|q| uv(view, *q)).collect();
                    let t1 = (legs[0][1] - a[1]).atan2(legs[0][0] - a[0]);
                    let t2 = (legs[1][1] - a[1]).atan2(legs[1][0] - a[0]);
                    let pi = std::f64::consts::PI;
                    let sweep = (t2 - t1 + pi).rem_euclid(2.0 * pi) - pi;
                    let r = at * step;
                    let arc: Vec<P2> = (0..25)
                        .map(|i| {
                            let t = t1 + sweep * i as f64 / 24.0;
                            [a[0] + r * t.cos(), a[1] + r * t.sin()]
                        })
                        .collect();
                    for q in &arc {
                        grow(*q, 3.0 * step, step);
                    }
                    // Its label, out beyond the arc's middle (as drawn below).
                    let mid = arc[arc.len() / 2];
                    let far = [a[0] + 1.6 * (mid[0] - a[0]), a[1] + 1.6 * (mid[1] - a[1])];
                    grow(far, (0.6 * TEXT * label.chars().count() as f64 / 2.0 + 4.0) * step / ROW, step);
                    let mut roots = vec![a];
                    roots.extend(legs);
                    list.push(("angle", arc, roots, label.clone(), sweep.abs() * r));
                }
                _ => {
                    let ends = match kind.as_str() {
                        "u" => {
                            let line = if *at > 0.0 { v_lo - at * step } else { v_hi - at * step };
                            vec![[a[0], line], [b[0], line]]
                        }
                        "v" => {
                            let line = if *at > 0.0 { u_lo - at * step } else { u_hi - at * step };
                            vec![[line, a[1]], [line, b[1]]]
                        }
                        _ if prefix(kind, label) == "R" => {
                            // a leader: room for it and its text
                            let room = 32.0 + 0.6 * TEXT * format!("R {label}").chars().count() as f64;
                            grow(b, room / ROW * step, step);
                            vec![a, b]
                        }
                        _ => {
                            let (du, dv) = (b[0] - a[0], b[1] - a[1]);
                            let size = (du * du + dv * dv).sqrt();
                            let n = [-dv / size, du / size];
                            let o = at * step;
                            vec![[a[0] + n[0] * o, a[1] + n[1] * o], [b[0] + n[0] * o, b[1] + n[1] * o]]
                        }
                    };
                    for q in &ends {
                        grow(*q, step, step);
                    }
                    let k = match kind.as_str() {
                        "u" => "u",
                        "v" => "v",
                        _ => "a",
                    };
                    list.push((k, ends, vec![a, b], label.clone(), 0.0));
                }
            }
        }
        (items, ext)
    };
    let fit = |ext: &BTreeMap<&str, [f64; 4]>| -> f64 {
        let model_w: f64 = wide.iter().map(|n| ext[n][1] - ext[n][0]).sum();
        let model_h: f64 = tall.iter().map(|n| ext[n][3] - ext[n][2]).sum();
        ((width - 2.0 * inset - VIEW_GAP * (wide.len() - 1) as f64) / model_w)
            .min((max_height - 2.0 * inset - (VIEW_GAP + titles) * (tall.len() - 1) as f64 - titles - below) / model_h)
    };
    let extent = boxes.values().map(|b| (b[1] - b[0]).max(b[3] - b[2])).fold(0.0, f64::max);
    let (_, ext) = lay(0.06 * extent);
    let step = ROW / fit(&ext);
    let (items, ext) = lay(step);
    let scale = fit(&ext);

    let gap = VIEW_GAP / scale;
    let mut offset: BTreeMap<&str, P2> = BTreeMap::new();
    offset.insert(base, [0.0, 0.0]);
    if base == "front" && ext.contains_key("top") {
        offset.insert("top", [0.0, ext["front"][3] + gap + TITLE_ROOM / scale - ext["top"][2]]);
    }
    if base == "front" && ext.contains_key("side") {
        offset.insert("side", [ext["front"][1] + gap - ext["side"][0], 0.0]);
    }
    let fold =
        |f: &dyn Fn(&str) -> f64, init: f64, pick: fn(f64, f64) -> f64| order.iter().map(|n| f(n)).fold(init, pick);
    let u_lo = fold(&|n| ext[n][0] + offset[n][0], f64::INFINITY, f64::min);
    let u_hi = fold(&|n| ext[n][1] + offset[n][0], f64::NEG_INFINITY, f64::max);
    let v_lo = fold(&|n| ext[n][2] + offset[n][1], f64::INFINITY, f64::min);
    let v_hi = fold(&|n| ext[n][3] + offset[n][1], f64::NEG_INFINITY, f64::max);
    let mut w = (u_hi - u_lo) * scale + 2.0 * inset;
    if !single {
        w = w.max(BLOCK_W + 2.0 * BORDER + 40.0);
    }
    let h = (v_hi - v_lo) * scale + 2.0 * inset + titles + below;
    let place = |name: &str| {
        let [du, dv] = offset[name];
        move |p: P2| (inset + (p[0] + du - u_lo) * scale, inset + (v_hi - p[1] - dv) * scale)
    };
    let mut out = format!(
        "<svg viewBox=\"0 0 {w:.0} {h:.0}\" width=\"{w:.0}\" role=\"img\" aria-label=\"third angle projection\"><defs>{}</defs>",
        arrow("vdim", "var(--fg)")
    );
    if !single {
        out.push_str(&format!(
            "<rect x=\"{BORDER}\" y=\"{BORDER}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"none\" stroke=\"var(--fg)\" stroke-width=\"1.4\"/>",
            w - 2.0 * BORDER,
            h - 2.0 * BORDER
        ));
    }
    for &name in &order {
        let (seen, hidden) = &views[name];
        let xy = place(name);
        let pts = |ps: &[P2]| points(ps.iter().map(|&p| xy(p)));
        let (u, v) = view_axes(name);
        let wv = cross3(u, v);
        if !sheet.shade.is_empty() {
            // The adjacent parts toned lightly; the faces seen, darker.
            for (kind, ends, ..) in &items[name] {
                if *kind == "part" {
                    out.push_str(&format!(
                        "<polygon points=\"{}\" style=\"fill:{SHADE_PART};stroke:none\"/>",
                        pts(ends)
                    ));
                }
            }
            for (t, n) in sheet.shade {
                if dot3(*n, wv) > 1e-9 {
                    let tri: Vec<P2> = t.iter().map(|&p| uv(name, p)).collect();
                    out.push_str(&format!(
                        "<polygon points=\"{}\" style=\"fill:{SHADE_SELF};stroke:{SHADE_SELF}\" stroke-width=\"0.6\" stroke-linejoin=\"round\"/>",
                        pts(&tri)
                    ));
                }
            }
        }
        if let Some(o) = sheet.origin {
            // The origin first, behind everything: the datum origin symbol
            // (primlib-drawing, "The origin").
            let (ox, oy) = xy(uv(name, o));
            out.push_str(&origin_symbol(ox, oy));
        }
        // Centre lines of the round features: a cross where the axis points
        // at the viewer, a line along it where it lies across the view.
        let [b0, b1, b2, b3] = boxes[name];
        for &(n, foot, t_lo, t_hi, r) in axes {
            let (nu, nv, nw) = (dot3(n, u), dot3(n, v), dot3(n, wv));
            let c = uv(name, foot);
            if nw.abs() > 0.999 {
                let ((cx, cy), half) = (xy(c), r * scale + OVERSHOOT);
                if r * scale > 2.0 {
                    out.push_str(&format!(
                        "<path d=\"M {:.2} {cy:.2} H {:.2} M {cx:.2} {:.2} V {:.2}\" {LINE_CENTRE}/>",
                        cx - half,
                        cx + half,
                        cy - half,
                        cy + half
                    ));
                }
            } else if nw.abs() < 0.001 {
                let (mut t_lo, mut t_hi) = (t_lo, t_hi);
                if t_hi - t_lo < 1e-6 {
                    // one circle: across the part
                    let s: Vec<f64> =
                        [(b0, b2), (b0, b3), (b1, b2), (b1, b3)].iter().map(|&(p, q)| nu * p + nv * q).collect();
                    let at = nu * c[0] + nv * c[1];
                    t_lo = s.iter().copied().fold(f64::INFINITY, f64::min) - at;
                    t_hi = s.iter().copied().fold(f64::NEG_INFINITY, f64::max) - at;
                }
                let (x0, y0) = xy([c[0] + nu * t_lo, c[1] + nv * t_lo]);
                let (x1, y1) = xy([c[0] + nu * t_hi, c[1] + nv * t_hi]);
                let length = (x1 - x0).hypot(y1 - y0).max(1e-9);
                let (dx, dy) = ((x1 - x0) / length * OVERSHOOT, (y1 - y0) / length * OVERSHOOT);
                out.push_str(&format!(
                    "<path d=\"M {:.2} {:.2} L {:.2} {:.2}\" {LINE_CENTRE}/>",
                    x0 - dx,
                    y0 - dy,
                    x1 + dx,
                    y1 + dy
                ));
            }
        }
        for e in hidden {
            out.push_str(&format!("<polyline points=\"{}\" fill=\"none\" {LINE_HIDDEN}/>", pts(e)));
        }
        for e in seen {
            out.push_str(&format!("<polyline points=\"{}\" fill=\"none\" {LINE_VISIBLE}/>", pts(e)));
        }
        for (kind, ends, roots, label, size) in &items[name] {
            match *kind {
                "mark" => {
                    let ((cx, cy), r) = (xy(ends[0]), 0.7 * ROW);
                    out.push_str(&format!(
                        "<path d=\"M {:.2} {cy:.2} H {:.2} M {cx:.2} {:.2} V {:.2}\" {LINE_CENTRE}/>",
                        cx - r,
                        cx + r,
                        cy - r,
                        cy + r
                    ));
                }
                "line" => out.push_str(&format!("<polyline points=\"{}\" fill=\"none\" {LINE_CENTRE}/>", pts(ends))),
                "part" => out.push_str(&format!("<polyline points=\"{}\" fill=\"none\" {LINE_PART}/>", pts(ends))),
                "angle" => {
                    let vertex = roots[0];
                    for leg in &roots[1..] {
                        out.push_str(&format!(
                            "<polyline points=\"{}\" fill=\"none\" {LINE_THIN}/>",
                            pts(&[vertex, *leg])
                        ));
                    }
                    out.push_str(&format!(
                        "<polyline points=\"{}\" fill=\"none\" {LINE_THIN} marker-start=\"url(#vdim)\" marker-end=\"url(#vdim)\"/>",
                        pts(ends)
                    ));
                    let mid = ends[ends.len() / 2];
                    let far = [vertex[0] + 1.6 * (mid[0] - vertex[0]), vertex[1] + 1.6 * (mid[1] - vertex[1])];
                    let (tx, ty) = xy(far);
                    // Room for the name: the arc's length, or three rows on a short one.
                    let s = dim_label(kind, label, sheet.letters, (3.0 * ROW).max(size * scale));
                    out.push_str(&text(tx, ty + 4.0, &s, 0.0, "middle", TEXT, ""));
                }
                _ if prefix(kind, label) == "R" => {
                    let s = dim_label(kind, label, sheet.letters, 6.0 * ROW);
                    leader(&mut out, xy(roots[0]), xy(roots[1]), &s);
                }
                _ => {
                    let (p0, p1) = (xy(ends[0]), xy(ends[1]));
                    let room = (p1.0 - p0.0).hypot(p1.1 - p0.1) - 20.0;
                    let s = dim_label(kind, label, sheet.letters, room);
                    linear(&mut out, &[xy(roots[0]), xy(roots[1])], [p0, p1], &s);
                }
            }
        }
        if !single {
            let title = VIEWS.iter().find(|v| v.0 == name).expect("a view").3;
            let (tx, ty) = xy([(boxes[name][0] + boxes[name][1]) / 2.0, ext[name][2]]);
            out.push_str(&text(
                tx,
                ty + 17.0,
                title,
                0.0,
                "middle",
                11.0,
                " font-weight=\"700\" letter-spacing=\"0.5\"",
            ));
        }
    }
    if !single {
        out.push_str(&title_block(w - BORDER, h - BORDER, sheet.title, sheet.key));
    }
    out.push_str("</svg>");
    out
}

/// Points as an SVG list.
fn points(ps: impl Iterator<Item = (f64, f64)>) -> String {
    ps.map(|(x, y)| format!("{x:.2},{y:.2}")).collect::<Vec<_>>().join(" ")
}

/// A triangle seen in the isometric view: its depth (towards the viewer),
/// its tone (percent of the text colour), and its corners in (u, v).
type IsoFace<'a> = (f64, i64, [P2; 3], &'a str);

/// ' ' to '~', per 1000 em: Helvetica's advances (and Arial's, Liberation
/// Sans's), for a note's box to border its text (`make_docs.NOTE_ADVANCE`).
const NOTE_ADVANCE: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556, 556, 556, 556, 556,
    556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833,
    722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556,
    556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334,
    260, 334, 584,
];
/// A note's box round its text, each side (px), and its line pitch.
const NOTE_PAD: f64 = 6.0;
const NOTE_LINE: f64 = 14.0;

/// A note's line width (px), from the sans fonts' advances
/// (`make_docs._note_width`).
fn note_width(s: &str) -> f64 {
    let advance = |c: char| if (' '..='~').contains(&c) { NOTE_ADVANCE[c as usize - 32] as f64 } else { 556.0 };
    TEXT * s.chars().map(advance).sum::<f64>() / 1000.0
}

/// `note` broken between words into lines that fit a box of at most half
/// the drawing's `width` (and at least 180 px).
fn note_lines(note: &str, width: f64) -> Vec<String> {
    let room = (width / 2.0).max(180.0) - 2.0 * NOTE_PAD;
    let mut lines = vec![];
    let mut line = String::new();
    for word in note.split_whitespace() {
        if !line.is_empty() && note_width(&format!("{line} {word}")) > room {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// A note's box's height: the padding over the capitals and under the
/// descenders, and the lines between (`make_docs._note_height`).
fn note_height(note: &str, width: f64) -> f64 {
    2.0 * NOTE_PAD + 0.93 * TEXT + NOTE_LINE * (note_lines(note, width).len() as f64 - 1.0)
}

/// A note in a thin box bordering its text, its top `top` px down, its right
/// edge in from the drawing's right one (`width`), as a drawing's general
/// notes go; with `origin` (on the drawing), a leader from the box's top to
/// the origin symbol (`make_docs.note_box`).
fn note_box(note: &str, width: f64, top: f64, origin: Option<(f64, f64)>) -> String {
    let lines = note_lines(note, width);
    let bw = lines.iter().map(|l| note_width(l)).fold(0.0, f64::max) + 2.0 * NOTE_PAD;
    let (bx, h) = (width - 8.0 - bw, note_height(note, width));
    let mut out = format!(
        "<rect x=\"{bx:.2}\" y=\"{top:.2}\" width=\"{bw:.2}\" height=\"{h:.2}\" fill=\"none\" stroke=\"var(--fg)\" stroke-width=\"0.6\"/>"
    );
    for (i, l) in lines.iter().enumerate() {
        let y = top + NOTE_PAD + 0.72 * TEXT + NOTE_LINE * i as f64;
        out.push_str(&text(bx + NOTE_PAD, y, l, 0.0, "start", TEXT, ""));
    }
    if let Some((ox, oy)) = origin {
        let sx = ox.max(bx + NOTE_PAD).min(bx + bw - NOTE_PAD);
        let d = (ox - sx).hypot(oy - top).max(1e-9);
        let k = (d - ORIGIN_R - 1.0) / d; // the arrow's tip on the symbol's edge
        out.push_str(&format!(
            "<path d=\"M {sx:.2} {top:.2} L {:.2} {:.2}\" {LINE_THIN} fill=\"none\" marker-end=\"url(#vdim)\"/>",
            sx + (ox - sx) * k,
            top + (oy - top) * k
        ));
    }
    out
}
/// The pieces in isometric view from the front, right and above
/// (`make_docs.iso_svg`), drawn as the third angle views are: visible
/// edges (`seen`, in the view's (u, v)) wide over faces lightly toned,
/// `dims` dimensioned along the model's axes, the origin marked behind it all and the
/// local x, y and z axes beside it, and `note` (if any) in a box below,
/// on the right.
/// What an isometric drawing may add: a note in a box, and outlines in
/// phantom lines (model points).
#[derive(Default)]
pub struct Extras<'a> {
    pub note: &'a str,
    pub parts: &'a [Vec<[f64; 3]>],
    /// Areas (convex), cross hatched and outlined thin.
    pub hatch: &'a [Vec<[f64; 3]>],
    /// Cut faces: (loops, outward normal, colour (CSS) or `None`), filled,
    /// hatched even-odd and outlined thin, over the faces.
    pub cut: &'a [CutFace<'a>],
    /// Each triangle's piece (`owners`) toned in its colour (`colours`, CSS).
    pub colours: &'a [&'a str],
    pub owners: &'a [usize],
}

/// A cut face: its loops (model points), outward normal and colour.
pub type CutFace<'a> = (Vec<Vec<[f64; 3]>>, [f64; 3], Option<&'a str>);

/// Between hatching lines (px).
const HATCH: f64 = 4.0;

/// Thin lines at 45 degrees both ways across convex polygon `poly` (px),
/// `HATCH` apart: a section's hatching (ISO 128-50; `make_docs.cross_hatch`).
fn cross_hatch(poly: &[(f64, f64)]) -> String {
    let mut d = vec![];
    let n = poly.len();
    let h = std::f64::consts::FRAC_1_SQRT_2;
    for (nx, ny) in [(h, h), (h, -h)] {
        let cs: Vec<f64> = poly.iter().map(|&(x, y)| nx * x + ny * y).collect();
        let (lo, hi) = cs.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &c| (a.min(c), b.max(c)));
        let mut c = lo + HATCH / 2.0;
        while c < hi {
            let mut hits: Vec<(f64, f64)> = vec![];
            for i in 0..n {
                let ((x0, y0), (x1, y1)) = (poly[i], poly[(i + 1) % n]);
                let (c0, c1) = (cs[i], cs[(i + 1) % n]);
                if (c0 - c) * (c1 - c) <= 0.0 && c0 != c1 {
                    let t = (c - c0) / (c1 - c0);
                    hits.push((x0 + t * (x1 - x0), y0 + t * (y1 - y0)));
                }
            }
            if hits.len() >= 2 {
                hits.sort_by(|p, q| (p.0 * ny - p.1 * nx).total_cmp(&(q.0 * ny - q.1 * nx)));
                let ((ax, ay), (bx, by)) = (hits[0], hits[hits.len() - 1]);
                d.push(format!("M {ax:.2} {ay:.2} L {bx:.2} {by:.2}"));
            }
            c += HATCH;
        }
    }
    if d.is_empty() {
        String::new()
    } else {
        format!("<path d=\"{}\" fill=\"none\" stroke=\"var(--fg)\" stroke-width=\"0.4\"/>", d.join(" "))
    }
}

/// Thin lines at 45 degrees both ways across the area inside `loops` (px;
/// even-odd, so holes and concave outlines too), `HATCH` apart on lines
/// common to the drawing: a section's hatching (`make_docs.hatch_loops`).
fn hatch_loops(loops: &[Vec<(f64, f64)>]) -> String {
    let mut d = vec![];
    let h = std::f64::consts::FRAC_1_SQRT_2;
    for (nx, ny) in [(h, h), (h, -h)] {
        let cs: Vec<Vec<f64>> = loops.iter().map(|l| l.iter().map(|&(x, y)| nx * x + ny * y).collect()).collect();
        let (lo, hi) = cs.iter().flatten().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &c| (a.min(c), b.max(c)));
        if lo > hi {
            continue;
        }
        let mut k = (lo / HATCH).floor() + 1.0;
        while k * HATCH < hi {
            let c = k * HATCH;
            let mut hits: Vec<(f64, f64)> = vec![];
            for (l, lc) in loops.iter().zip(&cs) {
                let n = l.len();
                for i in 0..n {
                    let j = (i + n - 1) % n;
                    let ((x0, y0), (x1, y1)) = (l[j], l[i]);
                    let (c0, c1) = (lc[j], lc[i]);
                    if (c0 < c) != (c1 < c) {
                        let t = (c - c0) / (c1 - c0);
                        hits.push((x0 + t * (x1 - x0), y0 + t * (y1 - y0)));
                    }
                }
            }
            hits.sort_by(|p, q| (p.0 * ny - p.1 * nx).total_cmp(&(q.0 * ny - q.1 * nx)));
            for &[(ax, ay), (bx, by)] in hits.as_chunks::<2>().0 {
                d.push(format!("M {ax:.2} {ay:.2} L {bx:.2} {by:.2}"));
            }
            k += 1.0;
        }
    }
    if d.is_empty() {
        String::new()
    } else {
        format!("<path d=\"{}\" fill=\"none\" stroke=\"var(--fg)\" stroke-width=\"0.4\"/>", d.join(" "))
    }
}

pub fn iso_svg(
    tris: &[([[f64; 3]; 3], [f64; 3])],
    seen: &[Vec<P2>],
    dims: &[IsoDim],
    letters: Option<&BTreeMap<String, String>>,
    origin: [f64; 3],
    view: ([f64; 3], [f64; 3]),
    extras: &Extras,
) -> String {
    let (note, parts, hatch, cut) = (extras.note, extras.parts, extras.hatch, extras.cut);
    let (width, max_height, pad) = (520.0, 320.0, 24.0);
    let (u, v) = view;
    let w = cross3(u, v);
    // The light turned with the view.
    let light_dir = if view == ISO {
        ISO_LIGHT
    } else {
        let (u0, v0) = ISO;
        let w0 = cross3(u0, v0);
        let (a, b, c) = (dot3(ISO_LIGHT, u0), dot3(ISO_LIGHT, v0), dot3(ISO_LIGHT, w0));
        [0, 1, 2].map(|i| a * u[i] + b * v[i] + c * w[i])
    };
    let lnorm = dot3(light_dir, light_dir).sqrt();
    let mut faces: Vec<IsoFace> = vec![];
    for (k, (t, n)) in tris.iter().enumerate() {
        let colour = extras.owners.get(k).and_then(|&o| extras.colours.get(o)).copied().unwrap_or("var(--panel)");
        if dot3(*n, w) <= 1e-9 {
            continue; // facing away
        }
        let light = (dot3(*n, light_dir) / lnorm).max(0.0);
        let centre = [0, 1, 2].map(|i| (t[0][i] + t[1][i] + t[2][i]) / 3.0);
        let tone = (4.0 * (1.0 - light)).round() as i64 * 5;
        faces.push((dot3(centre, w), tone, t.map(|p| [dot3(p, u), dot3(p, v)]), colour));
    }
    faces.sort_by(|a, b| a.0.total_cmp(&b.0));
    let proj = |p: [f64; 3]| -> P2 { [dot3(p, u), dot3(p, v)] };
    type Placed = (Vec<P2>, Vec<P2>, String);
    let lay = |step: f64| -> (Vec<Placed>, [f64; 4], f64, f64) {
        let placed: Vec<Placed> = dims
            .iter()
            .map(|(p1, p2, side, at, label, along)| {
                let off = side.map(|s| s * at * step);
                let shift = |p: [f64; 3]| [p[0] + off[0], p[1] + off[1], p[2] + off[2]];
                let end2 = match along {
                    // Measured along that axis only: the line from p1's end
                    // on, as far as p2 goes that way.
                    Some(a) => {
                        let t = (0..3).map(|i| (p2[i] - p1[i]) * a[i]).sum::<f64>();
                        shift([p1[0] + t * a[0], p1[1] + t * a[1], p1[2] + t * a[2]])
                    }
                    None => shift(*p2),
                };
                (vec![proj(*p1), proj(*p2)], vec![proj(shift(*p1)), proj(end2)], label.clone())
            })
            .collect();
        let every: Vec<P2> = faces
            .iter()
            .flat_map(|f| f.2)
            .chain(std::iter::once([0.0, 0.0]))
            .chain(placed.iter().flat_map(|p| p.1.clone()))
            .chain(parts.iter().chain(hatch).chain(cut.iter().flat_map(|c| &c.0)).flatten().map(|&q| proj(q)))
            .collect();
        let b = [
            every.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min),
            every.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max),
            every.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min),
            every.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max),
        ];
        let margin = if dims.is_empty() { 0.0 } else { 2.0 * TEXT };
        let scale = ((width - 2.0 * pad - 2.0 * margin) / (b[1] - b[0]))
            .min((max_height - 2.0 * pad - 2.0 * margin) / (b[3] - b[2]));
        (placed, b, scale, margin)
    };
    let (_, _, scale, _) = lay(0.0);
    let (placed, [u_lo, u_hi, v_lo, v_hi], scale, margin) = lay(ROW / scale);
    let left = 56.0; // room for the axes
    let sw = (u_hi - u_lo) * scale + 2.0 * (pad + margin) + left;
    let mut sh = (v_hi - v_lo) * scale + 2.0 * (pad + margin);
    let xy = |p: P2| (left + pad + margin + (p[0] - u_lo) * scale, pad + margin + (v_hi - p[1]) * scale);
    let boxed = if note.is_empty() { String::new() } else { note_box(note, sw, sh, Some(xy(proj(origin)))) };
    if !note.is_empty() {
        sh += note_height(note, sw) + 8.0;
    }
    let pts = |ps: &[P2]| points(ps.iter().map(|&p| xy(p)));
    let mut out = format!(
        "<svg viewBox=\"0 0 {sw:.0} {sh:.0}\" width=\"{sw:.0}\" role=\"img\" aria-label=\"isometric view\"><defs>{}{}</defs>",
        arrow("vdim", "var(--fg)"),
        arrow("iso", "var(--axis)")
    );
    // The origin first, behind everything, as on the third angle views.
    let (ox, oy) = xy(proj(origin));
    out.push_str(&origin_symbol(ox, oy));
    for (_, tone, tri, colour) in &faces {
        let fill = format!("color-mix(in srgb, var(--fg) {tone}%, {colour})");
        out.push_str(&format!(
            "<polygon points=\"{}\" style=\"fill:{fill};stroke:{fill}\" stroke-width=\"0.8\" stroke-linejoin=\"round\"/>",
            pts(tri)
        ));
    }
    for e in seen {
        out.push_str(&format!("<polyline points=\"{}\" fill=\"none\" {LINE_VISIBLE}/>", pts(e)));
    }
    // Areas cross hatched (a cut face, say), outlined thin.
    for area in hatch {
        let flat: Vec<(f64, f64)> = area.iter().map(|&q| xy(proj(q))).collect();
        out.push_str(&cross_hatch(&flat));
        let ring = flat.iter().map(|(x, y)| format!("{x:.2},{y:.2}")).collect::<Vec<_>>().join(" ");
        out.push_str(&format!("<polygon points=\"{ring}\" fill=\"none\" {LINE_THIN}/>"));
    }
    // Cut faces, filled (over the faces, which sorting by depth may leave
    // showing through), hatched across all their loops, outlined thin.
    for (face, normal, colour) in cut {
        let loops: Vec<Vec<(f64, f64)>> = face.iter().map(|l| l.iter().map(|&q| xy(proj(q))).collect()).collect();
        let tone = (4.0 * (1.0 - (dot3(*normal, light_dir) / lnorm).max(0.0))).round() as i64 * 5;
        let fill = format!("color-mix(in srgb, var(--fg) {tone}%, {})", colour.unwrap_or("var(--panel)"));
        let d = loops
            .iter()
            .map(|l| format!("M {} Z", l.iter().map(|(x, y)| format!("{x:.2} {y:.2}")).collect::<Vec<_>>().join(" L ")))
            .collect::<Vec<_>>()
            .join(" ");
        out.push_str(&format!("<path d=\"{d}\" fill-rule=\"evenodd\" style=\"fill:{fill}\"/>"));
        out.push_str(&hatch_loops(&loops));
        for flat in &loops {
            let ring = flat.iter().map(|(x, y)| format!("{x:.2},{y:.2}")).collect::<Vec<_>>().join(" ");
            out.push_str(&format!("<polygon points=\"{ring}\" fill=\"none\" {LINE_THIN}/>"));
        }
    }
    // Outlines of other things (the surfaces a part meets, say) in phantom lines.
    for part in parts {
        let flat: Vec<P2> = part.iter().map(|&q| proj(q)).collect();
        out.push_str(&format!("<polyline points=\"{}\" fill=\"none\" {LINE_PART}/>", pts(&flat)));
    }
    for (roots, ends, label) in &placed {
        let (p0, p1) = (xy(ends[0]), xy(ends[1]));
        let s = dim_label("u", label, letters, (p1.0 - p0.0).hypot(p1.1 - p0.1) - 20.0);
        linear(&mut out, &[xy(roots[0]), xy(roots[1])], [p0, p1], &s);
    }
    // The note last, its leader over the part.
    out.push_str(&boxed);
    // The axes' directions beside the drawing.
    let (ox, oy) = (32.0, sh - 34.0);
    for (name, e) in [("x", [1.0, 0.0, 0.0]), ("y", [0.0, 1.0, 0.0]), ("z", [0.0, 0.0, 1.0])] {
        let (tx, ty) = (ox + 30.0 * dot3(e, u), oy - 30.0 * dot3(e, v));
        out.push_str(&format!(
            "<path d=\"M {ox:.2} {oy:.2} L {tx:.2} {ty:.2}\" stroke=\"var(--axis)\" stroke-width=\"0.8\" marker-end=\"url(#iso)\"/>"
        ));
        let (dx, dy) = (tx - ox, ty - oy);
        let k = 9.0 / dx.hypot(dy).max(1e-9);
        out.push_str(&format!(
            "<text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"middle\" font-size=\"11\" font-style=\"italic\" {FONT} fill=\"var(--axis)\">{name}</text>",
            tx + dx * k,
            ty + dy * k + 4.0
        ));
    }
    out.push_str("</svg>");
    out
}

/// A layer of loops: (loops, fill, stroke, dashed); a fill of "none" draws
/// them as open lines.
pub type Loops<'a> = (&'a [Vec<P2>], &'a str, &'a str, bool);

/// Loops in (u, v), v up, drawn in order (`make_docs.loops_svg`). `window`
/// (u0, u1, v0, v1) shows only that region, larger.
pub fn loops_svg(layers: &[Loops], window: Option<[f64; 4]>, width: f64) -> String {
    let all = || layers.iter().flat_map(|(loops, ..)| loops.iter().flatten());
    let [u_lo, u_hi, v_lo, v_hi] = window.unwrap_or_else(|| {
        [
            all().map(|p| p[0]).fold(f64::INFINITY, f64::min),
            all().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max),
            all().map(|p| p[1]).fold(f64::INFINITY, f64::min),
            all().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max),
        ]
    });
    let scale = (width / (u_hi - u_lo)).min(0.8 * width / (v_hi - v_lo));
    let pad = 16.0;
    let (w, h) = ((u_hi - u_lo) * scale + 2.0 * pad, (v_hi - v_lo) * scale + 2.0 * pad);
    let xy = |p: &P2| format!("{:.2},{:.2}", pad + (p[0] - u_lo) * scale, pad + (v_hi - p[1]) * scale);
    let clip = CLIPS.with(|c| {
        let n = c.get();
        c.set(n + 1);
        format!("clip{n}")
    });
    let mut out = format!(
        "<svg viewBox=\"0 0 {w:.0} {h:.0}\" width=\"{w:.0}\" role=\"img\"><clipPath id=\"{clip}\"><rect x=\"{}\" y=\"{}\" width=\"{:.2}\" height=\"{:.2}\"/></clipPath><g clip-path=\"url(#{clip})\">",
        pad / 2.0,
        pad / 2.0,
        w - pad,
        h - pad
    );
    for (loops, fill, stroke, dashed) in layers {
        let end = if *fill == "none" { "" } else { " Z" };
        let d: Vec<String> =
            loops.iter().map(|l| format!("M {}{end}", l.iter().map(xy).collect::<Vec<_>>().join(" L "))).collect();
        let dash = if *dashed { " stroke-dasharray=\"4 3\"" } else { "" };
        out.push_str(&format!(
            "<path d=\"{}\" fill=\"{fill}\" fill-opacity=\"0.85\" fill-rule=\"evenodd\" stroke=\"{stroke}\" stroke-width=\"1.3\" stroke-linejoin=\"round\"{dash}/>",
            d.join(" ")
        ));
    }
    out.push_str("</g></svg>");
    out
}
