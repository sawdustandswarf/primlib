//! A round rod `diameter` across and `height` tall, or the part of one from
//! `start_angle` round to `stop_angle` (a sector).
//!
//! Its axis is z. The origin is the centre of its bottom face. It runs from z = 0 to
//! `height`, and round z from `start_angle` to `stop_angle`, anticlockwise from +x seen
//! from above: 0 to 360 is the whole cylinder.
//!
//! It prints standing on its bottom face, with no overhangs.

use crate::primitive::{Page, Primitive, check, dim, iso_dim, named, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param};

#[derive(Debug)]
pub struct Cylinder;

impl Primitive for Cylinder {
    fn source(&self) -> &'static str {
        include_str!("cylinder.rs")
    }
    fn key(&self) -> &'static str {
        "cylinder"
    }
    fn title(&self) -> &'static str {
        "Cylinder"
    }
    fn shape_on_page(&self) -> bool {
        false
    }
    fn params(&self) -> Vec<Param> {
        vec![
            param("diameter", "20", "across, in x and y"),
            param("height", "30", "size along z"),
            param("start_angle", "0", "where it starts round z, in degrees anticlockwise from +x"),
            param("stop_angle", "360", "where it stops round z, in degrees anticlockwise from +x"),
        ]
    }
    fn derived(&self) -> Vec<Named> {
        vec![named("radius", "diameter / 2", "half the diameter")]
    }
    fn checks(&self) -> Vec<Check> {
        vec![
            check("diameter", "diameter must be positive"),
            check("height", "height must be positive"),
            check("stop_angle - start_angle", "stop_angle must be more than start_angle"),
            check("360.000001 - (stop_angle - start_angle)", "start_angle to stop_angle must be 360 or less"),
        ]
    }
    fn page(&self) -> Page {
        Page {
            views: vec![
                dim("side", "u", ["0", "-radius", "0"], &[["0", "radius", "0"]], 1.0, "diameter"),
                dim("side", "v", ["0", "-radius", "0"], &[["0", "-radius", "height"]], 1.0, "height"),
            ],
            iso: vec![
                iso_dim(["-radius", "-radius", "0"], ["radius", "-radius", "0"], "-y", 1.0, "diameter"),
                iso_dim(
                    ["-0.7071 * radius", "-0.7071 * radius", "0"],
                    ["-0.7071 * radius", "-0.7071 * radius", "height"],
                    "-x-y",
                    1.0,
                    "height",
                ),
            ],
            sector_example: Some((vec![("start_angle", "45"), ("stop_angle", "165")], "radius")),
            ..Page::default()
        }
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        Ok(b.sector("solid", "radius", ("0", "height"), "start_angle", "stop_angle - start_angle"))
    }
}
