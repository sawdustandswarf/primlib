//! A flat sheet cut to size: `length` along x, `width` along y, `thickness` along z.
//! Sheet stock such as plywood, cut rather than printed.
//!
//! The origin is the front left corner of its bottom face. The sheet runs from 0 to
//! `length` in x, 0 to `width` in y and 0 to `thickness` in z.
//!
//! It is cut and listed lying flat; an assembly turns it into place.

use crate::primitive::{Page, Primitive, check, dim, iso_dim, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Param};

#[derive(Debug)]
pub struct Panel;

impl Primitive for Panel {
    fn source(&self) -> &'static str {
        include_str!("panel.rs")
    }
    fn shape_on_page(&self) -> bool {
        false
    }
    fn page(&self) -> Page {
        Page {
            iso: vec![
                iso_dim(["0", "0", "0"], ["length", "0", "0"], "-y", 1.0, "length"),
                iso_dim(["length", "0", "0"], ["length", "width", "0"], "+x", 1.0, "width"),
                iso_dim(["0", "0", "0"], ["0", "0", "thickness"], "-x", 1.0, "thickness"),
            ],
            views: vec![
                dim("front", "u", ["0", "0", "0"], &[["length", "0", "0"]], 1.0, "length"),
                dim("front", "v", ["0", "0", "0"], &[["0", "0", "thickness"]], 1.0, "thickness"),
                dim("side", "u", ["0", "0", "0"], &[["0", "width", "0"]], 1.0, "width"),
            ],
            ..Page::default()
        }
    }
    fn key(&self) -> &'static str {
        "panel"
    }
    fn title(&self) -> &'static str {
        "Panel"
    }
    fn params(&self) -> Vec<Param> {
        vec![
            param("length", "300", "size along x"),
            param("width", "200", "size along y"),
            param("thickness", "6.5", "the sheet's thickness, along z"),
        ]
    }
    fn checks(&self) -> Vec<Check> {
        vec![
            check("length", "length must be positive"),
            check("width", "width must be positive"),
            check("thickness", "thickness must be positive"),
        ]
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        Ok(b.box_("sheet", ("0", "length"), ("0", "width"), ("0", "thickness")))
    }
}
