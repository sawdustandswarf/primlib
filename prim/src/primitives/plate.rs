//! A flat plate with a grid of screw holes, to screw down as a mount or a base:
//! `length` by `width`, `thickness` thick, with `screws_x` by `screws_y` holes.
//!
//! **Frame:** the origin is the plate's front left bottom corner. x runs along
//! `length`, y along `width` and z up through `thickness`; the screw heads are at the
//! top face, z = `thickness`.
//!
//! **Holes:** spread evenly between the edge margins, `pitch_x` and `pitch_y` apart:
//! the outer hole centres sit `edge_margin` in from each edge, and a count of 1 centres
//! the holes in that direction. Each is the screw hole primitive, with its parameters:
//! `hole_type` 0 none, 1 plain, 2 countersunk, 3 counterbored, so a sheet edit switches
//! the hole type, counts or sizes. Every hole face stands `tolerance` off the screw's.
//!
//! **Build:** a box minus a Draft array of one hole tool; the array is moved clear of
//! the plate when `hole_type` is 0.
//!
//! **Print:** flat on the bed, the heads' side up: the countersinks and counterbores
//! open upwards and the holes run straight up, so nothing overhangs.

use super::hole::Hole;
use crate::primitive::{Page, Primitive, check, dim, grouped, iso_dim, named, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param};

#[derive(Debug)]
pub struct Plate;

impl Primitive for Plate {
    fn shape_on_page(&self) -> bool {
        false
    }
    fn page(&self) -> Page {
        Page {
            // Under "Section", the front right quarter cut away through the middle
            // front hole: the countersink and the bore in section.
            section_on_page: true,
            section_cutaway: Some(["x0 + pitch_x", "y0"]),
            // The hole's construction values: not for the page.
            page_hidden: vec!["r_b", "z_a", "z_b"],
            iso: vec![
                iso_dim(["0", "0", "0"], ["length", "0", "0"], "-y", 1.0, "length"),
                iso_dim(["length", "0", "0"], ["length", "width", "0"], "+x", 1.0, "width"),
                iso_dim(["0", "0", "0"], ["0", "0", "thickness"], "-x", 1.0, "thickness"),
            ],
            views: vec![
                // The grid, from above: margins and pitches, then the overall sizes.
                dim("top", "u", ["0", "width", "thickness"], &[["x0", "width", "thickness"]], -1.0, "edge_margin"),
                dim(
                    "top",
                    "u",
                    ["x0", "width", "thickness"],
                    &[["x0 + pitch_x", "width", "thickness"]],
                    -1.0,
                    "pitch_x",
                ),
                dim("top", "u", ["0", "width", "thickness"], &[["length", "width", "thickness"]], -2.0, "length"),
                dim(
                    "top",
                    "v",
                    ["length", "y0", "thickness"],
                    &[["length", "y0 + pitch_y", "thickness"]],
                    -1.0,
                    "pitch_y",
                ),
                dim("top", "v", ["length", "0", "thickness"], &[["length", "width", "thickness"]], -2.0, "width"),
                dim("front", "v", ["0", "0", "0"], &[["0", "0", "thickness"]], 1.0, "thickness"),
                // One hole's sizes, from its centre: the head at the top face, the bore at the bottom.
                dim(
                    "front",
                    "u",
                    ["x0 + pitch_x", "0", "thickness"],
                    &[["x0 + pitch_x + cs_r", "0", "thickness"]],
                    -1.0,
                    "cs_r",
                ),
                dim("front", "u", ["x0 + pitch_x", "0", "0"], &[["x0 + pitch_x + r_s", "0", "0"]], 1.0, "r_s"),
            ],
            ..Page::default()
        }
    }
    fn source(&self) -> &'static str {
        include_str!("plate.rs")
    }
    fn key(&self) -> &'static str {
        "plate"
    }
    fn title(&self) -> &'static str {
        "Plate"
    }
    fn params(&self) -> Vec<Param> {
        let holes: Vec<Param> = Hole.params().into_iter().filter(|p| p.name != "thickness").collect();
        grouped(&[
            (
                "Plate",
                &[
                    param("length", "40", "size along x"),
                    param("width", "20", "size along y"),
                    param("thickness", "5", "size along z"),
                ],
            ),
            (
                "Screws",
                &[
                    param("screws_x", "3", "number of screws along x"),
                    param("screws_y", "2", "number of screws along y"),
                    param("edge_margin", "5", "plate edge to the nearest screw centre"),
                ],
            ),
            ("Holes", &holes),
        ])
    }
    fn derived(&self) -> Vec<Named> {
        let mut d = Hole.derived();
        d.extend([
            named("pitch_x", "screws_x > 1 ? (length - 2 * edge_margin) / (screws_x - 1) : 0", "screw spacing along x"),
            named("pitch_y", "screws_y > 1 ? (width - 2 * edge_margin) / (screws_y - 1) : 0", "screw spacing along y"),
            named("x0", "screws_x > 1 ? edge_margin : length / 2", "first screw centre, x"),
            named("y0", "screws_y > 1 ? edge_margin : width / 2", "first screw centre, y"),
            named(
                "drop",
                "hole_type == 0 ? -(3 * thickness + 10) : 0",
                "moves the holes clear of the plate for hole_type 0",
            ),
        ]);
        d
    }
    fn checks(&self) -> Vec<Check> {
        let mut c = Hole.checks();
        c.extend([
            check("screws_x", "screws_x must be at least 1"),
            check("screws_y", "screws_y must be at least 1"),
            check("length - 2 * edge_margin", "length leaves no room inside the edge margins"),
            check("width - 2 * edge_margin", "width leaves no room inside the edge margins"),
            check(
                "hole_type == 0 ? 1 : edge_margin - r_b",
                "edge_margin is too small: the holes break out of the plate edge",
            ),
            check(
                "hole_type == 0 ? 1 : (screws_x > 1 ? pitch_x - 2 * r_b : 1)",
                "screws_x is too many: the holes overlap",
            ),
            check(
                "hole_type == 0 ? 1 : (screws_y > 1 ? pitch_y - 2 * r_b : 1)",
                "screws_y is too many: the holes overlap",
            ),
        ]);
        c
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let blank = b.box_("blank", ("0", "length"), ("0", "width"), ("0", "thickness"));
        // One hole tool bound to the plate's params (no rows of its own).
        let tool = b.part(&Hole, "hole", None)?;
        let holes = b.grid("holes", tool, &[("x", "screws_x", "x0", "pitch_x"), ("y", "screws_y", "y0", "pitch_y")]);
        let moved = b.move_(holes, [None, None, Some("drop")]);
        Ok(b.cut("", blank, &[moved]))
    }
}
