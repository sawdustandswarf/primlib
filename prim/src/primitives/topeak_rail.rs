//! The tongue that slides in a Topeak rack. Eight fixed parameters define its shape,
//! and aren't for changing. Its variable parameters are `length`, `base_depth`,
//! `base_width`, `end_taper` and `printer_width_offset`. The rail has no tolerance. The
//! full dimensioned specification, with the working, is `topeak_rail_spec.html`.
//!
//! **The width is 61.40, what the print should measure.** A PETG piece modelled at 61.6
//! printed at 61.4 and fits a real rack, a whisker tight. So the default
//! `printer_width_offset` is 0.2, and the default model is 61.6.
//!
//! The width is measured where calipers measure it, between vertical tangents to the
//! tip radii, and everything else is worked from it.
//!
//! The rail runs along x from 0 to `length`, centred on y = 0, its root at z = 0, its
//! tip at z = -`depth`, and its support above the root. A `topeak_rail_housing` built
//! at the same origin sits around it, mated.
//!
//! The root radius always runs its full turn, into the support's underside, so the
//! support can't be left out: `base_depth` must be more than 0. With `base_width` -1
//! the support is as wide as the root including its radius, so the radius ends exactly
//! at the support's edge. Otherwise `base_width` must be wider than that. Whether
//! `base_width` is negative is fixed when the part is built: rebuild after changing its
//! sign.
//!
//! `end_taper` is an option, 0 (off) by default: lead-ins at both ends. Over the last
//! `end_taper` of its length the tongue shrinks by `end_taper`, normal to its faces, so
//! at 45 degrees along x, the groove opening with it and the tip radius going down to
//! match. The support doesn't change. The choice of on or off is fixed when the part is
//! built: rebuild after changing it.
//!
//! `printer_width_offset` is added to the width in the model, half to each side, across
//! y only, so the depth, angle and radii stay exact. The groove doesn't move. For
//! another printer or filament, print at 0, measure the width, and use `width` -
//! measured.

use super::box_edge::away;
use super::rail15::{left, length, rail_body, right, shape, shape_checks, taper, taper_checks, trimmed};
use crate::primitive::{Page, Primitive, check, dim, grouped, named, param};
use crate::record::{Builder, Node, Points};
use crate::{Check, Error, Named, Param};

/// The fixed parameters: they define the shape and are not for changing.
pub fn fixed() -> Vec<Named> {
    vec![
        named(
            "width",
            "61.4",
            "the outside width, between vertical tangents to the tip radii, what calipers read on the print",
        ),
        named("angle", "60", "the slope of the sides, flank to the tip face, deg"),
        named("depth", "6.35", "the depth of the tongue, root to tip (1/4\", set by the rack)"),
        named("tip_radius", "0.7", "the radius of the two tip corners"),
        named("root_radius", "1", "the radius of the two root corners"),
        named("groove_width", "19.95", "the width of the centre groove at the tip face"),
        named("groove_depth", "1.2", "the depth of the centre groove, up from the tip face"),
        named("groove_angle", "45", "the slope of the groove's sides to the tip face, deg"),
    ]
}

fn rail() -> Vec<Param> {
    vec![
        length(),
        param("base_depth", "2", "the depth of the support on the root, up from it"),
        param(
            "base_width",
            "-1",
            "the width of the support; -1 (any negative): as wide as the root including its radius",
        ),
        taper(),
        param(
            "printer_width_offset",
            "0.2",
            "added to the width in the model, half to each side, so that the part prints at its design width; 0.2 is PETG on the test printer, standing on end; not part of the fit",
        ),
    ]
}

fn screws() -> Vec<Param> {
    vec![
        param(
            "screws",
            "0",
            "1 for two rows of countersunk holes up through the tongue, heads in the tip face, to screw it to a panel; 0 for none",
        ),
        param("screw_y", "18.4", "each row's line off the centre line, along y"),
        param("drill_inset", "6", "the rows' first and last holes from the ends, along x"),
        param("nominal_spacing", "30", "the longest pitch along a row"),
        param("min_spacing", "7", "under this between the end holes, a single middle hole"),
        param("screw_r", "1.4", "screw hole radius"),
        param("head_r", "2.75", "countersink radius at the tip face"),
        param("head_h", "2.7", "countersink depth, up from the tip face"),
    ]
}

fn screw_checks() -> Vec<Check> {
    vec![
        check("screw_y - head_r - groove_width / 2", "the screw heads break into the groove (screw_y)"),
        check("tip_hw - t_tip - screw_y - head_r", "the screw heads break out of the tip face (screw_y)"),
        check("root_hw - screw_y - screw_r", "the screw holes break out of the tongue's flanks (screw_y)"),
        check("head_r - screw_r", "head_r must be more than screw_r"),
        check("depth - head_h", "the countersink is deeper than the tongue"),
        check("span", "length is too short for drill_inset"),
    ]
}

pub fn groove_check() -> Check {
    check(
        "tip_hw - t_tip - groove_width / 2 - end_taper",
        "the groove and the tip radii leave no tip face between them",
    )
}

/// The groove's four corners, in (y, z) from the left, its faces moved `g`
/// normal to themselves towards the centre: `g` = -e opens the rail's groove
/// for a lead-in; `g` = clearance gives the housing's guide.
pub fn groove_points(g: &str) -> Points {
    let foot_y = format!("groove_width / 2 + ({g}) / tan(groove_angle) - ({g}) / sin(groove_angle)");
    let top_y = format!("groove_width / 2 - (groove_depth - ({g})) / tan(groove_angle) - ({g}) / sin(groove_angle)");
    let (foot_z, top_z) = (format!("-depth - ({g})"), format!("-depth + groove_depth - ({g})"));
    vec![
        vec![format!("-({foot_y})"), foot_z.clone()],
        vec![format!("-({top_y})"), top_z.clone()],
        vec![top_y, top_z],
        vec![foot_y, foot_z],
    ]
}

/// The rail in (y, z) as modelled, from the tip's left corner anticlockwise,
/// the root at z = 0, the support `base_hw` to each side. `e` shrinks the
/// tongue, normal to its faces; the support stays.
fn rail_points(base_hw: &str, e: &str) -> Points {
    let (tip_y, root_y) = (format!("tip_hw - ({e}) / tan(angle / 2)"), format!("root_hw - ({e}) / sin(angle)"));
    let (tip_z, tip_r) = (format!("-depth + ({e})"), format!("tip_radius - ({e})"));
    let mut out = vec![vec![left(&tip_y), tip_z.clone(), tip_r.clone()]];
    out.extend(groove_points(&format!("-({e})")));
    out.extend([
        vec![right(&tip_y), tip_z, tip_r],
        vec![right(&root_y), "0".into(), "root_radius".into()],
        vec![right(base_hw), "0".into()],
        vec![right(base_hw), "base_depth".into()],
        vec![left(base_hw), "base_depth".into()],
        vec![left(base_hw), "0".into()],
        vec![left(&root_y), "0".into(), "root_radius".into()],
    ]);
    out
}

/// The two rows of countersunk holes, up from the tip face through the
/// tongue and support, as one tool. With `screws` 0 they sit far off and cut
/// nothing. The names of the rail's length, the rows' inset, holes per row
/// and span may be given (`rail_end` cuts its tongue's rows again).
pub fn screw_rows(b: &mut Builder, length: &str, inset: &str, holes: &str, span: &str) -> Node {
    let y = format!("screw_y + {}", away("screws"));
    let (tip, top) = ("-depth", "base_depth + 1");
    let mut parts = vec![];
    for (k, c) in [("lo", format!("-({y})")), ("hi", y.clone())] {
        parts.push(b.cylinder(&format!("hole_{k}_shank"), "z", ("0", &c), "screw_r", (format!("{tip} - 1"), top)));
        parts.push(b.cylinder(&format!("hole_{k}_bore"), "z", ("0", &c), "head_r", (format!("{tip} - 1"), tip)));
        parts.push(b.cone(
            &format!("hole_{k}_head"),
            "z",
            ("0", &c),
            "head_r",
            "screw_r",
            (tip.to_string(), format!("{tip} + head_h")),
        ));
    }
    let hole = b.fuse("hole", &parts);
    let step = format!("{holes} > 1 ? {span} / ({holes} - 1) : 0");
    let first = format!("{holes} > 1 ? {inset} : {length} / 2");
    b.array("holes", hole, "x", holes, first, step)
}

#[derive(Debug)]
pub struct TopeakRail;

impl Primitive for TopeakRail {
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
                dim("front", "u", ["0", "0", "-depth"], &[["length", "0", "-depth"]], 1.0, "length"),
            ],
            fits: vec![("topeak_rail_housing", "the rail slid into a housing built at the same origin")],
            ..Page::default()
        }
    }
    fn source(&self) -> &'static str {
        include_str!("topeak_rail.rs")
    }
    fn derived_on_page(&self) -> bool {
        false
    }
    fn key(&self) -> &'static str {
        "topeak_rail"
    }
    fn title(&self) -> &'static str {
        "Topeak rail"
    }
    fn params(&self) -> Vec<Param> {
        grouped(&[("Variable", &rail()), ("Screws", &screws())])
    }
    fn fixed(&self) -> Vec<Named> {
        fixed()
    }
    fn derived(&self) -> Vec<Named> {
        let mut d = shape();
        d.extend([
            named(
                "base_hw",
                "base_width < base_width * 0 ? root_hw + t_root : base_width / 2",
                "the support's half-width",
            ),
            named("span", "length - 2 * drill_inset", "between the end holes"),
            named("holes", "span < min_spacing ? 1 : ceil(span / nominal_spacing) + 1", "holes per row"),
        ]);
        d
    }
    fn checks(&self) -> Vec<Check> {
        let mut c = shape_checks();
        c.extend(taper_checks());
        c.push(groove_check());
        c.extend([
            check("base_depth", "base_depth must be more than 0: the root radius needs the support"),
            check(
                "base_width < base_width * 0 ? 1 : base_width / 2 - root_hw - t_root",
                "base_width is narrower than the root and its radius",
            ),
        ]);
        c.extend(screw_checks());
        c
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let body = b.choose(
            "base_width >= 0",
            |b| rail_body(b, rail_points, "base_hw", "rail"),
            |b| {
                let body = rail_body(b, rail_points, "base_hw + 1", "rail")?;
                Ok(trimmed(b, body, "trimmed"))
            },
        )?;
        let rows = screw_rows(b, "length", "drill_inset", "holes", "span");
        Ok(b.cut("", body, &[rows]))
    }
}
