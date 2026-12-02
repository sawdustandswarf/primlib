//! The receiver for a `rail15`: a block `block_width` (y) by `block_depth` (z) by
//! `length` (x) with the slot cut along it, through both ends. It shares the rail's
//! four fixed parameters, and its `depth` must match the rail's. The full dimensioned
//! specification, with the working, is `rail15_spec.html`.
//!
//! The rail has no tolerance, so the fit is all here: the slot is the rail grown by
//! `clearance`, normal to every flat face. At the floor the radius is `tip_radius` +
//! `clearance`, concentric with the rail's. The slot's widest point is therefore 15 + 2
//! x `clearance`.
//!
//! **The mouth's lip is sharp at the default clearance.** Its radius is `root_radius` -
//! `clearance`, concentric with the rail's root radius, which is 0 at a clearance of
//! 0.20 and can't be less. So from 0.20 up the lip is a sharp corner, chosen when the
//! part is built; below that it's rounded. Either way the gap stays `clearance`:
//! rebuild after moving the clearance across 0.20.
//!
//! **The frame is the rail's, not the block's:** the housing is centred on y = 0 and
//! runs along x from 0 to `length`, with the rail's root at z = 0, so its mating face
//! is at z = -`clearance` and its floor at z = -`depth` - `clearance`. A `rail15` built
//! at the same origin sits in it, mated, whatever the clearance.
//!
//! `end_taper` is an option, 0 (off) by default: lead-ins at both ends of the slot.
//! Over the last `end_taper` of its length the slot grows by `end_taper`, normal to its
//! faces, so at 45 degrees along x; the mating face stays where it is. Between the
//! lead-ins the profile is exact, and that's where to measure the mouth. The choice of
//! on or off is fixed when the part is built: rebuild after changing it.
//!
//! `printer_width_offset` is added to the slot's width, half to each side, across y
//! only, and is the housing's own value: a printer needn't move a slot as it moves a
//! rail. The block's outside doesn't change. With different offsets the two models
//! don't show the printed gap, and may overlap as models.
//!
//! For an assembly, `body()` returns the block and, as a cut tool, the slot, reaching 1
//! above the face and past both ends.

use super::rail15::{along, depth, fixed, left, length, right, shape, shape_checks, taper, taper_checks};
use crate::primitive::{Page, Primitive, check, dim, grouped, named, param};
use crate::record::{Builder, Node, Points};
use crate::{Check, Error, Named, Param};

/// How far the slot as a cut tool reaches above the mating face.
const REACH: &str = "1";
/// How far a tapered slot carries on past the ends, still at 45 deg.
const PAST: &str = "0.2";

pub fn housing() -> Vec<Param> {
    vec![
        param("clearance", "0.20", "the gap between the printed rail and housing, normal to every face, per side"),
        length(),
        depth(),
        param("block_width", "25", "across, y"),
        param("block_depth", "6", "down from the mating face, z"),
        taper(),
        param(
            "printer_width_offset",
            "0",
            "added to the slot's width in the model, half to each side, so that the slot prints at its design width; the housing's own value, not part of the fit",
        ),
    ]
}

fn points(e: &str) -> Points {
    let lip = "root_radius - clearance"; // sharp from a clearance of root_radius up
    let (floor_y, mouth_y) = (format!("floor_hw + ({e}) / tan(angle / 2)"), format!("mouth_hw + ({e}) / sin(angle)"));
    let (floor_z, floor_r) = (format!("-depth - clearance - ({e})"), format!("tip_radius + clearance + ({e})"));
    let up = format!("-clearance + {REACH}");
    vec![
        vec![left(&floor_y), floor_z.clone(), floor_r.clone()],
        vec![right(&floor_y), floor_z, floor_r],
        vec![right(&mouth_y), "-clearance".into(), lip.into()],
        vec![right("lip_end"), "-clearance".into()],
        vec![right("lip_end"), up.clone()],
        vec![left("lip_end"), up],
        vec![left("lip_end"), "-clearance".into()],
        vec![left(&mouth_y), "-clearance".into(), lip.into()],
    ]
}

#[derive(Debug)]
pub struct Rail15Housing;

impl Primitive for Rail15Housing {
    fn page(&self) -> Page {
        Page {
            views: vec![
                dim(
                    "side",
                    "u",
                    ["0", "-block_width / 2", "-clearance - block_depth"],
                    &[["0", "block_width / 2", "-clearance - block_depth"]],
                    1.0,
                    "block_width",
                ),
                dim(
                    "side",
                    "v",
                    ["0", "-block_width / 2", "-depth - clearance"],
                    &[["0", "-block_width / 2", "-clearance"]],
                    1.0,
                    "depth",
                ),
                dim(
                    "side",
                    "v",
                    ["0", "block_width / 2", "-clearance - block_depth"],
                    &[["0", "block_width / 2", "-clearance"]],
                    -1.0,
                    "block_depth",
                ),
                dim(
                    "front",
                    "u",
                    ["0", "0", "-clearance - block_depth"],
                    &[["length", "0", "-clearance - block_depth"]],
                    1.0,
                    "length",
                ),
            ],
            fits: vec![("rail15", "a rail slid in, built at the same origin")],
            ..Page::default()
        }
    }
    fn source(&self) -> &'static str {
        include_str!("rail15_housing.rs")
    }
    fn derived_on_page(&self) -> bool {
        false
    }
    fn key(&self) -> &'static str {
        "rail15_housing"
    }
    fn title(&self) -> &'static str {
        "15 mm rail housing"
    }
    fn params(&self) -> Vec<Param> {
        grouped(&[("Variable", &housing())])
    }
    fn fixed(&self) -> Vec<Named> {
        fixed()
    }
    fn derived(&self) -> Vec<Named> {
        let mut d = shape();
        d.extend([
            named("grow", "clearance / tan(angle / 2)", "how far clearance moves the sharp corners"),
            named("floor_hw", "tip_hw + grow", "slot floor half-width, sharp"),
            named("mouth_hw", "root_hw + grow", "slot mouth half-width, sharp"),
            named("lip_end", "mouth_hw + t_root + 3", "past the lip, over the mating face"),
        ]);
        d
    }
    fn checks(&self) -> Vec<Check> {
        let mut c = shape_checks();
        c.extend(taper_checks());
        c.extend([
            check("clearance", "clearance must be positive"),
            check("block_depth - depth - end_taper", "block_depth leaves no floor under the lead-ins"),
            check(
                "depth / sin(angle) - t_tip - t_root",
                "depth is too small: the flanks are too short for their radii",
            ),
            check(
                "block_width / 2 - floor_hw - end_taper / tan(angle / 2) - printer_width_offset / 2",
                "block_width leaves no wall beside the slot",
            ),
            check("block_depth - depth", "block_depth leaves no floor under the slot"),
        ]);
        c
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let (block, slot) = body(b)?;
        Ok(b.cut("", block, &[slot]))
    }
}

/// The block and, as a cut tool, the slot (`Machined.body`): an assembly can
/// cut the slot from a block of its own.
pub fn body(b: &mut Builder) -> Result<(Node, Node), Error> {
    let block = b.box_(
        "block",
        ("0", "length"),
        ("-block_width / 2", "block_width / 2"),
        ("-clearance - block_depth", "-clearance"),
    );
    let slot = b.choose(
        "end_taper > 0",
        |b| {
            let (e, before, after) = (format!("end_taper + {PAST}"), format!("-{PAST}"), format!("length + {PAST}"));
            let ends = [
                (e.as_str(), before.as_str()),
                ("0", "end_taper"),
                ("0", "length - end_taper"),
                (e.as_str(), after.as_str()),
            ];
            Ok(b.loft("slot", &along(points, &ends), "yz"))
        },
        |b| Ok(b.prism("slot", &points("0"), "yz", (format!("-({REACH})"), format!("length + {REACH}")))),
    )?;
    Ok((block, slot))
}
