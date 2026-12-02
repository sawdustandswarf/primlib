//! A rectangular block: `length` along x, `width` along y, `height` along z.
//!
//! The origin is the front left corner. The block runs from 0 to `length` in x, 0 to
//! `width` in y and 0 to `height` in z.
//!
//! It prints standing on its bottom face (z = 0), with no overhangs.

use crate::primitive::{Page, Primitive, check, dim, iso_dim, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Param};

#[derive(Debug)]
pub struct Box;

impl Primitive for Box {
    fn source(&self) -> &'static str {
        include_str!("box.rs")
    }
    fn key(&self) -> &'static str {
        "box"
    }
    fn title(&self) -> &'static str {
        "Box"
    }
    fn shape_on_page(&self) -> bool {
        false
    }
    fn params(&self) -> Vec<Param> {
        vec![
            param("length", "40", "size along x"),
            param("width", "30", "size along y"),
            param("height", "20", "size along z"),
        ]
    }
    fn checks(&self) -> Vec<Check> {
        vec![
            check("length", "length must be positive"),
            check("width", "width must be positive"),
            check("height", "height must be positive"),
        ]
    }
    fn page(&self) -> Page {
        Page {
            iso: vec![
                iso_dim(["0", "0", "0"], ["length", "0", "0"], "-y", 1.0, "length"),
                iso_dim(["length", "0", "0"], ["length", "width", "0"], "+x", 1.0, "width"),
                iso_dim(["0", "0", "0"], ["0", "0", "height"], "-x", 1.0, "height"),
            ],
            views: vec![
                dim("front", "u", ["0", "0", "0"], &[["length", "0", "0"]], 1.0, "length"),
                dim("front", "v", ["0", "0", "0"], &[["0", "0", "height"]], 1.0, "height"),
                dim("side", "u", ["0", "0", "0"], &[["0", "width", "0"]], 1.0, "width"),
            ],
            ..Page::default()
        }
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        Ok(b.box_("solid", ("0", "length"), ("0", "width"), ("0", "height")))
    }
}
