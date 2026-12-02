//! The corner where three panels of a box meet: three walls, each the `box_edge` section
//! carried on, with a `skin` over each panel's outside, a web `panel_gap` wide where two
//! panels' edges meet, and a `bevel` across each of the three outside edges, with a flat
//! triangular facet where the bevels meet. `size` here is the corner's own outside
//! width, usually more than the edges'. The panels drop into the three rebates and are
//! screwed through the skin.
//!
//! **Frame:** the inside corner at the origin, the walls towards -x, -y and -z, each
//! panel's inner face on x = 0, y = 0 or z = 0. The eight corners of a box are this
//! part, mirrored.
//!
//! **Screws:** each panel has `drill_rows` by `drill_rows` countersunk holes through its
//! skin, a square grid from `inset` (`panel_gap` + `drill_inset`) from the inside corner
//! each way, `drill_spacing` apart.
//!
//! **Chamfer:** the small `chamfer` is part of the shape, not a feature picked from its
//! edges, so nothing can lose it when a size changes. The corner is built as three edge
//! sections swept along x, y and z, their far ends chamfered all round; then the three
//! bevels are cut across the whole, and the facet where they meet.
//!
//! **Glue line:** with `glue` above 0, each panel's three faces here are cut back by
//! `glue`, leaving ridges `glue_ridge` wide, as on `box_edge`. The panels sit on the
//! ridges, exactly where they sit with no glue. Each pocket is open at the corner's far
//! end, so glue and air can get out. Its sides are at 45 degrees.

use super::box_edge::{OUT, glue_pocket, root2, screw, screws, section, swept};
use crate::primitive::{Page, Primitive, check, dim, grouped, iso_dim, named, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param};

/// box_edge options a corner doesn't have.
const EDGE_ONLY: [&str; 3] = ["relief", "holes_x", "holes_y"];

#[derive(Debug)]
pub struct BoxCorner;

impl Primitive for BoxCorner {
    fn source(&self) -> &'static str {
        include_str!("box_corner.rs")
    }
    fn key(&self) -> &'static str {
        "box_corner"
    }
    fn title(&self) -> &'static str {
        "Box corner"
    }
    fn params(&self) -> Vec<Param> {
        let corner_section: Vec<Param> = section()
            .into_iter()
            .filter(|p| !EDGE_ONLY.contains(&p.name.as_str()))
            .map(|p| if p.name == "size" { Param { default: "40".into(), ..p } } else { p })
            .collect();
        let s = screws();
        let mut corner_screws = vec![s[0].clone()];
        corner_screws.push(param("drill_spacing", "12", "between the holes, each way"));
        corner_screws.push(param("drill_rows", "2", "rows of holes each way, on each of the three faces"));
        corner_screws.extend(s[3..].iter().filter(|p| !EDGE_ONLY.contains(&p.name.as_str())).cloned());
        grouped(&[("Section", &corner_section), ("Screws", &corner_screws)])
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named("reach", &format!("size - {OUT}"), "the walls' length from the inside corner"),
            named("inset", "panel_gap + drill_inset", "the first hole from the inside corner"),
            named("leg", &format!("bevel / {:.10}", root2()), "the bevel's width along each face"),
            named(
                "facet",
                &format!("-3 * {OUT} + 2 * leg"),
                "the facet's plane, x + y + z, through the points where the bevels' edges meet the outside faces",
            ),
        ]
    }
    fn checks(&self) -> Vec<Check> {
        vec![
            check("chamfer", "chamfer must be positive"),
            check("skin - 2 * chamfer", "skin is too thin for its chamfers"),
            check("panel_gap - 2 * chamfer", "panel_gap is too small for its chamfers"),
            check(
                "reach - inset - (drill_rows - 1) * drill_spacing - head_r",
                "the screw heads break out of the corner's edge",
            ),
            check("drill_spacing - 2 * head_r", "the screw heads run into each other"),
            check(&format!("2 * {OUT} - leg - 2 * chamfer"), "bevel is too wide"),
            check("glue >= 0 ? 1 : 0", "glue must not be negative"),
            check("glue_ridge", "glue_ridge must be positive"),
            check("skin - glue - 2 * chamfer", "glue leaves the skin too thin"),
            check("panel_gap - glue - 2 * chamfer", "glue leaves the web too thin"),
            check("panel_t - chamfer - 2 * glue_ridge - 2 * glue", "the panel's edge is too thin for its ridges"),
            check("reach - chamfer - panel_gap - 2 * glue_ridge - 2 * glue", "the rebate is too narrow for its ridges"),
        ]
    }
    fn shape_on_page(&self) -> bool {
        false
    }
    fn page(&self) -> Page {
        Page {
            iso: vec![iso_dim(
                ["reach", "-(panel_t + skin)", "-(panel_t + skin)"],
                ["reach", "reach", "-(panel_t + skin)"],
                "+x",
                2.0,
                "size",
            )],
            views: vec![
                dim(
                    "top",
                    "u",
                    ["-(panel_t + skin)", "-(panel_t + skin)", "reach"],
                    &[["reach", "-(panel_t + skin)", "reach"]],
                    2.0,
                    "size",
                ),
                dim(
                    "top",
                    "v",
                    ["-(panel_t + skin)", "-(panel_t + skin)", "reach"],
                    &[["-(panel_t + skin)", "reach", "reach"]],
                    2.0,
                    "size",
                ),
                dim(
                    "top",
                    "v",
                    ["reach", "-(panel_t + skin)", "reach"],
                    &[["reach", "-panel_t", "reach"]],
                    -1.0,
                    "skin",
                ),
                dim("top", "v", ["reach", "-panel_t", "reach"], &[["reach", "0", "reach"]], -1.0, "panel_t"),
                dim("top", "u", ["0", "0", "reach"], &[["panel_gap", "0", "reach"]], -1.0, "panel_gap"),
                dim(
                    "top",
                    "a",
                    ["leg - (panel_t + skin)", "-(panel_t + skin)", "reach"],
                    &[["-(panel_t + skin)", "leg - (panel_t + skin)", "reach"]],
                    1.0,
                    "bevel",
                ),
                dim(
                    "front",
                    "u",
                    ["0", "-(panel_t + skin)", "-(panel_t + skin)"],
                    &[["inset", "-(panel_t + skin)", "-(panel_t + skin)"]],
                    1.0,
                    "inset",
                ),
                dim(
                    "front",
                    "u",
                    ["inset", "-(panel_t + skin)", "-(panel_t + skin)"],
                    &[["inset + drill_spacing", "-(panel_t + skin)", "-(panel_t + skin)"]],
                    1.0,
                    "drill_spacing",
                ),
                dim(
                    "front",
                    "a",
                    ["inset + drill_spacing", "-(panel_t + skin)", "inset"],
                    &[["inset + drill_spacing + head_r", "-(panel_t + skin)", "inset"]],
                    1.0,
                    "head_r",
                ),
                dim(
                    "front",
                    "u",
                    ["-(panel_t + skin)", "-(panel_t + skin)", "inset + drill_spacing"],
                    &[["-(panel_t + skin) + head_h", "-(panel_t + skin)", "inset + drill_spacing"]],
                    -1.0,
                    "head_h",
                ),
                dim(
                    "front",
                    "u",
                    ["-(panel_t + skin)", "-(panel_t + skin)", "inset + drill_spacing"],
                    &[["-(panel_t + skin) + screw_len", "-(panel_t + skin)", "inset + drill_spacing"]],
                    -2.0,
                    "screw_len",
                ),
            ],
            ..Page::default()
        }
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let axes = [("z", "xy"), ("x", "yz"), ("y", "zx")];
        let start = format!("-{OUT}");
        let along: Vec<Node> = axes
            .iter()
            .map(|(axis, plane)| swept(b, &format!("along_{axis}"), "size", plane, &start, "reach", false))
            .collect();
        let walls = b.fuse("walls", &along);
        let (outside, far) = (format!("(-{OUT} - 1)"), format!("(-{OUT} + leg + 1)"));
        let bevels: Vec<Node> = axes
            .iter()
            .map(|(axis, plane)| {
                let pts = crate::pts![(outside, outside), (far, outside), (outside, far)];
                b.prism(&format!("bevel_{axis}"), &pts, plane, (outside.as_str(), "reach + 1"))
            })
            .collect();
        // The flat facet where the three bevels meet, and the small chamfer on
        // each bevel's far end, which the walls' own ends don't reach.
        let (s, r3) = (1.0 / root2(), 1.0 / 3f64.sqrt());
        let facet = b.beyond("facet_cut", [-r3, -r3, -r3], format!("(-(facet)) * {r3:.10}"), "500");
        let ends: Vec<Node> = [("z", [-0.5, -0.5, s]), ("x", [s, -0.5, -0.5]), ("y", [-0.5, s, -0.5])]
            .into_iter()
            .map(|(axis, normal)| {
                let d = format!("({OUT} - leg / 2) + (reach - chamfer) * {s:.10}");
                b.beyond(&format!("bevel_end_{axis}"), normal, d, "500")
            })
            .collect();
        let mut holes = vec![];
        for (axis, uv) in [("z", "xy"), ("y", "xz"), ("x", "yz")] {
            let hole = screw(b, &format!("hole_{axis}"), axis, ("0", "0"));
            let (u, v) = (&uv[..1], &uv[1..]);
            let rows = ("drill_rows", "inset", "drill_spacing");
            holes.push(b.grid(
                &format!("holes_{axis}"),
                hole,
                &[(u, rows.0, rows.1, rows.2), (v, rows.0, rows.1, rows.2)],
            ));
        }
        // Each panel: its skin, then its edge against each of the other two
        // panels' webs, run so upright pockets stay upright printed on z.
        let skin = ("panel_gap + glue_ridge", "reach - chamfer - glue_ridge", "-panel_t");
        let web = ("-panel_t + glue_ridge", "-chamfer - glue_ridge", "panel_gap");
        let run = ("panel_gap", "reach + 1");
        let pockets = [
            glue_pocket(b, "glue_z_skin", "zx", skin, run, true),
            glue_pocket(b, "glue_z_web_x", "zx", web, run, false),
            glue_pocket(b, "glue_z_web_y", "yz", web, run, true),
            glue_pocket(b, "glue_x_skin", "xy", skin, run, true),
            glue_pocket(b, "glue_x_web_y", "xy", web, run, false),
            glue_pocket(b, "glue_x_web_z", "zx", web, run, true),
            glue_pocket(b, "glue_y_skin", "xy", skin, run, false),
            glue_pocket(b, "glue_y_web_x", "xy", web, run, true),
            glue_pocket(b, "glue_y_web_z", "yz", web, run, false),
        ];
        let mut tools = bevels;
        tools.push(facet);
        tools.extend(ends);
        tools.extend(holes);
        tools.extend(pockets);
        Ok(b.cut("", walls, &tools))
    }
}
