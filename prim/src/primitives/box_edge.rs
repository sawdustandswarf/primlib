//! One length of the edge along which two panels of a box meet. The section is an L: a
//! `skin` over each panel's outside, a web `panel_gap` wide between the panels' edges,
//! and a `bevel` across the outside corner. The panels drop into the two rebates and are
//! screwed through the skin.
//!
//! **Frame:** the inside corner at the origin, the walls towards -x and -y, the edge
//! along +z from 0 to `length`. Each panel's inner face is on x = 0 or y = 0.
//!
//! **Screws:** two rows of countersunk holes go through the skins, one per panel, on the
//! line `inset` (`panel_gap` + `drill_inset`) from the inside corner, from `drill_inset`
//! from one end to `drill_inset` from the other, at no more than `nominal_spacing`.
//! `holes_x` and `holes_y` turn either row off (0), for a wall left too thin for the
//! countersinks, say.
//!
//! **Chamfer:** the small `chamfer` is part of the shape, not a feature picked from its
//! edges, so nothing can lose it when a size changes. Its faces are on every outward
//! square edge along the section and all round both ends.
//!
//! **Glue line:** with `glue` above 0, the faces that hold the panels are cut back by
//! `glue`, leaving two ridges `glue_ridge` wide on each face, along the edge. The panels
//! sit on the ridges, exactly where they sit with no glue, so no other size changes, and
//! the pockets between them are the glue line. They're open at both ends, so glue and
//! air can get out. Their sides are at 45 degrees.
//!
//! **Relief:** with `relief` above 0, the -x wall's outside face is cut back by `relief`
//! over the whole section and length, for something to pass beneath it, with the small
//! chamfers carried round the new face.

use crate::primitive::{Page, Primitive, check, dim, grouped, iso_dim, iso_dim_along, named, param};
use crate::record::{Builder, Node, Points};
use crate::{Check, Error, Named, Param};

pub fn section() -> Vec<Param> {
    vec![
        param("panel_t", "6.5", "the panels' thickness"),
        param("skin", "5", "the wall over the panels' outsides"),
        param("panel_gap", "3", "the web's width: how far the panels stop short of the inside corner"),
        param("size", "27", "across the section, each way, from the outside face"),
        param("bevel", "15", "the width of the big 45 degree bevel across the outside corner"),
        param("chamfer", "0.5", "the small 45 degree chamfer on the outward square edges"),
        param("glue", "0", "the glue line's thickness: how deep the pockets are behind the ridges; 0 for none"),
        param("glue_ridge", "0.6", "the width of the ridges that hold a panel off the pockets' floor"),
        param(
            "relief",
            "0",
            "the -x wall's outside face cut back by this, across the whole section, its small chamfers carried round; 0 for none",
        ),
    ]
}

pub fn screws() -> Vec<Param> {
    vec![
        param(
            "drill_inset",
            "6",
            "the screw rows' first and last holes from the ends, and the rows' line from the panel's edge",
        ),
        param("nominal_spacing", "30", "the longest pitch along a row"),
        param("min_spacing", "7", "under this between the end holes, a single middle hole"),
        param("screw_r", "1.4", "screw hole radius"),
        param("head_r", "2.75", "countersink radius at the outside face"),
        param("head_h", "2.7", "countersink depth"),
        param("screw_len", "20", "the hole tool's length from the outside face"),
        param("holes_x", "1", "1 for the row through the -x wall, 0 for none"),
        param("holes_y", "1", "1 for the row through the -y wall, 0 for none"),
    ]
}

/// The panels' outside faces from the inside corner.
pub const OUT: &str = "(panel_t + skin)";

pub fn root2() -> f64 {
    2f64.sqrt()
}

/// The section as lines, in order round the outline: each ((nx, ny), d), the
/// inside where nx * x + ny * y < d. `size` is the outside width; the inside
/// corner at the origin, the walls towards -x and -y.
fn section_lines(size: &str) -> Vec<((f64, f64), String)> {
    let reach = format!("(({size}) - {OUT})");
    let c = "chamfer";
    let b = format!("(bevel / {:.10})", root2());
    let s = 1.0 / root2();
    vec![
        ((0.0, 1.0), "0".into()),
        ((s, s), format!("((panel_gap - {c}) * {s:.10})")),
        ((1.0, 0.0), "panel_gap".into()),
        ((0.0, 1.0), "(-panel_t)".into()),
        ((s, s), format!("(({reach} - panel_t - {c}) * {s:.10})")),
        ((1.0, 0.0), reach.clone()),
        ((s, -s), format!("(({reach} + {OUT} - {c}) * {s:.10})")),
        ((0.0, -1.0), OUT.into()),
        ((-s, -s), format!("((2 * {OUT} - {b}) * {s:.10})")),
        ((-1.0, 0.0), OUT.into()),
        ((-s, s), format!("(({reach} + {OUT} - {c}) * {s:.10})")),
        ((0.0, 1.0), reach.clone()),
        ((s, s), format!("(({reach} - panel_t - {c}) * {s:.10})")),
        ((1.0, 0.0), "(-panel_t)".into()),
        ((0.0, 1.0), "panel_gap".into()),
        ((s, s), format!("((panel_gap - {c}) * {s:.10})")),
        ((1.0, 0.0), "0".into()),
    ]
}

/// The section's corners, every face moved `inset` inwards: each where two
/// neighbouring lines meet.
pub fn section_points(size: &str, inset: &str) -> Points {
    let lines = section_lines(size);
    let n = lines.len();
    (0..n)
        .map(|k| {
            let (((a1, b1), d1), ((a2, b2), d2)) = (&lines[k], &lines[(k + 1) % n]);
            let det = a1 * b2 - a2 * b1;
            let (e1, e2) = (format!("({d1} - ({inset}))"), format!("({d2} - ({inset}))"));
            vec![
                format!("({e1} * ({b2:.10}) - {e2} * ({b1:.10})) / ({det:.10})"),
                format!("({e2} * ({a1:.10}) - {e1} * ({a2:.10})) / ({det:.10})"),
            ]
        })
        .collect()
}

/// The section along the normal of `plane` ("xy" along z; "yz" along x; "zx"
/// along y), from `start` to `end`, the far end chamfered all round, and the
/// near end too if `near_chamfer`.
pub fn swept(
    b: &mut Builder,
    suffix: &str,
    size: &str,
    plane: &str,
    start: &str,
    end: &str,
    near_chamfer: bool,
) -> Node {
    let (full, shrunk) = (section_points(size, "0"), section_points(size, "chamfer"));
    let mut sections = if near_chamfer {
        vec![(shrunk.clone(), start.to_string()), (full.clone(), format!("({start}) + chamfer"))]
    } else {
        vec![(full.clone(), start.to_string())]
    };
    sections.push((full, format!("({end}) - chamfer")));
    sections.push((shrunk, end.to_string()));
    b.loft(suffix, &sections, plane)
}

/// A cut tool for a glue pocket in a face that holds a panel: its section in
/// `plane` runs from `lo` to `hi` across the face, on the face's plane `face`,
/// `glue` deep, its sides at 45 degrees. `flip` swaps the section's two
/// coordinates. With no glue the tool sits far away, cutting nothing.
pub fn glue_pocket(
    b: &mut Builder,
    suffix: &str,
    plane: &str,
    (lo, hi, face): (&str, &str, &str),
    along: (&str, &str),
    flip: bool,
) -> Node {
    let glue = "glue";
    let at = format!("(({face}) + ({glue} > 0 ? 0 : 1000))");
    let deep = format!("({glue} > 0 ? {glue} : 0.01)");
    let corners = [
        (format!("({lo})"), at.clone()),
        (format!("({hi})"), at.clone()),
        (format!("({hi}) - {deep}"), format!("{at} - {deep}")),
        (format!("({lo}) + {deep}"), format!("{at} - {deep}")),
    ];
    let pts: Points = corners.into_iter().map(|(u, v)| if flip { vec![v, u] } else { vec![u, v] }).collect();
    b.prism(suffix, &pts, plane, along)
}

/// A countersunk hole tool along +`axis`, its head at the outside face.
pub fn screw(b: &mut Builder, suffix: &str, axis: &str, centre: (&str, &str)) -> Node {
    let shank = b.cylinder(
        &format!("{suffix}_shank"),
        axis,
        centre,
        "screw_r",
        (format!("-{OUT}"), format!("-{OUT} + screw_len")),
    );
    let head = b.cone(
        &format!("{suffix}_head"),
        axis,
        centre,
        "head_r",
        "screw_r",
        (format!("-{OUT}"), format!("-{OUT} + head_h")),
    );
    b.fuse(suffix, &[shank, head])
}

/// The relief as flat cuts: the -x wall's face, and 45 degree chamfers where
/// it meets the two ends and the wall's own end. With `relief` 0 they sit far
/// off and cut nothing.
fn relief_cuts(b: &mut Builder) -> Vec<Node> {
    let s = 1.0 / root2();
    let face = format!("({OUT} - relief + (relief > 0 ? 0 : 1000))");
    let size = "(2 * length + 2 * size + 100)";
    vec![
        b.beyond("relief_face", [-1.0, 0.0, 0.0], &face, size),
        b.beyond("relief_start", [-s, 0.0, -s], format!("(({face}) - chamfer) * {s:.10}"), size),
        b.beyond("relief_end", [-s, 0.0, s], format!("(({face}) - chamfer + length) * {s:.10}"), size),
        b.beyond("relief_wall_end", [-s, s, 0.0], format!("(({face}) - chamfer + reach) * {s:.10}"), size),
    ]
}

/// 0, or far enough to cut nothing when `flag` is 0, so a row turns off live.
pub fn away(flag: &str) -> String {
    format!("({flag} > 0 ? 0 : 1000)")
}

#[derive(Debug)]
pub struct BoxEdge;

impl Primitive for BoxEdge {
    fn source(&self) -> &'static str {
        include_str!("box_edge.rs")
    }
    fn shape_on_page(&self) -> bool {
        false
    }
    fn page(&self) -> Page {
        Page {
            iso: vec![
                iso_dim(
                    ["reach", "-(panel_t + skin)", "0"],
                    ["reach", "-(panel_t + skin)", "length"],
                    "+x",
                    3.0,
                    "length",
                ),
                iso_dim(["-(panel_t + skin)", "reach", "length"], ["reach", "reach", "length"], "+y", 1.0, "size"),
            ],
            views: vec![
                dim(
                    "top",
                    "v",
                    ["-(panel_t + skin)", "-(panel_t + skin)", "length"],
                    &[["-(panel_t + skin)", "reach", "length"]],
                    2.0,
                    "size",
                ),
                dim(
                    "top",
                    "v",
                    ["reach", "-(panel_t + skin)", "length"],
                    &[["reach", "-panel_t", "length"]],
                    -1.0,
                    "skin",
                ),
                dim("top", "v", ["reach", "-panel_t", "length"], &[["reach", "0", "length"]], -1.0, "panel_t"),
                dim("top", "u", ["0", "0", "length"], &[["panel_gap", "0", "length"]], -1.0, "panel_gap"),
                dim(
                    "top",
                    "a",
                    ["bevel / 1.4142135624 - (panel_t + skin)", "-(panel_t + skin)", "length"],
                    &[["-(panel_t + skin)", "bevel / 1.4142135624 - (panel_t + skin)", "length"]],
                    1.0,
                    "bevel",
                ),
                dim(
                    "front",
                    "v",
                    ["reach", "-(panel_t + skin)", "0"],
                    &[["reach", "-(panel_t + skin)", "length"]],
                    -1.0,
                    "length",
                ),
                dim(
                    "front",
                    "v",
                    ["inset", "-(panel_t + skin)", "0"],
                    &[["inset", "-(panel_t + skin)", "drill_inset"]],
                    1.0,
                    "drill_inset",
                ),
                dim(
                    "front",
                    "v",
                    ["inset", "-(panel_t + skin)", "drill_inset"],
                    &[["inset", "-(panel_t + skin)", "length - drill_inset"]],
                    2.0,
                    "span",
                ),
                dim(
                    "front",
                    "u",
                    ["0", "-(panel_t + skin)", "0"],
                    &[["inset", "-(panel_t + skin)", "0"]],
                    1.0,
                    "inset",
                ),
                dim(
                    "front",
                    "a",
                    ["inset", "-(panel_t + skin)", "length - drill_inset"],
                    &[["inset + head_r", "-(panel_t + skin)", "length - drill_inset"]],
                    1.0,
                    "head_r",
                ),
                dim(
                    "side",
                    "u",
                    ["reach", "-(panel_t + skin)", "length - drill_inset"],
                    &[["reach", "-(panel_t + skin) + head_h", "length - drill_inset"]],
                    -1.0,
                    "head_h",
                ),
                dim(
                    "side",
                    "u",
                    ["reach", "-(panel_t + skin)", "length - drill_inset"],
                    &[["reach", "-(panel_t + skin) + screw_len", "length - drill_inset"]],
                    -2.0,
                    "screw_len",
                ),
            ],
            // How the glue line is made: a short piece, glue on, holes off,
            // looking into the inside corner at the ridges and the pockets.
            // The panels' surfaces at their lower edge, in the z = 0 plane: the -y
            // wall's panel on y = 0 and the -x wall's on x = 0, meeting at the origin.
            detail_iso_parts: vec![vec![["reach", "0", "0"], ["0", "0", "0"], ["0", "reach", "0"]]],
            detail_iso_why: "Modified so that the chamfers at the bottom end show as faces, as those at the top do: seen isometrically, they're edge on, and every glue ridge and pocket ends on one line.",
            detail_iso_note: "Origin is at the intersection of the panel surfaces (includes the glue line allowance).",
            detail_iso: Some((
                vec![("length", "12"), ("glue", "0.4"), ("holes_x", "0"), ("holes_y", "0")],
                "+x+y low",
                vec![
                    iso_dim(
                        ["panel_gap", "-panel_t", "length - chamfer"],
                        ["panel_gap + glue_ridge", "-panel_t", "length - chamfer"],
                        "-y",
                        2.0,
                        "glue_ridge",
                    ),
                    iso_dim_along(
                        ["panel_gap + glue_ridge", "-panel_t", "length - chamfer"],
                        ["panel_gap + glue_ridge + glue", "-panel_t - glue", "length - chamfer"],
                        "-x",
                        1.5,
                        "glue",
                        "+y",
                    ),
                ],
            )),
            // The panels' lower edges, cut at z = 0, cross hatched.
            detail_iso_hatch: vec![
                vec![
                    ["panel_gap", "-panel_t", "0"],
                    ["reach", "-panel_t", "0"],
                    ["reach", "0", "0"],
                    ["panel_gap", "0", "0"],
                ],
                vec![
                    ["-panel_t", "panel_gap", "0"],
                    ["0", "panel_gap", "0"],
                    ["0", "reach", "0"],
                    ["-panel_t", "reach", "0"],
                ],
            ],
            // The section enlarged, glue on to show the glue lines, the panels in place.
            detail_view: Some((
                vec![("glue", "0.4")],
                vec![
                    dim(
                        "top",
                        "part",
                        ["panel_gap", "0", "length"],
                        &[
                            ["reach + 6", "0", "length"],
                            ["reach + 6 + 1", "-panel_t / 3", "length"],
                            ["reach + 6 - 1", "-panel_t * 2 / 3", "length"],
                            ["reach + 6", "-panel_t", "length"],
                            ["panel_gap", "-panel_t", "length"],
                            ["panel_gap", "0", "length"],
                        ],
                        0.0,
                        "",
                    ),
                    dim(
                        "top",
                        "part",
                        ["0", "panel_gap", "length"],
                        &[
                            ["0", "reach + 6", "length"],
                            ["-panel_t / 3", "reach + 6 + 1", "length"],
                            ["-panel_t * 2 / 3", "reach + 6 - 1", "length"],
                            ["-panel_t", "reach + 6", "length"],
                            ["-panel_t", "panel_gap", "length"],
                            ["0", "panel_gap", "length"],
                        ],
                        0.0,
                        "",
                    ),
                    dim(
                        "top",
                        "u",
                        ["-(panel_t + skin)", "-(panel_t + skin)", "length"],
                        &[["reach", "-(panel_t + skin)", "length"]],
                        3.0,
                        "size",
                    ),
                    dim(
                        "top",
                        "v",
                        ["-(panel_t + skin)", "-(panel_t + skin)", "length"],
                        &[["-(panel_t + skin)", "reach", "length"]],
                        3.0,
                        "size",
                    ),
                    dim(
                        "top",
                        "v",
                        ["reach", "-(panel_t + skin)", "length"],
                        &[["reach", "-panel_t", "length"]],
                        -1.0,
                        "skin",
                    ),
                    dim("top", "v", ["reach", "-panel_t", "length"], &[["reach", "0", "length"]], -1.0, "panel_t"),
                    dim(
                        "top",
                        "v",
                        ["reach", "-panel_t - glue", "length"],
                        &[["reach", "-panel_t", "length"]],
                        -2.0,
                        "glue",
                    ),
                    dim("top", "u", ["0", "panel_gap", "length"], &[["panel_gap", "0", "length"]], -1.0, "panel_gap"),
                    dim(
                        "top",
                        "u",
                        ["reach - chamfer", "-(panel_t + skin)", "length"],
                        &[["reach", "-(panel_t + skin)", "length"]],
                        1.0,
                        "chamfer",
                    ),
                    dim("top", "v", ["reach", "0", "length"], &[["reach", "inset", "length"]], -2.0, "inset"),
                    dim(
                        "top",
                        "u",
                        ["-(panel_t + skin)", "reach", "length"],
                        &[["-panel_t", "reach", "length"]],
                        -1.0,
                        "skin",
                    ),
                    dim("top", "u", ["-panel_t", "reach", "length"], &[["0", "reach", "length"]], -1.0, "panel_t"),
                    dim(
                        "top",
                        "u",
                        ["-panel_t - glue", "reach", "length"],
                        &[["-panel_t", "reach", "length"]],
                        -2.0,
                        "glue",
                    ),
                    dim("top", "v", ["panel_gap", "0", "length"], &[["0", "panel_gap", "length"]], -1.0, "panel_gap"),
                    dim("top", "u", ["0", "reach", "length"], &[["inset", "reach", "length"]], -2.0, "inset"),
                    dim(
                        "top",
                        "a",
                        ["bevel / 1.4142135624 - (panel_t + skin)", "-(panel_t + skin)", "length"],
                        &[["-(panel_t + skin)", "bevel / 1.4142135624 - (panel_t + skin)", "length"]],
                        1.0,
                        "bevel",
                    ),
                    dim(
                        "top",
                        "line",
                        ["bevel / 1.4142135624 - (panel_t + skin)", "-(panel_t + skin)", "length"],
                        &[["-(panel_t + skin)", "-(panel_t + skin)", "length"]],
                        0.0,
                        "",
                    ),
                    dim(
                        "top",
                        "line",
                        ["-(panel_t + skin)", "bevel / 1.4142135624 - (panel_t + skin)", "length"],
                        &[["-(panel_t + skin)", "-(panel_t + skin)", "length"]],
                        0.0,
                        "",
                    ),
                ],
            )),
            ..Page::default()
        }
    }
    fn key(&self) -> &'static str {
        "box_edge"
    }
    fn title(&self) -> &'static str {
        "Box edge"
    }
    fn params(&self) -> Vec<Param> {
        grouped(&[
            ("Length", &[param("length", "100", "along the edge")]),
            ("Section", &section()),
            ("Screws", &screws()),
        ])
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named("reach", &format!("size - {OUT}"), "the walls' length from the inside corner"),
            named("inset", "panel_gap + drill_inset", "the screw rows' line from the inside corner"),
            named("span", "length - 2 * drill_inset", "between the end holes"),
            named("holes", "span < min_spacing ? 1 : ceil(span / nominal_spacing) + 1", "holes per row"),
        ]
    }
    fn checks(&self) -> Vec<Check> {
        let r2 = root2();
        vec![
            check("length - 2 * chamfer", "length is too short for its chamfers"),
            check("chamfer", "chamfer must be positive"),
            check("skin - 2 * chamfer", "skin is too thin for its chamfers"),
            check("panel_gap - 2 * chamfer", "panel_gap is too small for its chamfers"),
            check("reach - panel_gap - 2 * chamfer", "size is too small to leave a rebate"),
            check("reach - inset - head_r", "the screw heads break out of the skin's edge"),
            check(&format!("2 * {OUT} - bevel / {r2:.10} - 2 * chamfer"), "bevel is too wide"),
            check("glue >= 0 ? 1 : 0", "glue must not be negative"),
            check("glue_ridge", "glue_ridge must be positive"),
            check("skin - glue - 2 * chamfer", "glue leaves the skin too thin"),
            check("panel_gap - glue - 2 * chamfer", "glue leaves the web too thin"),
            check("panel_t - chamfer - 2 * glue_ridge - 2 * glue", "the panel's edge is too thin for its ridges"),
            check("relief >= 0 ? 1 : 0", "relief must not be negative"),
            check("skin - relief - 2 * chamfer", "relief leaves the -x wall too thin"),
            check(&format!("bevel / {r2:.10} - relief - chamfer"), "relief reaches past the bevel"),
            check("reach - chamfer - panel_gap - 2 * glue_ridge - 2 * glue", "the rebate is too narrow for its ridges"),
        ]
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let body = swept(b, "body", "size", "xy", "0", "length", true);
        let run = ("-1", "length + 1");
        let skin = ("panel_gap + glue_ridge", "reach - chamfer - glue_ridge", "-panel_t");
        let web = ("-panel_t + glue_ridge", "-chamfer - glue_ridge", "panel_gap");
        let pockets = [
            glue_pocket(b, "glue_skin_a", "xy", skin, run, false),
            glue_pocket(b, "glue_skin_b", "xy", skin, run, true),
            glue_pocket(b, "glue_web_a", "xy", web, run, true),
            glue_pocket(b, "glue_web_b", "xy", web, run, false),
        ];
        let (ay, ax) = (format!("inset + {}", away("holes_y")), format!("inset + {}", away("holes_x")));
        let hole_y = screw(b, "hole_y", "y", (&ay, "0"));
        let hole_x = screw(b, "hole_x", "x", (&ax, "0"));
        let head = b.fuse("hole", &[hole_y, hole_x]);
        let step = "holes > 1 ? span / (holes - 1) : 0";
        let first = "holes > 1 ? drill_inset : length / 2";
        let mut tools = vec![b.array("holes", head, "z", "holes", first, step)];
        tools.extend(pockets);
        tools.extend(relief_cuts(b));
        Ok(b.cut("", body, &tools))
    }
}
