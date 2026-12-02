//! The receiver for a `rail_dovetail`: a block `block_width` across, `block_depth` deep
//! and `length` long with the slot the rail slides in, the rail grown by `clearance`
//! (25 by 6 by 20 at the defaults). It is `rail15_housing` with the rail's `width`
//! free, and at `width` 15 it is `rail15_housing`, solid for solid. Its `width` and
//! `depth` must match the rail's. Not yet printed on its own.
//!
//! **Frame:** the rail's: the slot runs along x from 0 to `length`, centred on y = 0;
//! the mating face, `clearance` off the rail's root, at z = -`clearance`, and the block
//! below it, down to z = -`clearance` - `block_depth`.
//!
//! **Slot:** the rail's profile grown by `clearance` normal to every face, so its
//! widest point is `width` + 2 x `clearance` and the rounds stay concentric; the lip is
//! sharp from a clearance of 0.20 up. `end_taper` lead-ins open the mouth at both ends,
//! and the housing's own `printer_width_offset` widens the slot in the model, half to
//! each side.
//!
//! **In an assembly:** `body()` returns the block and, as a cut tool, the slot,
//! reaching 1 above the face and past both ends: to put several slots side by side, cut
//! each slot tool from one block (`rail_catch` does).
//!
//! **Print:** on its back, the slot up: the slot's flanks lean in 30 deg from the
//! vertical, so it needs no supports.

use super::rail_dovetail::{fixed_less_width, width};
use super::rail15_housing::{Rail15Housing, housing};
use crate::primitive::{Page, Primitive, grouped, iso_dim};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param};

#[derive(Debug)]
pub struct RailDovetailHousing;

impl Primitive for RailDovetailHousing {
    fn page(&self) -> Page {
        Page {
            fits: vec![("rail_dovetail", "a rail of the same width slid in, built at the same origin")],
            iso: vec![
                iso_dim(
                    ["0", "-block_width / 2", "-clearance - block_depth"],
                    ["length", "-block_width / 2", "-clearance - block_depth"],
                    "-y",
                    1.0,
                    "length",
                ),
                iso_dim(
                    ["length", "-block_width / 2", "-clearance - block_depth"],
                    ["length", "block_width / 2", "-clearance - block_depth"],
                    "+x",
                    1.0,
                    "block_width",
                ),
                iso_dim(
                    ["length", "block_width / 2", "-clearance - block_depth"],
                    ["length", "block_width / 2", "-clearance"],
                    "+y",
                    1.0,
                    "block_depth",
                ),
            ],
            ..Rail15Housing.page()
        }
    }
    fn shape_on_page(&self) -> bool {
        false
    }
    fn source(&self) -> &'static str {
        include_str!("rail_dovetail_housing.rs")
    }
    fn derived_on_page(&self) -> bool {
        true
    }
    fn key(&self) -> &'static str {
        "rail_dovetail_housing"
    }
    fn title(&self) -> &'static str {
        "Dovetail rail housing"
    }
    fn params(&self) -> Vec<Param> {
        let mut p = vec![width()];
        p.extend(housing());
        grouped(&[("Variable", &p)])
    }
    fn fixed(&self) -> Vec<Named> {
        fixed_less_width()
    }
    fn derived(&self) -> Vec<Named> {
        Rail15Housing.derived()
    }
    fn checks(&self) -> Vec<Check> {
        Rail15Housing.checks()
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        Rail15Housing.build(b)
    }
}
