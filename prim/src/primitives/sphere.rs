//! A ball `diameter` across.
//!
//! The origin is its centre. It runs from -`radius` to `radius` in x, y and z.
//!
//! A sphere can't print without support: its lower half overhangs more than 45
//! degrees, and it touches the bed at a point. Print it on a support, or cut it in
//! half and print each half on its flat face.

use crate::primitive::{Page, Primitive, check, dim, iso_dim, named, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param};

#[derive(Debug)]
pub struct Sphere;

impl Primitive for Sphere {
    fn source(&self) -> &'static str {
        include_str!("sphere.rs")
    }
    fn key(&self) -> &'static str {
        "sphere"
    }
    fn title(&self) -> &'static str {
        "Sphere"
    }
    fn shape_on_page(&self) -> bool {
        false
    }
    fn params(&self) -> Vec<Param> {
        vec![param("diameter", "30", "across, in every direction")]
    }
    fn derived(&self) -> Vec<Named> {
        vec![named("radius", "diameter / 2", "half the diameter")]
    }
    fn checks(&self) -> Vec<Check> {
        vec![check("diameter", "diameter must be positive")]
    }
    fn page(&self) -> Page {
        Page {
            views: vec![dim("side", "u", ["0", "-radius", "-radius"], &[["0", "radius", "-radius"]], 1.0, "diameter")],
            iso: vec![iso_dim(
                ["-0.7071 * radius", "-0.7071 * radius", "-radius"],
                ["-0.7071 * radius", "-0.7071 * radius", "radius"],
                "-x-y",
                1.0,
                "diameter",
            )],
            ..Page::default()
        }
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        Ok(b.sphere("solid", ("0", "0", "0"), "radius"))
    }
}
