//! Four fixed parameters define its shape, and aren't for changing: `width` 15, `angle`
//! 60, `tip_radius` 1 and `root_radius` 0.2. Its variable parameters are `length`,
//! `depth`, `base_depth`, `base_width` and `printer_width_offset`. The rail has no
//! tolerance. The full dimensioned specification, with the working, is
//! `rail15_spec.html`.
//!
//! **The width is 15.00 by design:** everything else is worked from it, and it is
//! measured where calipers measure it, between vertical tangents to the tip radii. It
//! doesn't depend on `depth` or on the root.
//!
//! The rail runs along x from 0 to `length`, centred on y = 0, its root at z = 0, its
//! tip at z = -`depth`, and its support above the root. A `rail15_housing` built at the
//! same origin sits around it, mated.
//!
//! The root radius is always there and always runs its full turn, into the support's
//! underside, so the support can't be left out: `base_depth` must be more than 0. With
//! `base_width` -1 the support is as wide as the root including its radius, so the
//! radius ends exactly at the support's edge. Otherwise `base_width` must be wider than
//! that. Whether `base_width` is negative is fixed when the part is built: rebuild
//! after changing its sign.
//!
//! `end_taper` is an option, 0 (off) by default: lead-ins at both ends, so the rail
//! finds its way into a housing. Over the last `end_taper` of its length the tapered
//! part shrinks by `end_taper`, normal to its faces, so at 45 degrees along x, the tip
//! radius going down to match. The support doesn't change. Between the lead-ins the
//! profile is exact, and that's where to measure the width. The choice of on or off is
//! fixed when the part is built: rebuild after changing it.
//!
//! `printer_width_offset` is added to the width in the model, half to each side, across
//! y only, so the depth, angle and radii stay exact. It isn't part of the fit. To set
//! it, print at 0, measure the width, and use 15 - measured.

use crate::primitive::{Page, Primitive, check, dim, grouped, named, param};
use crate::record::{Builder, Node, Points};
use crate::{Check, Error, Named, Param};

/// The fixed parameters: they define the shape and are not for changing.
pub fn fixed() -> Vec<Named> {
    vec![
        named("width", "15", "the outside width, between vertical tangents to the tip radii, what calipers read"),
        named("angle", "60", "the slope of the sides, flank to the tip face, deg"),
        named("tip_radius", "1", "the radius of the two tip corners"),
        named("root_radius", "0.2", "the radius of the two root corners"),
    ]
}

/// Worked in from the width.
pub fn shape() -> Vec<Named> {
    vec![
        named("t_tip", "tip_radius / tan(angle / 2)", "tip radius's tangent length"),
        named(
            "t_root",
            "root_radius / tan(angle / 2)",
            "root radius's tangent length, into a base wider than the root",
        ),
        named("tip_hw", "width / 2 + t_tip - tip_radius", "tip half-width, sharp"),
        named("root_hw", "tip_hw - depth / tan(angle)", "root half-width, sharp"),
        named("width_check", "2 * (tip_hw - t_tip + tip_radius)", "the width, worked back from the sharp corners"),
    ]
}

pub fn length() -> Param {
    param("length", "20", "along x")
}

pub fn depth() -> Param {
    param("depth", "4", "the depth of the tapered part, root to tip")
}

pub fn taper() -> Param {
    param(
        "end_taper",
        "0",
        "lead-ins at both ends: 0 none; otherwise how far the profile changes at the very end, normal to its faces, over the same length along x, so at 45 deg",
    )
}

pub fn rail() -> Vec<Param> {
    vec![
        length(),
        depth(),
        param("base_depth", "1", "the depth of the support on the root, up from it"),
        param(
            "base_width",
            "-1",
            "the width of the support; -1 (any negative): as wide as the root including its radius",
        ),
        taper(),
        param(
            "printer_width_offset",
            "0",
            "added to the width in the model, half to each side, so that the part prints at its design width; not part of the fit",
        ),
    ]
}

pub fn shape_checks() -> Vec<Check> {
    vec![
        check("length", "length must be positive"),
        check("0.000001 - abs(width_check - width)", "the tip radii don't come to the width"),
        check("root_hw + printer_width_offset / 2", "depth leaves no root"),
    ]
}

pub fn taper_checks() -> Vec<Check> {
    vec![
        check("end_taper >= end_taper * 0 ? 1 : 0", "end_taper can't be negative"),
        check("tip_radius - end_taper", "end_taper must be less than the tip radius"),
        check("length - 2 * end_taper", "length is too short for its two tapered ends"),
    ]
}

/// `expr`, a design half-width, as modelled on the +y side: moved out by
/// half the printer offset.
pub fn right(expr: &str) -> String {
    format!("({expr}) + printer_width_offset / 2")
}

/// The same on the -y side.
pub fn left(expr: &str) -> String {
    format!("-({})", right(expr))
}

/// The rail in (y, z) as modelled, from the tip's left corner anticlockwise,
/// the root at z = 0, the support `base_hw` to each side. `e` shrinks the
/// tapered part, normal to its faces; the support stays.
pub fn rail_points(base_hw: &str, e: &str) -> Points {
    let (tip_y, root_y) = (format!("tip_hw - ({e}) / tan(angle / 2)"), format!("root_hw - ({e}) / sin(angle)"));
    let (tip_z, tip_r) = (format!("-depth + ({e})"), format!("tip_radius - ({e})"));
    vec![
        vec![left(&tip_y), tip_z.clone(), tip_r.clone()],
        vec![right(&tip_y), tip_z, tip_r],
        vec![right(&root_y), "0".into(), "root_radius".into()],
        vec![right(base_hw), "0".into()],
        vec![right(base_hw), "base_depth".into()],
        vec![left(base_hw), "base_depth".into()],
        vec![left(base_hw), "0".into()],
        vec![left(&root_y), "0".into(), "root_radius".into()],
    ]
}

/// Loft sections for tapered ends: `points(e)` for each (e, x) of `ends`.
pub fn along(points: impl Fn(&str) -> Points, ends: &[(&str, &str)]) -> Vec<(Points, String)> {
    ends.iter().map(|(e, x)| (points(e), x.to_string())).collect()
}

/// The rail, `points(base, e)` its section, on a support `base` wide each
/// side: a loft with tapered ends when `end_taper` is over 0, else a prism.
pub fn rail_body(b: &mut Builder, points: fn(&str, &str) -> Points, base: &str, suffix: &str) -> Result<Node, Error> {
    b.choose(
        "end_taper > 0",
        |b| {
            let ends = [("end_taper", "0"), ("0", "end_taper"), ("0", "length - end_taper"), ("end_taper", "length")];
            Ok(b.loft(suffix, &along(|e| points(base, e), &ends), "yz"))
        },
        |b| Ok(b.prism(suffix, &points(base, "0"), "yz", ("0", "length"))),
    )
}

/// `body`, drawn on a support 1 wider each side, cut back to `base_hw`:
/// with `base_width` under 0 the root's radius ends exactly at the
/// support's edge, leaving no flat for the sketch.
pub fn trimmed(b: &mut Builder, body: Node, suffix: &str) -> Node {
    let (run, up) = (("-1", "length + 1"), ("0", "base_depth + 1"));
    let r = b.box_("trim_right", run, (right("base_hw"), right("base_hw + 2")), up);
    let l = b.box_("trim_left", run, (left("base_hw + 2"), left("base_hw")), up);
    b.cut(suffix, body, &[r, l])
}

#[derive(Debug)]
pub struct Rail15;

impl Primitive for Rail15 {
    fn page(&self) -> Page {
        Page {
            views: vec![
                dim(
                    "side",
                    "u",
                    ["0", "-width / 2", "tip_radius - depth"],
                    &[["0", "width / 2", "tip_radius - depth"]],
                    1.0,
                    "width",
                ),
                dim("side", "v", ["0", "-root_hw", "-depth"], &[["0", "-root_hw", "0"]], 1.0, "depth"),
                dim("side", "v", ["0", "base_hw", "0"], &[["0", "base_hw", "base_depth"]], -1.0, "base_depth"),
                dim(
                    "side",
                    "angle",
                    ["0", "tip_hw", "-depth"],
                    &[["0", "tip_hw - 3", "-depth"], ["0", "root_hw", "0"]],
                    2.5,
                    "angle",
                ),
                dim(
                    "side",
                    "a",
                    ["0", "width / 2 - tip_radius", "tip_radius - depth"],
                    &[["0", "width / 2", "tip_radius - depth"]],
                    0.0,
                    "tip_radius",
                ),
                // on the left flank, its leader up, clear of the angle
                dim(
                    "side",
                    "a",
                    ["0", "-(root_hw + t_root)", "-root_radius"],
                    &[["0", "-(root_hw + t_root)", "0"]],
                    0.0,
                    "root_radius",
                ),
                dim("front", "u", ["0", "0", "-depth"], &[["length", "0", "-depth"]], 1.0, "length"),
            ],
            fits: vec![("rail15_housing", "the rail slid into a housing built at the same origin")],
            ..Page::default()
        }
    }
    fn source(&self) -> &'static str {
        include_str!("rail15.rs")
    }
    fn derived_on_page(&self) -> bool {
        false
    }
    fn key(&self) -> &'static str {
        "rail15"
    }
    fn title(&self) -> &'static str {
        "15 mm rail"
    }
    fn params(&self) -> Vec<Param> {
        grouped(&[("Variable", &rail())])
    }
    fn fixed(&self) -> Vec<Named> {
        fixed()
    }
    fn derived(&self) -> Vec<Named> {
        let mut d = shape();
        d.push(named(
            "base_hw",
            "base_width < base_width * 0 ? root_hw + t_root : base_width / 2",
            "the support's half-width",
        ));
        d
    }
    fn checks(&self) -> Vec<Check> {
        let mut c = shape_checks();
        c.extend(taper_checks());
        c.extend([
            check(
                "(depth - end_taper) / sin(angle) - (tip_radius - end_taper) / tan(angle / 2) - t_root",
                "depth is too small for end_taper: the flanks are too short for their radii",
            ),
            check(
                "depth / sin(angle) - t_tip - t_root",
                "depth is too small: the flanks are too short for their radii",
            ),
            check("base_depth", "base_depth must be more than 0: the root radius needs the support"),
            check(
                "base_width < base_width * 0 ? 1 : base_width / 2 - root_hw - t_root",
                "base_width is narrower than the root and its radius",
            ),
        ]);
        c
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        b.choose(
            "base_width >= 0",
            |b| rail_body(b, rail_points, "base_hw", ""),
            |b| {
                let body = rail_body(b, rail_points, "base_hw + 1", "rail")?;
                Ok(trimmed(b, body, ""))
            },
        )
    }
}
