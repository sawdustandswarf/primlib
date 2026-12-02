//! Two templates for putting text on a board: up to six lines, each with its own font,
//! size, place and justification, cut through a plate that lies on the board's face,
//! registered by fences that hook over the board's edges, each switched on or off.
//! Trace the letters with a pencil, paint through them, or rout them with a
//! bearing-guided bit.
//!
//! The letters' centres (the middle of O, A, B, 4, 8 ...) are held by thin bridges
//! across each line, as long as the line. **Template A** has its bridges at `bar_a1`
//! and `bar_a2` of each line's capital height, **template B** at `bar_b1` and `bar_b2`,
//! so each covers what the other's bridges hide: go over the letters with A, then again
//! with B. Both register on the same fences, so they line up. With a stencil font, set
//! `bridges` to 0 and use either. The result is a compound of `{name}_a` and
//! `{name}_b`.
//!
//! **Frame:** the origin is the template's centre, on the board's face (z = 0), with
//! the board below it. The plate lies on the face from z = 0 to `thickness`, `length`
//! along x and `width` along y, fences included; the text reads along +x, its tops
//! towards +y.
//!
//! **Text:** `lines` lines (1 to 6) are placed from the text's origin, (`origin_x`,
//! `origin_y`) from the template's centre, the centre itself by default. Line i's
//! anchor is (`line{i}_x`, `line{i}_y`) from the origin; by default the lines are
//! stacked down, `text_size` + `line_gap` apart, centred on the origin. `h{i}` sets
//! where the anchor is along the line (0 left, 1 centre, 2 right) and `v{i}` where it
//! is up the capitals (0 top, 1 middle, 2 the baseline). Each line's `font{i}` and
//! `size{i}` follow `font` and `text_size` unless set.
//!
//! **Fences:** `fence_top`, `fence_bottom`, `fence_left` and `fence_right` (1 on, 0
//! off) put a fence under the plate along that edge, `fence_t` thick, reaching
//! `fence_depth` down the board's edge, `clearance` off it. Push the template against
//! the fenced edges: two fences on adjacent sides locate it on a corner; one alone sets
//! only its distance from that edge, as for text in the middle of a large board. The
//! text must stay on the board, inside the fences (`x_lo` to `x_hi`, `y_lo` to `y_hi`).
//!
//! **Router:** the bearing rides the template's walls, so `thickness` must be at least
//! the bearing's height, every stroke at least `bit_d` wide (the routed letters' inside
//! corners are rounded to `bit_d` / 2), and each bridge of A at least `bridge_w` +
//! `bit_d` from each of B's, so B can rout what A's bridges hid.
//!
//! **Print** each template top face down: the fences stand up, and nothing overhangs.
//! The text, fonts and sizes are sheet cells: edit them and recompute. The build can't
//! check what it can't see before the text is drawn: a line running off the plate's
//! ends, and a letter whose centre the bridges don't hold (it shows as a separate solid
//! in its template). The default bridge heights hold the capitals and digits of the
//! default font.

use crate::primitive::{Page, Primitive, check, dim, grouped, named, param};
use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param};

const FONT: &str = "/usr/share/fonts/liberation/LiberationSans-Bold.ttf";
/// The most lines of text.
const LINES: usize = 6;
const WORDS: [&str; LINES] = ["OAK", "48", "LINE 3", "LINE 4", "LINE 5", "LINE 6"];

fn text() -> Vec<Param> {
    vec![
        param("lines", "2", "lines of text in use: 1 to 6"),
        param("text_size", "40", "capital height of the letters (each line's default)"),
        param(
            "font",
            &format!("'{FONT}"),
            "the font file (each line's default); it must be installed where the file is opened",
        ),
        param("line_gap", "12", "between the lines, capital to capital, y (for the default line positions)"),
        param("origin_x", "0", "the text's origin from the template's centre, x"),
        param("origin_y", "0", "the text's origin from the template's centre, y"),
    ]
}

fn plate() -> Vec<Param> {
    vec![
        param("length", "160", "the template's overall size, x, fences included"),
        param("width", "120", "the template's overall size, y, fences included"),
        param("thickness", "6", "the plate's thickness, z: at least the guide bearing's height for a router"),
        param("bit_d", "6.35", "the router's guide bearing (or bit) diameter; 0 for a pencil or paint"),
        param("clearance", "0.2", "between the fences and the board's edges"),
    ]
}

fn fences() -> Vec<Param> {
    vec![
        param("fence_top", "0", "1: a fence along the top edge (+y), hooking over the board's edge; 0: none"),
        param("fence_bottom", "1", "1: a fence along the bottom edge (-y); 0: none"),
        param("fence_left", "1", "1: a fence along the left edge (-x); 0: none"),
        param("fence_right", "0", "1: a fence along the right edge (+x); 0: none"),
        param("fence_t", "3", "each fence's thickness"),
        param("fence_depth", "6", "how far each fence reaches down the board's edge"),
    ]
}

/// Line i's text, font, size, place and justification.
fn line_params(i: usize) -> Vec<Param> {
    vec![
        param(&format!("text{i}"), &format!("'{}", WORDS[i - 1]), &format!("line {i}'s text")),
        param(&format!("font{i}"), "=font", &format!("line {i}'s font file")),
        param(&format!("size{i}"), "=text_size", &format!("line {i}'s capital height")),
        param(&format!("line{i}_x"), "0", &format!("line {i}'s anchor from the origin, x")),
        param(
            &format!("line{i}_y"),
            &format!("=(lines - 1) / 2 * (text_size + line_gap) - {} * (text_size + line_gap)", i - 1),
            &format!("line {i}'s anchor from the origin, y (default: the lines stacked, centred on the origin)"),
        ),
        param(
            &format!("h{i}"),
            "1",
            &format!("line {i}'s horizontal justification on its anchor: 0 left, 1 centre, 2 right"),
        ),
        param(
            &format!("v{i}"),
            "1",
            &format!(
                "line {i}'s vertical justification on its anchor: 0 top, 1 middle, 2 bottom (the baseline), of the capital height"
            ),
        ),
    ]
}

fn detail() -> Vec<Param> {
    vec![
        param("bridges", "1", "1: bridges hold the letters' centres; 0: none, for a stencil font"),
        param("bridge_w", "1.5", "each bridge's width, y"),
        param("bar_a1", "0.19", "template A's lower bridge, as a fraction of the capital height"),
        param("bar_a2", "0.62", "template A's upper bridge"),
        param("bar_b1", "0.41", "template B's lower bridge"),
        param("bar_b2", "0.82", "template B's upper bridge"),
    ]
}

fn line_derived(i: usize) -> Vec<Named> {
    vec![
        named(&format!("ax{i}"), &format!("origin_x + line{i}_x"), &format!("line {i}'s anchor, x")),
        named(&format!("ay{i}"), &format!("origin_y + line{i}_y"), &format!("line {i}'s anchor, y")),
        named(
            &format!("az{i}"),
            &format!("lines > {i} - 0.5 ? -1 : -1000"),
            &format!("line {i}'s text, z: just under the plate, or well below it when not in use"),
        ),
        named(
            &format!("zb{i}"),
            &format!("bridges > 0.5 ? (lines > {i} - 0.5 ? -1 : -1000) : -1000"),
            &format!("line {i}'s bridges: in the plate, or below it (no bridges, or the line not in use)"),
        ),
        named(
            &format!("lo{i}"),
            &format!("ay{i} - (v{i} < 0.5 ? size{i} : (v{i} < 1.5 ? size{i} / 2 : 0))"),
            &format!("line {i}'s baseline (the bottom of its capitals), y"),
        ),
    ]
}

fn line_checks(i: usize) -> Vec<Check> {
    let on = format!("lines < {i} - 0.5 ? 1 : ");
    vec![
        check(
            &format!("{on}(lo{i} - y_lo - bit_d / 2 - 1)"),
            &format!("line {i} runs off the board's area at the bottom (y)"),
        ),
        check(
            &format!("{on}(y_hi - lo{i} - size{i} - bit_d / 2 - 1)"),
            &format!("line {i} runs off the board's area at the top (y)"),
        ),
        check(&format!("{on}size{i}"), &format!("line {i}'s size must be positive")),
        check(&format!("(h{i} + 0.5) * (2.5 - h{i})"), &format!("h{i} must be 0, 1 or 2")),
        check(&format!("(v{i} + 0.5) * (2.5 - v{i})"), &format!("v{i} must be 0, 1 or 2")),
    ]
}

#[derive(Debug)]
pub struct Stencil;

impl Primitive for Stencil {
    fn page(&self) -> Page {
        Page {
            views: vec![
                dim(
                    "side",
                    "u",
                    ["0", "-width / 2", "-fence_depth"],
                    &[["0", "width / 2", "-fence_depth"]],
                    1.0,
                    "width",
                ),
                dim("side", "v", ["0", "width / 2", "0"], &[["0", "width / 2", "thickness"]], -1.0, "thickness"),
                dim("side", "v", ["0", "-width / 2", "-fence_depth"], &[["0", "-width / 2", "0"]], 1.0, "fence_depth"),
                dim(
                    "front",
                    "u",
                    ["-length / 2", "0", "-fence_depth"],
                    &[["length / 2", "0", "-fence_depth"]],
                    1.0,
                    "length",
                ),
                dim(
                    "top",
                    "v",
                    ["origin_x + line1_x", "lo1", "thickness"],
                    &[["origin_x + line1_x", "lo1 + size1", "thickness"]],
                    -1.0,
                    "text_size",
                ),
                dim("top", "mark", ["origin_x", "origin_y", "thickness"], &[], 0.0, ""),
            ],
            ..Page::default()
        }
    }
    fn source(&self) -> &'static str {
        include_str!("stencil.rs")
    }
    fn key(&self) -> &'static str {
        "stencil"
    }
    fn title(&self) -> &'static str {
        "Stencil"
    }
    fn params(&self) -> Vec<Param> {
        let lines: Vec<(String, Vec<Param>)> = (1..=LINES).map(|i| (format!("Line {i}"), line_params(i))).collect();
        let (p, f, t, d) = (plate(), fences(), text(), detail());
        let mut sections: Vec<(&str, &[Param])> = vec![("Plate", &p), ("Fences", &f), ("Text", &t)];
        sections.extend(lines.iter().map(|(h, ps)| (h.as_str(), ps.as_slice())));
        sections.push(("Detail", &d));
        grouped(&sections)
    }
    fn derived(&self) -> Vec<Named> {
        let sizes = (1..=LINES).map(|i| format!("size{i}")).collect::<Vec<_>>().join("; ");
        let mut d = vec![
            named(
                "x_lo",
                "-length / 2 + (fence_left > 0.5 ? fence_t + clearance : 0)",
                "the board's area under the template, left end: inside the left fence, if any",
            ),
            named("x_hi", "length / 2 - (fence_right > 0.5 ? fence_t + clearance : 0)", "and its right end"),
            named("y_lo", "-width / 2 + (fence_bottom > 0.5 ? fence_t + clearance : 0)", "and its bottom edge"),
            named("y_hi", "width / 2 - (fence_top > 0.5 ? fence_t + clearance : 0)", "and its top edge"),
            named(
                "sep",
                &format!(
                    "min(abs(bar_a1 - bar_b1); abs(bar_a1 - bar_b2); abs(bar_a2 - bar_b1); abs(bar_a2 - bar_b2)) * min({sizes})"
                ),
                "the closest bridges of A and B, centre to centre, on the smallest line",
            ),
        ];
        d.extend((1..=LINES).flat_map(line_derived));
        d
    }
    fn checks(&self) -> Vec<Check> {
        let mut c = vec![
            check(&format!("(lines - 0.5) * ({LINES} + 0.5 - lines)"), &format!("lines must be 1 to {LINES}")),
            check(
                "sep - bridge_w - bit_d + 0.000001",
                "A's and B's bridges are closer than bridge_w + bit_d: B can't rout what A's bridges hide",
            ),
            check("bridge_w", "bridge_w must be positive"),
            check(
                "min(bar_a1; bar_a2; bar_b1; bar_b2) * (1 - max(bar_a1; bar_a2; bar_b1; bar_b2))",
                "each bridge must lie within the capital height (between 0 and 1)",
            ),
            check("thickness", "thickness must be positive"),
            check("fence_t", "fence_t must be positive"),
            check("fence_depth", "fence_depth must be positive"),
            check("x_hi - x_lo - 2 * bit_d - 2", "the fences leave too little of the board's area"),
            check("y_hi - y_lo - 2 * bit_d - 2", "the fences leave too little of the board's area"),
        ];
        c.extend((1..=LINES).flat_map(line_checks));
        c
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let plate = b.box_("plate", ("-length / 2", "length / 2"), ("-width / 2", "width / 2"), ("0", "thickness"));
        // each fence under its edge, or (off) a sliver inside the plate, which the fuse absorbs
        let top = b.box_(
            "fence_top",
            ("-length / 2", "length / 2"),
            ("width / 2 - fence_t", "width / 2"),
            ("fence_top > 0.5 ? -fence_depth : 0.001", "0.01"),
        );
        let bottom = b.box_(
            "fence_bottom",
            ("-length / 2", "length / 2"),
            ("-width / 2", "-width / 2 + fence_t"),
            ("fence_bottom > 0.5 ? -fence_depth : 0.001", "0.01"),
        );
        let left = b.box_(
            "fence_left",
            ("-length / 2", "-length / 2 + fence_t"),
            ("-width / 2", "width / 2"),
            ("fence_left > 0.5 ? -fence_depth : 0.001", "0.01"),
        );
        let right = b.box_(
            "fence_right",
            ("length / 2 - fence_t", "length / 2"),
            ("-width / 2", "width / 2"),
            ("fence_right > 0.5 ? -fence_depth : 0.001", "0.01"),
        );
        let body = b.fuse("body", &[plate, top, bottom, left, right]);
        let strings: Vec<Node> = (1..=LINES)
            .map(|i| {
                let at = (format!("ax{i}"), format!("ay{i}"), format!("az{i}"));
                b.shapestring(
                    &format!("line{i}_string"),
                    format!("text{i}"),
                    format!("font{i}"),
                    format!("size{i}"),
                    at,
                    format!("v{i} * 3 + h{i}"),
                )
            })
            .collect();
        // z -1 to thickness + 1
        let lines: Vec<Node> = strings
            .iter()
            .enumerate()
            .map(|(k, &s)| b.extrude(&format!("line{}", k + 1), s, "thickness + 2", None))
            .collect();
        let letters = b.fuse("letters", &lines);
        // each template: the plate less the letters, less its bridges
        let mut parts = vec![];
        for t in ["a", "b"] {
            let mut bars = vec![];
            for (k, &s) in strings.iter().enumerate() {
                let i = k + 1;
                let (lo, hi) = b.extent(s, "x");
                let x = (format!("{lo} - 0.2"), format!("{hi} + 0.2"));
                for j in [1, 2] {
                    let y = format!("lo{i} + bar_{t}{j} * size{i}");
                    bars.push(b.box_(
                        &format!("{t}_bar{i}{j}"),
                        x.clone(),
                        (format!("{y} - bridge_w / 2"), format!("{y} + bridge_w / 2")),
                        (format!("zb{i}"), format!("zb{i} + thickness + 2")),
                    ));
                }
            }
            let cutter = b.cut(&format!("{t}_cutter"), letters, &bars);
            parts.push(b.cut(t, body, &[cutter]));
        }
        Ok(b.compound("", &parts))
    }
}
