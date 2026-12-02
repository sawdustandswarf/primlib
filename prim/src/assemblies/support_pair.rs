//! SUPPORT PAIR: a half-cylinder support and its mirror image, a whole
//! round support in two halves that break away apart.
//!
//! The second half is the first mirrored across the xz plane, `split` apart
//! along y: under a round part, each half breaks away on its own side.

use crate::composite::{Composite, Kind, Part, Placer, part};
use crate::primitive::{check, param};
use crate::{Check, Error, Param};

const SHARED: [&str; 6] = ["radius", "height", "line_w", "layer_h", "gap_lines", "interface_gap"];

#[derive(Debug)]
pub struct SupportPair;

impl Composite for SupportPair {
    fn key(&self) -> &'static str {
        "support_pair"
    }
    fn title(&self) -> &'static str {
        "Support pair"
    }
    fn kind(&self) -> Kind {
        Kind::Assembly
    }
    fn params(&self) -> Vec<Param> {
        vec![
            param("radius", "5", "the supported circle's radius"),
            param("height", "3", "from the face below to the face it holds up"),
            param("split", "0.4", "between the halves' flat sides"),
            param("line_w", "0.44", "the printer's line width"),
            param("layer_h", "0.2", "the printer's layer height"),
            param("gap_lines", "4", "lines between the rings"),
            param("interface_gap", "0.1", "under the supported face"),
        ]
    }
    fn checks(&self) -> Vec<Check> {
        vec![check("split >= 0", "split can't be negative")]
    }
    fn parts(&self) -> Vec<Part> {
        let bind: Vec<(&str, &str)> = SHARED.iter().map(|n| (*n, *n)).collect();
        vec![
            part("half", "support_half", &bind).colour([0.10, 0.62, 0.62]),
            part("mirrored", "support_half", &bind).mirror("y").colour([0.93, 0.66, 0.18]),
        ]
    }
    fn place(&self, r: &mut Placer) -> Result<usize, Error> {
        let a = r.instance("a", "half", ("0", "split / 2", "0"), &[])?;
        let b = r.instance("b", "mirrored", ("0", "-split / 2", "0"), &[])?;
        Ok(r.group("pair", &[a, b]))
    }
}
