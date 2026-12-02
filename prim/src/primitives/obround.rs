//! A bar with half-round ends: `length` along x end to end, `width` along y, `height`
//! along z. Each end is a half circle `width` across.
//!
//! The origin is the centre of its bottom face. It runs from -`length`/2 to `length`/2
//! in x, -`width`/2 to `width`/2 in y, and 0 to `height` in z.
//!
//! It prints standing on its bottom face, with no overhangs.

use crate::primitive::{Page, Primitive, check, dim, iso_dim, named, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param};

#[derive(Debug)]
pub struct Obround;

impl Primitive for Obround {
    fn source(&self) -> &'static str {
        include_str!("obround.rs")
    }
    fn key(&self) -> &'static str {
        "obround"
    }
    fn title(&self) -> &'static str {
        "Obround"
    }
    fn shape_on_page(&self) -> bool {
        false
    }
    fn params(&self) -> Vec<Param> {
        vec![
            param("length", "50", "end to end, along x"),
            param("width", "20", "across, along y: the ends' diameter"),
            param("height", "10", "size along z"),
        ]
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named("radius", "width / 2", "the ends' radius"),
            named("straight", "length - width", "the length of the straight sides"),
        ]
    }
    fn checks(&self) -> Vec<Check> {
        vec![
            check("width", "width must be positive"),
            check("height", "height must be positive"),
            check("straight", "length must be more than width: use a cylinder"),
        ]
    }
    fn page(&self) -> Page {
        Page {
            views: vec![
                dim("side", "u", ["0", "-radius", "0"], &[["0", "radius", "0"]], 1.0, "width"),
                dim("side", "v", ["0", "-radius", "0"], &[["0", "-radius", "height"]], 1.0, "height"),
                dim("front", "u", ["-length / 2", "0", "0"], &[["length / 2", "0", "0"]], 1.0, "length"),
            ],
            iso: vec![
                iso_dim(["-length / 2", "-radius", "0"], ["length / 2", "-radius", "0"], "-y", 1.0, "length"),
                iso_dim(["length / 2", "-radius", "0"], ["length / 2", "radius", "0"], "+x", 1.0, "width"),
                iso_dim(
                    ["-straight / 2 - 0.7071 * radius", "-0.7071 * radius", "0"],
                    ["-straight / 2 - 0.7071 * radius", "-0.7071 * radius", "height"],
                    "-x-y",
                    1.0,
                    "height",
                ),
            ],
            ..Page::default()
        }
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        Ok(b.slot("solid", "z", ("0", "0"), "radius", "x", "straight", ("0", "height")))
    }
}
