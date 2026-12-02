//! HINGED LID: two edge runs along x, `width` apart in y, the hinge between
//! them along x.
//!
//! Side A's leaf goes with the lid run, side B's and the pins with the base
//! run; the lid side turns by `open_angle` about the hinge's axis. An
//! example of what assemblies hold: a recipe as a part, a compound taken in
//! pieces, a joint, the print list.

use crate::composite::{Composite, Kind, Part, Placer, facing, part};
use crate::primitive::{check, named, param};
use crate::{Check, Error, Named, Param};

#[derive(Debug)]
pub struct HingedLid;

impl Composite for HingedLid {
    fn key(&self) -> &'static str {
        "hinged_lid"
    }
    fn title(&self) -> &'static str {
        "Hinged lid (example)"
    }
    fn kind(&self) -> Kind {
        Kind::Assembly
    }
    fn params(&self) -> Vec<Param> {
        vec![
            param("run", "120", "each edge run's length"),
            param("key", "'SFS", "the runs' key"),
            param("hinge_length", "40", "the hinge's length, along x"),
            param("width", "60", "between the runs' axes"),
            param("open_angle", "0", "how far the lid side is open, degrees"),
        ]
    }
    fn derived(&self) -> Vec<Named> {
        vec![named("hinge_x", "(run - hinge_length) / 2", "the hinge's start, centred on the runs")]
    }
    fn checks(&self) -> Vec<Check> {
        vec![check("run - hinge_length", "the hinge is longer than the runs")]
    }
    fn parts(&self) -> Vec<Part> {
        let leaf = [("length", "hinge_length"), ("rings", "4")];
        vec![
            part("edges", "edge_run", &[("run", "run"), ("key", "key")]).print(),
            part("lid_leaf", "hinge", &leaf).pieces(&["side_a"]).colour([0.93, 0.66, 0.18]).print(),
            part("base_leaf", "hinge", &leaf).pieces(&["side_b", "pins"]).colour([0.10, 0.62, 0.62]),
        ]
    }
    fn place(&self, r: &mut Placer) -> Result<usize, Error> {
        let along_x = facing("+x", "-z")?; // the run's z, and the hinge's axis, along x
        // The hinge's axis along x, side A's leaf (its +x) along +y to the lid, its faces (+y) up.
        let hinge = facing("+x", "+y")?;
        let base = r.instance("base_run", "edges", ("0", "-width / 2", "0"), &along_x)?;
        let hinge_base = r.instance("hinge_base", "base_leaf", ("hinge_x", "0", "0"), &hinge)?;
        let lid_run = r.instance("lid_run", "edges", ("0", "width / 2", "0"), &along_x)?;
        let hinge_lid = r.instance("hinge_lid", "lid_leaf", ("hinge_x", "0", "0"), &hinge)?;
        let lid = r.group("lid", &[lid_run, hinge_lid]);
        let open = r.joint("open", lid, ("0", "0", "0"), "x", "open_angle")?;
        Ok(r.group("all", &[base, hinge_base, open]))
    }
}
