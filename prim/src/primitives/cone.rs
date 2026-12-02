//! A cone `diameter_bottom` across at its base and `diameter_top` across at its top,
//! `height` tall: a frustum (its tip cut off), or with either diameter 0 (not both), a
//! cone to a point. The top may be wider than the bottom. Or the part of one from
//! `start_angle` round to `stop_angle` (a sector).
//!
//! Its axis is z. The origin is the centre of its bottom face. It runs from z = 0 to
//! `height`, and round z from `start_angle` to `stop_angle`, anticlockwise from +x seen
//! from above: 0 to 360 is the whole cone.
//!
//! It prints standing on its bottom face. A top wider than the bottom overhangs: keep
//! its side within 45 degrees of vertical (the `side_angle` derived value) to print
//! without supports.

use crate::primitive::{Page, Primitive, check, dim, iso_dim, named, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param};

#[derive(Debug)]
pub struct Cone;

impl Primitive for Cone {
    fn source(&self) -> &'static str {
        include_str!("cone.rs")
    }
    fn key(&self) -> &'static str {
        "cone"
    }
    fn title(&self) -> &'static str {
        "Cone"
    }
    fn shape_on_page(&self) -> bool {
        false
    }
    fn params(&self) -> Vec<Param> {
        vec![
            param("diameter_bottom", "30", "across the bottom face (z = 0); 0 for a point"),
            param("diameter_top", "10", "across the top face (z = height); 0 for a point"),
            param("height", "25", "size along z"),
            param("start_angle", "0", "where it starts round z, in degrees anticlockwise from +x"),
            param("stop_angle", "360", "where it stops round z, in degrees anticlockwise from +x"),
        ]
    }
    fn derived(&self) -> Vec<Named> {
        vec![
            named("radius_bottom", "diameter_bottom / 2", "half the bottom diameter"),
            named("radius_top", "diameter_top / 2", "half the top diameter"),
            named(
                "side_angle",
                "atan2(radius_top - radius_bottom; height)",
                "the side from vertical, outwards at the top when positive (over 45 overhangs)",
            ),
        ]
    }
    fn checks(&self) -> Vec<Check> {
        vec![
            check("diameter_bottom + 0.000001", "diameter_bottom must be 0 or more"),
            check("diameter_top + 0.000001", "diameter_top must be 0 or more"),
            check("diameter_bottom + diameter_top", "diameter_bottom and diameter_top can't both be 0"),
            check("height", "height must be positive"),
            check("stop_angle - start_angle", "stop_angle must be more than start_angle"),
            check("360.000001 - (stop_angle - start_angle)", "start_angle to stop_angle must be 360 or less"),
            check(
                "abs(diameter_top - diameter_bottom)",
                "diameter_top and diameter_bottom must differ: use a cylinder",
            ),
        ]
    }
    fn page(&self) -> Page {
        Page {
            views: vec![
                dim("side", "u", ["0", "-radius_bottom", "0"], &[["0", "radius_bottom", "0"]], 1.0, "diameter_bottom"),
                dim(
                    "side",
                    "u",
                    ["0", "-radius_top", "height"],
                    &[["0", "radius_top", "height"]],
                    -1.0,
                    "diameter_top",
                ),
                dim("side", "v", ["0", "-radius_bottom", "0"], &[["0", "-radius_bottom", "height"]], 1.0, "height"),
                dim(
                    "side",
                    "angle",
                    ["0", "radius_bottom", "0"],
                    &[["0", "radius_bottom", "height"], ["0", "radius_top", "height"]],
                    5.0,
                    "side_angle",
                ),
            ],
            iso: vec![
                iso_dim(
                    ["-radius_bottom", "-radius_bottom", "0"],
                    ["radius_bottom", "-radius_bottom", "0"],
                    "-y",
                    1.0,
                    "diameter_bottom",
                ),
                iso_dim(["-radius_top", "0", "height"], ["radius_top", "0", "height"], "+z", 1.0, "diameter_top"),
                iso_dim(
                    ["-0.7071 * radius_bottom", "-0.7071 * radius_bottom", "0"],
                    ["-0.7071 * radius_bottom", "-0.7071 * radius_bottom", "height"],
                    "-x-y",
                    1.0,
                    "height",
                ),
            ],
            sector_example: Some((
                vec![("start_angle", "45"), ("stop_angle", "165")],
                "max(radius_bottom; radius_top)",
            )),
            ..Page::default()
        }
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        Ok(b.cone_sector(
            "solid",
            "radius_bottom",
            "radius_top",
            ("0", "height"),
            "start_angle",
            "stop_angle - start_angle",
        ))
    }
}
