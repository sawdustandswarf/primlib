//! **In development: not yet printed or proven.**
//!
//! The pocket a 1/4 inch hex bit (`hex_shank_c`, `hex_shank_e`) stands in, as a solid to
//! cut from a tray or a case: the bit's hex grown by `clearance`, its rounded corners
//! included, `depth` deep, with a 45 degree lead-in `lead_in` deep at the mouth. It
//! holds a bit by its hex alone, so it takes either form's groove.
//!
//! **Frame:** the surface it is cut from on z = 0, the socket going down to its floor
//! at z = -`depth`, its axis along z and its flats facing y. A shank standing on the
//! floor has its back end on z = -`depth`.
//!
//! **Clearance:** `clearance` is the gap normal to the hex's faces, and to its rounded
//! corners. The floor is flat, with no gap: the bit stands on it.
//!
//! **Overlap:** the tool reaches `overlap` above z = 0, so it cuts cleanly through the
//! surface.

use super::hex_shank::{hex_checks, hex_derived, hex_params};
use crate::primitive::{Page, Primitive, check, named, param, with_first_order};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param, pts};

#[derive(Debug)]
pub struct HexSocket;

impl Primitive for HexSocket {
    fn source(&self) -> &'static str {
        include_str!("hex_socket.rs")
    }
    fn key(&self) -> &'static str {
        "hex_socket"
    }
    fn title(&self) -> &'static str {
        "Hex socket"
    }
    fn page(&self) -> Page {
        Page { in_development: true, ..Page::default() }
    }
    fn params(&self) -> Vec<Param> {
        let mut p = vec![param("depth", "12", "how deep the socket goes below the surface")];
        p.extend(hex_params());
        p.extend([
            param("clearance", "0.2", "the gap round the bit's hex, normal to its faces"),
            param("lead_in", "0.8", "the 45 degree chamfer at the mouth, its depth"),
            param("overlap", "1", "how far the tool reaches above the surface, for a clean cut"),
        ]);
        with_first_order(p, &["depth", "clearance"])
    }
    fn derived(&self) -> Vec<Named> {
        let mut d = hex_derived();
        d.extend([
            named("hole_r", "(across_flats + 2 * clearance) / sqrt(3)", "the socket hexagon's sharp corner radius"),
            named("hole_corner_r", "corner_r + clearance", "the socket's rounded corners' radius"),
            named("flat_r", "across_flats / 2 + clearance", "half the socket across its flats"),
        ]);
        d
    }
    fn checks(&self) -> Vec<Check> {
        let mut c = hex_checks();
        c.extend([
            check("depth", "depth must be positive"),
            check("clearance + 0.000001", "clearance must not be negative"),
            check("lead_in", "lead_in must be positive"),
            check("depth - lead_in", "lead_in must be less than depth"),
            check("overlap", "overlap must be positive"),
        ]);
        c
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let hx = b.polygon("hex", 6, "hole_r", ("-depth", "overlap"));
        let rnd = b.cylinder("round", "z", ("0", "0"), "hole_corner_r", ("-depth - 1", "overlap + 1"));
        let hole = b.common("hole", &[hx, rnd]);
        // The lead-in: a 45 degree cone from the socket's flats at -lead_in, out past the surface.
        let lead = b.revolve(
            "lead",
            &pts![
                ("0", "-lead_in"),
                ("flat_r", "-lead_in"),
                ("flat_r + lead_in + overlap", "overlap"),
                ("0", "overlap")
            ],
            ("0", "360"),
        );
        Ok(b.fuse("", &[hole, lead]))
    }
}
