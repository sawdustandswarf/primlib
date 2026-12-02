//! The Topeak rail's specification (`make_topeak_rail_spec.py`): the
//! working by hand, figures sliced from the real solids, and a table
//! measuring them; Err if any measurement differs from its design by more
//! than 0.0005.

use primlib_prim::Error;

use crate::docs::{page, table};
use crate::draw::{Curve, P2};
use crate::spec::{
    Drawing, EXTRA_CSS, Part, Rows, START, T, arc_length, crossings, ends, extent, extremes, figure, flank_angle, gap,
    make, points, prism_x, radii, raised, rows, sample, span, width_at,
};

const CLEARANCE: f64 = 0.30;
const TAPER: f64 = 0.5;
const CLEARANCES: [&str; 4] = ["0.20", "0.30", "0.40", "0.50"];
/// How far above a rack's face the rail's root sits, mm.
const SEAT: f64 = 0.15;

/// The working by hand, independent of the primitives.
struct Numbers {
    c: f64,
    width: f64,
    depth: f64,
    r_tip: f64,
    r_root: f64,
    offset: f64,
    groove: f64,
    g_depth: f64,
    base_depth: f64,
    t_tip: f64,
    t_root: f64,
    tip_hw: f64,
    root_hw: f64,
    width_check: f64,
    neck: f64,
    support: f64,
    groove_top: f64,
    slot_widest: f64,
    mouth: f64,
    lip: f64,
    guide_foot: f64,
    guide_top: f64,
}

impl Numbers {
    fn new(c: f64) -> Numbers {
        let half = 30f64.to_radians().tan();
        let (width, depth, r_tip, r_root) = (61.4, 6.35, 0.7, 1.0);
        let (groove, g_depth) = (19.95, 1.2);
        let t_tip = r_tip / half;
        let t_root = r_root / half;
        let run = depth / 60f64.to_radians().tan();
        let tip_hw = width / 2.0 + t_tip - r_tip;
        let root_hw = tip_hw - run;
        let neck = 2.0 * (root_hw + t_root - r_root);
        let guide_foot = groove + 2.0 * (c - c * 2f64.sqrt());
        Numbers {
            c,
            width,
            depth,
            r_tip,
            r_root,
            offset: 0.2,
            groove,
            g_depth,
            base_depth: 2.0,
            t_tip,
            t_root,
            tip_hw,
            root_hw,
            width_check: 2.0 * (tip_hw - t_tip + r_tip),
            neck,
            support: 2.0 * (root_hw + t_root),
            groove_top: groove - 2.0 * g_depth,
            slot_widest: width + 2.0 * c,
            mouth: neck + 2.0 * c,
            lip: r_root - c,
            guide_foot,
            guide_top: guide_foot - 2.0 * g_depth,
        }
    }
}

/// The slot's width, cut level at `z`: wall to wall, ignoring the block's sides.
fn slot_outer(cs: &[Curve], z: f64) -> f64 {
    let ys: Vec<P2> = crossings(cs, 1, z).into_iter().filter(|y| y.abs() < 80.0 / 2.0 - 0.5).map(|y| [y, z]).collect();
    span(&ys, 0)
}

/// The width between the section's corners at level `z`, near the centre line.
fn corner_span(cs: &[Curve], z: f64) -> f64 {
    let pts: Vec<P2> = ends(cs).into_iter().filter(|p| (p[1] - z).abs() < 1e-6 && p[0].abs() < 15.0).collect();
    span(&pts, 0)
}

/// The z range of the section on its centre line.
fn centre_z(cs: &[Curve]) -> (f64, f64) {
    let zs = crossings(cs, 0, 0.0);
    (zs.iter().copied().fold(f64::INFINITY, f64::min), zs.iter().copied().fold(f64::NEG_INFINITY, f64::max))
}

fn fig_rail(n: &Numbers, loops: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([-38.5, 42.0, -10.5, 7.2], 10.5);
    d.solid(loops);
    d.line([n.root_hw, 0.0], [n.tip_hw, -n.depth], "build");
    d.line([-n.root_hw, 0.0], [-n.tip_hw, -n.depth], "build");
    d.dot(n.width / 2.0, n.r_tip - n.depth);
    d.dot(-n.width / 2.0, n.r_tip - n.depth);
    d.across(-n.width / 2.0, n.width / 2.0, n.r_tip - n.depth, -9.6, &format!("width {:.2}", n.width), "700");
    d.across(-n.groove / 2.0, n.groove / 2.0, -n.depth, -7.6, "groove_width 19.95", "normal");
    d.down(-n.depth, 0.0, -n.root_hw, -35.6, "depth 6.35");
    d.down(0.0, n.base_depth, n.support / 2.0, 32.5, "");
    d.text([33.2, 0.7], "base_depth 2.00", START);
    d.across(
        -n.support / 2.0,
        n.support / 2.0,
        n.base_depth,
        4.6,
        &format!("base_width -1: the root including its radius, {:.2}", n.support),
        "normal",
    );
    d.arc([n.tip_hw, -n.depth], 7.0, 120.0, 180.0);
    d.text([n.tip_hw - 9.8, -4.3], "angle 60°", T::default());
    d.leader([n.tip_hw - n.t_tip + 0.5, n.r_tip - n.depth - 0.5], [34.5, -8.2], "tip_radius 0.70", "start");
    d.leader([n.root_hw + n.t_root - 0.71, -0.29], [34.0, -2.6], "root_radius 1.00", "start");
    figure(
        &d,
        "the rail, dimensioned",
        "The rail at its defaults, section across its length, tip down as modelled, true scale. Blue is a slice of the real part. Red dashes are the flanks carried to the sharp corners. Red dots are the two points the width is measured between, 0.70 above the tip face, where the tangent to the radius is vertical.",
    )
}

fn fig_groove(n: &Numbers, loops: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([-14.0, 14.0, -9.2, -2.6], 30.0);
    d.solid(loops);
    d.across(-n.groove / 2.0, n.groove / 2.0, -n.depth, -7.3, "groove_width 19.95, at the tip face", "700");
    d.across(
        -n.groove_top / 2.0,
        n.groove_top / 2.0,
        -n.depth + n.g_depth,
        -8.4,
        &format!("{:.2} at its top", n.groove_top),
        "normal",
    );
    d.down(-n.depth, -n.depth + n.g_depth, n.groove / 2.0, 11.6, "groove_depth 1.20");
    d.text([-n.groove / 2.0 + 0.2, -4.6], "groove_angle 45°", START);
    figure(
        &d,
        "the centre groove",
        "Detail of the centre groove. It is sized so the rack's centre step clears: the step measures 19.05 at its foot and 1 to 1.3 high.",
    )
}

fn fig_root(n: &Numbers, loops: &[Vec<P2>]) -> String {
    let (cy, cz) = (n.root_hw + n.t_root, -n.r_root);
    let mut d = Drawing::new([cy - 3.2, cy + 2.8, cz - 2.5, cz + 3.4], 85.0);
    d.solid(loops);
    d.mark(cy, cz, 0.14);
    d.line([cy, cz], [cy - 0.707, cz + 0.707], "centre");
    d.text([cy + 0.25, cz - 0.1], "root_radius 1.00", START);
    d.across(cy - n.r_root, cy, cz, cz - 1.55, "", "normal");
    d.text([cy - 0.5, cz - 2.0], "1.00", T::default());
    figure(
        &d,
        "detail at the root",
        &format!(
            "Detail at the root, base_width -1. The radius turns the full 120° from the flank to the support's underside, and ends exactly at the support's edge, so half the support, {:.3}, is one radius more than half the neck, {:.3}.",
            n.support / 2.0,
            n.neck / 2.0
        ),
    )
}

fn fig_wide(n: &Numbers, loops: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([-42.0, 42.0, -8.0, 6.0], 10.0);
    d.solid(loops);
    d.across(-40.0, 40.0, n.base_depth, 4.4, "base_width 80", "normal");
    d.leader([n.root_hw + n.t_root - 0.71, -0.29], [36.0, -3.0], "root_radius 1.00", "middle");
    figure(
        &d,
        "base_width 80",
        "<b>base_width 80.</b> The root radii run into the support's underside, as at the default, and the support carries on past them. It must be wider than the root including its radius.",
    )
}

fn fig_clearance(n: &Numbers, rail: &[Vec<P2>], housing: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([-42.0, 42.0, -10.8, 4.0], 10.0);
    d.outline(housing, "var(--solid)", "var(--mate-edge)", 0.0, 1.2);
    d.solid(rail);
    figure(
        &d,
        "the clearance around the rail",
        &format!(
            "The clearance. The rail (blue, with base_width 80 so the face gap shows) and, in orange, the housing, whose slot is the rail grown {:.2} normal to every face, at true scale. The next three drawings zoom in.",
            n.c
        ),
    )
}

fn fig_zoom_tip(n: &Numbers, rail: &[Vec<P2>], slot: &[Vec<P2>]) -> String {
    let (cy, cz) = (n.tip_hw - n.t_tip, n.r_tip - n.depth);
    let mut d = Drawing::new([cy - 1.2, cy + 2.4, cz - 1.5, cz + 1.3], 170.0);
    d.outline(slot, "var(--solid)", "var(--mate-edge)", 0.0, 1.3);
    d.solid(rail);
    d.mark(cy, cz, 0.07);
    d.text([cy + 0.12, cz - 0.28], &format!("{:.2}", n.r_tip), T { colour: "var(--edge)", ..START });
    d.text([cy + 0.62, cz - 0.93], &format!("{:.2}", n.r_tip + n.c), T { colour: "var(--mate-edge)", ..START });
    d.across(cy + n.r_tip, cy + n.r_tip + n.c, cz, cz + 1.0, &format!("{:.2}", n.c), "700");
    d.text([cy + n.r_tip + n.c + 0.08, cz - 0.03], "widest", START);
    figure(
        &d,
        "detail at the tip",
        &format!(
            "Detail at the tip corner. The rail's radius and the slot's floor radius share a centre: {:.2} and {:.2}. The gap is {:.2} right round the corner.",
            n.r_tip,
            n.r_tip + n.c,
            n.c
        ),
    )
}

fn fig_zoom_lip(n: &Numbers, rail: &[Vec<P2>], slot: &[Vec<P2>]) -> String {
    let (cy, cz) = (n.root_hw + n.t_root, -n.r_root);
    let mut d = Drawing::new([cy - 2.2, cy + 2.0, cz - 1.5, cz + 2.0], 150.0);
    d.outline(slot, "var(--solid)", "var(--mate-edge)", 0.0, 1.3);
    d.solid(rail);
    d.mark(cy, cz, 0.07);
    d.text([cy + 0.1, cz + 0.12], &format!("lip radius {:.2}", n.lip), T { colour: "var(--mate-edge)", ..START });
    d.leader([cy - 0.71, cz + 0.71], [cy - 1.9, cz + 1.65], "root_radius 1.00", "start");
    figure(
        &d,
        "detail at the mouth",
        &format!(
            "Detail at the root and the mouth. The lip's radius is root_radius - clearance, {:.2}, concentric with the rail's root radius, so the gap there is still {:.2}.",
            n.lip, n.c
        ),
    )
}

fn fig_zoom_guide(n: &Numbers, rail: &[Vec<P2>], slot: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([-13.0, 13.0, -8.4, -3.8], 32.0);
    d.outline(slot, "var(--solid)", "var(--mate-edge)", 0.0, 1.3);
    d.solid(rail);
    figure(
        &d,
        "the guide in the groove",
        &format!(
            "The housing's centre guide (orange) in the rail's groove (blue). The guide is the groove shrunk {:.2} normal to its faces: {:.2} at its foot and {:.2} high, with the floor {:.2} below the tip face.",
            n.c, n.guide_foot, n.g_depth, n.c
        ),
    )
}

fn fig_housing(n: &Numbers, loops: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([-44.0, 44.0, -15.4, 3.4], 9.8);
    d.solid(loops);
    let top = -n.c;
    d.across(-n.mouth / 2.0, n.mouth / 2.0, -n.r_root, 1.5, &format!("mouth, narrowest {:.2}", n.mouth), "normal");
    d.across(
        -n.slot_widest / 2.0,
        n.slot_widest / 2.0,
        n.r_tip - n.depth,
        -12.3,
        &format!("slot, widest {:.2} (width + 2 x clearance)", n.slot_widest),
        "700",
    );
    d.across(-40.0, 40.0, -10.0 - n.c, -14.5, "block_width 80", "normal");
    d.down(-10.0 - n.c, top, 40.0, 42.6, "block_depth 10");
    d.across(
        -n.guide_foot / 2.0,
        n.guide_foot / 2.0,
        -n.depth - n.c,
        -8.6,
        &format!("guide foot {:.2}", n.guide_foot),
        "normal",
    );
    figure(
        &d,
        "the housing, dimensioned",
        &format!(
            "The matching part: the housing at clearance {:.2}, section across its length, its mating face up, as modelled. Blue is a slice of the real part; the widths marked mouth and slot are the empty space.",
            n.c
        ),
    )
}

fn fig_taper_side(n: &Numbers, loops: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([-1.4, 6.0, -7.6, 2.5], 50.0);
    d.solid(loops);
    d.across(0.0, TAPER, -n.depth, -7.0, "", "normal");
    d.text([TAPER + 0.12, -7.08], &format!("end_taper {TAPER:.2}"), START);
    d.down(-n.depth, -n.depth + TAPER, 0.0, -0.75, &format!("{TAPER:.2}"));
    d.text([0.62, -5.75], "45°", START);
    d.text([3.3, -5.5], "tip face, depth 6.35 from here on", T::default());
    d.line([0.0, 0.0], [5.0, 0.0], "build");
    d.text(
        [2.5, 0.9],
        "the support, unchanged to the very end",
        T { colour: "var(--edge)", weight: "600", ..T::default() },
    );
    d.text([2.5, -0.45], "the root, z = 0", T { colour: "var(--edge)", ..T::default() });
    figure(
        &d,
        "the taper along the rail",
        &format!(
            "A slice along the rail through its tip face, 15 off the centre line, at one end, end_taper {TAPER:.1}. The rail carries on to the right. Its tip face comes in at 45° to the full depth; the flanks and the groove do the same, shown next."
        ),
    )
}

fn fig_taper_rail(n: &Numbers, full: &[Vec<P2>], end: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([5.0, 36.0, -8.0, 3.0], 27.0);
    d.solid(full);
    d.outline(end, "var(--mate)", "var(--mate-edge)", 0.55, 1.2);
    d.across(n.groove / 2.0, n.width / 2.0, n.r_tip - n.depth, -7.5, "half the width, between the lead-ins", "normal");
    figure(
        &d,
        "the rail's end profile",
        &format!(
            "The right half of the rail's profile at its very end (orange) over its full profile (blue), end_taper {TAPER:.1}. Every face of the tongue comes in {TAPER:.2}, normal to itself, and the groove opens by the same. The support stays."
        ),
    )
}

fn fig_taper_slot(n: &Numbers, full: &[Vec<P2>], end: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([4.0, 41.0, -11.0, 0.3], 23.0);
    d.outline(end, "var(--mate)", "var(--mate-edge)", 0.55, 1.2);
    d.outline(full, "none", "var(--edge)", 0.0, 1.5);
    figure(
        &d,
        "the slot's end profile",
        &format!(
            "The right half of the housing at its very end (orange), and in blue the outline of the slot between the lead-ins, clearance {:.2}, end_taper {TAPER:.1}. Each face of the slot is {TAPER:.2} further out at the end, and the guide {TAPER:.2} smaller, so the opening meets the rail with room to spare.",
            n.c
        ),
    )
}

fn fig_mated(rail: &[Vec<P2>], housing: &[Vec<P2>], label: &str, caption: &str) -> String {
    let mut d = Drawing::new([-42.0, 42.0, -10.8, 4.2], 10.0);
    d.outline(housing, "var(--mate)", "var(--mate-edge)", 0.85, 1.5);
    d.solid(rail);
    d.text([0.0, 0.5], label, T { colour: "var(--edge)", weight: "600", ..T::default() });
    d.text([-37.0, -6.0], "housing", T { colour: "var(--mate-edge)", weight: "600", ..T::default() });
    figure(&d, label, caption)
}

/// The loops each figure draws.
struct Cuts {
    rail: Vec<Vec<P2>>,
    wide: Vec<Vec<P2>>,
    housing: Vec<Vec<P2>>,
    taper_rail: Vec<Vec<P2>>,
    taper_slot: Vec<Vec<P2>>,
    taper_rail_end: Vec<Vec<P2>>,
    taper_slot_end: Vec<Vec<P2>>,
    taper_side: Vec<Vec<P2>>,
}

/// The rail at the design size (offset 0) unless `sets` says otherwise.
fn rail(sets: &[(&str, &str)]) -> Result<Part, Error> {
    let mut all = vec![("printer_width_offset", "0")];
    all.extend_from_slice(sets);
    make("topeak_rail", &all)
}

fn verify(n: &Numbers) -> Result<(Vec<Vec<String>>, Cuts), Error> {
    let taper = TAPER.to_string();
    let r0 = rail(&[])?;
    let wide = rail(&[("base_width", "80")])?;
    let offset = rail(&[("printer_width_offset", "0.8")])?;
    let offset_h = make("topeak_rail_housing", &[("printer_width_offset", "0.8")])?;
    let offset_neg = make("topeak_rail_housing", &[("printer_width_offset", "-0.3")])?;
    let housings: Vec<(&str, Part)> = CLEARANCES
        .iter()
        .map(|c| Ok((*c, make("topeak_rail_housing", &[("clearance", c)])?)))
        .collect::<Result<_, Error>>()?;
    let taper_rail = rail(&[("end_taper", &taper)])?;
    let taper_wide = rail(&[("end_taper", &taper), ("base_width", "80")])?;
    let taper_h = make("topeak_rail_housing", &[("end_taper", &taper)])?;
    let default = make("topeak_rail", &[])?;
    let housing = &housings[1].1;
    let x = 10.0;
    let (s_rail, s_wide, s_housing) = (r0.section(x), wide.section(x), housing.section(x));
    let (s_offset, s_offset_neg) = (offset.section(x), offset_neg.section(x));
    let (s_taper_rail, s_taper_h) = (taper_rail.section(x), taper_h.section(x));
    let tip = -n.depth;
    let level = n.r_tip - n.depth;
    let mut r = Rows::default();
    r.row("Width, offset 0", n.width, extent(&s_rail, 0), "bounding box of the solid");
    r.row(
        "Model width at the default offset",
        n.width + n.offset,
        extent(&default.section(x), 0),
        "61.40 + 0.20; bounding box of the solid",
    );
    r.row(
        "Default offset on the sheet",
        n.offset,
        default.alias("printer_width_offset")?,
        "RailDefault_printer_width_offset",
    );
    r.row("Width, base_width 80", n.width, width_at(&s_wide, level), "level slice, 0.70 above the tip");
    for (name, v) in [
        ("width", n.width),
        ("angle", 60.0),
        ("depth", n.depth),
        ("tip_radius", n.r_tip),
        ("root_radius", n.r_root),
        ("groove_width", n.groove),
        ("groove_depth", n.g_depth),
        ("groove_angle", 45.0),
    ] {
        r.row(&format!("Fixed on the sheet: {name}"), v, r0.alias(name)?, &format!("Rail_{name}"));
    }
    let rr = radii(&s_rail, 6);
    r.row("Angle on the solid", 60.0, flank_angle(&s_rail), "from the flank's end points");
    r.row("Tip radius on the solid", n.r_tip, rr[0], "smallest arc in the slice");
    r.row("Root radius on the solid", n.r_root, *rr.last().unwrap_or(&f64::NAN), "largest arc in the slice");
    let arc120 = 120f64.to_radians();
    r.row(
        "Root radius, arc length on the solid",
        arc120,
        arc_length(&s_rail, n.r_root),
        "the full 120° turn, 1.00 x 120° in radians",
    );
    r.row("Root radius, arc length, base_width 80", arc120, arc_length(&s_wide, n.r_root), "the same");
    r.row("Support width, defaults", n.support, width_at(&s_rail, 1.0), "level slice through the support");
    r.row("Neck, defaults", n.neck, width_at(&s_rail, -n.r_root), "level slice at the root radii's vertical tangent");
    r.row("Depth plus base_depth", n.depth + n.base_depth, extent(&s_rail, 1), "bounding box");
    r.row("Groove width at the tip face", n.groove, corner_span(&s_rail, tip), "its two corners in the section");
    r.row(
        "Groove width at its top",
        n.groove_top,
        corner_span(&s_rail, tip + n.g_depth),
        "its two corners in the section",
    );
    r.row("Groove depth", n.g_depth, centre_z(&s_rail).0 - tip, "on the centre line");
    r.row(
        "Slot widest, clearance 0.30",
        n.slot_widest,
        slot_outer(&s_housing, level),
        "width + 2 x 0.30; level slice at the floor radii's vertical tangent",
    );
    r.row(
        "Mouth, narrowest, clearance 0.30",
        n.mouth,
        slot_outer(&s_housing, -n.r_root),
        "level slice at the lip radii's vertical tangent",
    );
    r.row(
        "Guide at its foot, clearance 0.30",
        n.guide_foot,
        corner_span(&s_housing, tip - n.c),
        "its two corners in the section",
    );
    r.row(
        "Guide at its top, clearance 0.30",
        n.guide_top,
        corner_span(&s_housing, tip - n.c + n.g_depth),
        "its two corners in the section",
    );
    r.row("Guide height, clearance 0.30", n.g_depth, centre_z(&s_housing).1 - (tip - n.c), "on the centre line");
    for (c, h) in &housings {
        let over = r0.overlap(&h.solid, [0.0; 3]) + wide.overlap(&h.solid, [0.0; 3]);
        let s_h = h.section(x);
        let cv: f64 = c.parse().unwrap_or(f64::NAN);
        r.row(
            &format!("Gap, clearance {c}, base_width 80"),
            cv,
            gap(&s_wide, &s_h),
            &format!("closest points; overlap {over:.3} mm³"),
        );
        r.row(&format!("Gap, clearance {c}, base_width -1"), cv, gap(&s_rail, &s_h), "closest points on the solids");
    }
    let tip_e = tip + TAPER;
    let (rail_end, h_end) = (taper_rail.end(0.0), taper_h.end(0.0));
    let (end_rail, end_h) = (ends(&rail_end), ends(&h_end));
    let end_radii = radii(&rail_end, 4);
    let tongue: Vec<P2> = points(&rail_end).into_iter().filter(|p| p[1] < -1.0).collect();
    let groove_end: Vec<P2> =
        end_rail.iter().copied().filter(|p| p[0].abs() < 15.0 && (p[1] - tip_e).abs() < 1e-6).collect();
    let slot_mid: Vec<P2> = [extremes(&s_taper_h), sample(&s_taper_h, 60)]
        .concat()
        .into_iter()
        .filter(|p| p[0].abs() < 39.5 && tip - n.c - 0.01 < p[1] && p[1] < -n.c - 0.01)
        .collect();
    let slot_end: Vec<P2> = points(&h_end).into_iter().filter(|p| p[0].abs() < 39.5 && p[1] < -n.c - 0.01).collect();
    r.row(
        "end_taper 0.5: rail's width between the lead-ins",
        n.width,
        extent(&s_taper_rail, 0),
        "bounding box of the solid",
    );
    r.row(
        "end_taper 0.5: rail's width at the very end",
        n.width - 2.0 * TAPER,
        span(&tongue, 0),
        "end face, the tongue",
    );
    r.row(
        "end_taper 0.5: rail's depth at the very end",
        n.depth - TAPER + n.base_depth,
        span(&end_rail, 1),
        "end face, tip to support top",
    );
    r.row("end_taper 0.5: tip radius at the very end", n.r_tip - TAPER, end_radii[0], "smallest arc on the end face");
    r.row(
        "end_taper 0.5: root radius at the very end",
        n.r_root,
        *end_radii.last().unwrap_or(&f64::NAN),
        "largest arc on the end face",
    );
    r.row(
        "end_taper 0.5: groove at the very end",
        n.groove + 2.0 * TAPER * (2f64.sqrt() - 1.0),
        span(&groove_end, 0),
        "end face, at the tip; each side opens 0.5 normal to it",
    );
    r.row(
        "end_taper 0.5: support width, unchanged",
        n.support,
        width_at(&s_taper_rail, 1.0),
        "level slice through the support",
    );
    r.row("end_taper 0.5: gap in the housing", n.c, gap(&s_taper_rail, &s_taper_h), "closest points on the solids");
    r.row(
        "end_taper 0.5: gap, base_width 80",
        n.c,
        gap(&taper_wide.section(x), &s_taper_h),
        "closest points on the solids",
    );
    r.row(
        "end_taper 0.5: slot widest between the lead-ins",
        n.slot_widest,
        span(&slot_mid, 0),
        "section halfway along",
    );
    r.row("end_taper 0.5: slot widest at the very end", n.slot_widest + 2.0 * TAPER, span(&slot_end, 0), "end face");
    r.row(
        "end_taper 0.5: mating face, unchanged",
        -n.c,
        end_h.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max),
        "end face, top",
    );
    r.row(
        "Slide, rail into housing: worst overlap",
        0.0,
        taper_rail.slide_overlap(&taper_h),
        "20 positions along x, from clear of one end to clear of the other, mm³",
    );
    r.row("Offset 0.8: rail's width in the model", n.width + 0.8, extent(&s_offset, 0), "width + 0.8; bounding box");
    r.row("Offset 0.8: groove, unchanged", n.groove, corner_span(&s_offset, tip), "its two corners in the section");
    r.row("Offset 0.8: depth plus base_depth, unchanged", n.depth + n.base_depth, extent(&s_offset, 1), "bounding box");
    r.row("Offset 0.8: angle, unchanged", 60.0, flank_angle(&s_offset), "from the flank's end points");
    r.row(
        "Offset 0.8 on both parts: gap, unchanged",
        n.c,
        gap(&s_offset, &offset_h.section(x)),
        "closest points on the solids",
    );
    r.row("Housing offset -0.3: slot widest", n.slot_widest - 0.3, slot_outer(&s_offset_neg, level), "level slice");
    r.row(
        "Housing offset -0.3: guide, unchanged",
        n.guide_foot,
        corner_span(&s_offset_neg, tip - n.c),
        "its two corners in the section",
    );
    r.row("Housing offset -0.3: block width, unchanged", 80.0, extent(&s_offset_neg, 0), "bounding box");
    // The rack's centre step from the author's notes, 45 degree sides, on a floor at z.
    let seated = raised(&s_rail, SEAT);
    for high in [1.0, 1.3] {
        let (foot, floor) = (19.05, -6.35);
        let pts: [P2; 4] = [
            [-foot / 2.0, floor],
            [foot / 2.0, floor],
            [foot / 2.0 - high, floor + high],
            [-(foot / 2.0 - high), floor + high],
        ];
        let step: Vec<Curve> = (0..4).map(|i| Curve::Line(pts[i], pts[(i + 1) % 4])).collect();
        let over = r0.overlap(&prism_x(&pts, 20.0), [0.0, 0.0, SEAT]);
        r.row(
            &format!("Against the measured step, 19.05 x {}: overlap", crate::spec::py(high)),
            0.0,
            over,
            &format!("closest {:.3}", gap(&seated, &step)),
        );
    }
    r.check()?;
    let cuts = Cuts {
        rail: r0.loops(x),
        wide: wide.loops(x),
        housing: housing.loops(x),
        taper_rail: taper_rail.loops(x),
        taper_slot: taper_h.loops(x),
        taper_rail_end: taper_rail.end_loops(0.0),
        taper_slot_end: taper_h.end_loops(0.0),
        taper_side: taper_rail.side_loops(15.0),
    };
    Ok((r.rows, cuts))
}

/// The Topeak rail's specification, `topeak_rail_spec.html`.
pub fn topeak_rail() -> Result<String, Error> {
    let n = Numbers::new(CLEARANCE);
    let (checked, cuts) = verify(&n)?;
    let s = |x: &str| x.to_string();
    let clearance_rows: Vec<Vec<String>> = CLEARANCES
        .iter()
        .map(|c| {
            let m = Numbers::new(c.parse().unwrap_or(f64::NAN));
            vec![
                s(c),
                format!("{:.2}", m.slot_widest),
                format!("{:.2}", m.mouth),
                format!("{:.2}", m.lip),
                format!("{:.2}", m.guide_foot),
            ]
        })
        .collect();
    let body = [
        s("<h1>Topeak rail</h1>"),
        s(
            "<p class=\"sub\">Specification of <code>topeak_rail</code> and <code>topeak_rail_housing</code> · <a href=\"topeak_rail.html\">rail page</a> · <a href=\"topeak_rail_housing.html\">housing page</a> · <a href=\"../../index.html\">all primitives</a></p>",
        ),
        s(
            "<p class=\"warn\"><b>The width is 61.40, what the print should measure.</b> A PETG piece modelled at 61.6 printed at 61.4 and fits a real rack, a whisker tight, so the rail's default <code>printer_width_offset</code> is 0.20. Sizes and drawings on this page are the design size, offset 0, unless a row says otherwise. Eight <b>fixed parameters</b> define the shape, and the rail has no tolerance. All sizes are in mm.</p>",
        ),
        s("<h2>1. Parameters</h2>"),
        s("<h3>Fixed parameters</h3>"),
        table(
            &["", "name", "value", "what it is"],
            &[
                vec![
                    s("1"),
                    s("<code>width</code>"),
                    format!("{:.2}", n.width),
                    s("Outside width: between vertical tangents to the tip radii, what calipers read on the print"),
                ],
                vec![s("2"), s("<code>angle</code>"), s("60°"), s("Slope of the sides, flank to the tip face")],
                vec![
                    s("3"),
                    s("<code>depth</code>"),
                    s("6.35"),
                    s("Depth of the tongue, root to tip: 1/4\", set by the rack"),
                ],
                vec![s("4"), s("<code>tip_radius</code>"), s("0.70"), s("The two tip corners")],
                vec![s("5"), s("<code>root_radius</code>"), s("1.00"), s("The two root corners")],
                vec![s("6"), s("<code>groove_width</code>"), s("19.95"), s("The centre groove, at the tip face")],
                vec![s("7"), s("<code>groove_depth</code>"), s("1.20"), s("The centre groove, up from the tip face")],
                vec![
                    s("8"),
                    s("<code>groove_angle</code>"),
                    s("45°"),
                    s("Slope of the groove's sides to the tip face"),
                ],
            ],
            &[2],
        ),
        s("<h3>Variable parameters of the rail</h3>"),
        table(
            &["name", "default", "what it does"],
            &[
                vec![s("<code>length</code>"), s("20.00"), s("Rail length, along x")],
                vec![
                    s("<code>base_depth</code>"),
                    s("2.00"),
                    s("Depth of the support on the root. Must be more than 0: the root radius needs it"),
                ],
                vec![
                    s("<code>base_width</code>"),
                    s("-1.00"),
                    format!("Width of the support. -1: as wide as the root including its radius, {:.2}", n.support),
                ],
                vec![
                    s("<code>end_taper</code>"),
                    s("0.00"),
                    s("Option: lead-ins at both ends. 0: none. See section 6"),
                ],
                vec![
                    s("<code>printer_width_offset</code>"),
                    s("0.20"),
                    s("Added to the width in the model: see section 7"),
                ],
            ],
            &[1],
        ),
        s(
            "<p></p><code class=\"formula\">primlib.make(\"topeak_rail\", doc, name, length=20, base_depth=2, base_width=-1)\n# and optionally end_taper=0, printer_width_offset=0.2</code>",
        ),
        s("<p>The sheet shows these thirteen values and nothing else.</p>"),
        s("<h3>Variable parameters of the matching part</h3>"),
        table(
            &["name", "default", "what it does"],
            &rows(&[
                [
                    "<code>clearance</code>",
                    "0.30",
                    "The gap between the printed rail and housing, normal to every face, per side",
                ],
                ["<code>length</code>", "20.00", "Along x"],
                ["<code>block_width</code>", "80.00", "The block, across"],
                ["<code>block_depth</code>", "10.00", "The block, down from the mating face"],
                ["<code>end_taper</code>", "0.00", "Option: lead-ins at both ends of the slot. 0: none. See section 6"],
                [
                    "<code>printer_width_offset</code>",
                    "0.00",
                    "Added to the slot's width in the model; the housing's own value",
                ],
            ]),
            &[1],
        ),
        format!(
            "<p></p><p><code>base_width</code> -1 means the full root radius, as on <code>rail15</code>, so the top is {:.2} wide.</p>",
            n.support
        ),
        s("<h2>2. The rail</h2>"),
        fig_rail(&n, &cuts.rail),
        fig_groove(&n, &cuts.rail),
        fig_root(&n, &cuts.rail),
        format!("<h2>3. Why the width is exactly {:.2}</h2>", n.width),
        s(
            "<p>A radius tangent to the tip face and the flank has its centre <code>t</code> in from the sharp corner, along the tip face, set by half the 60° angle. Its vertical tangent is one radius outside its centre. So half the width is the sharp corner, less <code>t</code>, plus the radius. The primitive turns that round to get the sharp corner from the width:</p>",
        ),
        format!(
            "<code class=\"formula\">t      = tip_radius / tan(angle / 2)      = 0.7 / tan 30°            = {t:.6}
tip_hw = width / 2 + t - tip_radius       = {hw2:.2} + {t:.6} - 0.7  = {hw:.6}

check, worked back from the sharp corner:
2 x (tip_hw - t + tip_radius) = 2 x ({hw:.6} - {t:.6} + 0.7) = {wc:.6}</code>",
            t = n.t_tip,
            hw2 = n.width / 2.0,
            hw = n.tip_hw,
            wc = n.width_check
        ),
        s(
            "<p>Substituting, <code>t</code> and <code>tip_radius</code> cancel, leaving <code>width</code>. Neither <code>depth</code>, the root nor the groove enters it. The primitive refuses to build if the check differs from the width by a millionth of a mm.</p>",
        ),
        s("<h2>4. The support, drawn</h2>"),
        fig_wide(&n, &cuts.wide),
        s("<h2>5. The clearance and the matching part</h2>"),
        format!(
            "<p><code>clearance</code> (default {:.2}) is the gap between the printed parts. It's normal to every face and per side, so a width across the slot grows by twice it. The slot is the rail grown by it and the guide is the groove shrunk by it. The tip's radius keeps its centre and grows to 0.70 + clearance. The mouth's lip keeps the root radius's centre, with radius 1.00 - clearance.</p>",
            n.c
        ),
        s(
            "<p><b>A real rack isn't made to these numbers.</b> This housing is the printed mate, for testing and for parts of our own. The rail's fit on a real rack is found by trying it: see section 8.</p>",
        ),
        fig_clearance(&n, &cuts.wide, &cuts.housing),
        fig_zoom_tip(&n, &cuts.wide, &cuts.housing),
        fig_zoom_lip(&n, &cuts.wide, &cuts.housing),
        fig_zoom_guide(&n, &cuts.wide, &cuts.housing),
        s("<h3>The matching part</h3>"),
        fig_housing(&n, &cuts.housing),
        s("<h3>The two parts together</h3>"),
        fig_mated(
            &cuts.rail,
            &cuts.housing,
            "rail (defaults)",
            &format!(
                "The default rail in the housing. The support, {:.2} wide, is wider than the mouth, {:.2}, and stands {:.2} above the mating face.",
                n.support, n.mouth, n.c
            ),
        ),
        fig_mated(
            &cuts.wide,
            &cuts.housing,
            "rail (base_width 80)",
            "The rail with base_width 80 (blue) in the housing (orange), built at the same origin and sliced from the real solids.",
        ),
        s("<h3>The slot at other clearances</h3>"),
        table(
            &["clearance", "slot, widest", "mouth, narrowest", "lip radius", "guide foot"],
            &clearance_rows,
            &[0, 1, 2, 3, 4],
        ),
        s("<h2>6. Tapered ends</h2>"),
        s(
            "<p><code>end_taper</code> is an option on both parts, off by default: lead-ins, so the rail finds its way in rather than catching on the end. It's the same size on both ends of a part. Over the last <code>end_taper</code> of the length, the tongue shrinks by <code>end_taper</code> normal to its faces, its groove opening by the same, and the housing's slot grows by it, its guide shrinking. The change is the same as the distance along x, so the lead-in is at 45°.</p>",
        ),
        s(
            "<p>The rail's support doesn't change, nor does the housing's mating face. Between the lead-ins, both parts have exactly the profile shown above, so the width and the mouth are measured there. At the very end the rail's tip radius is 0.70 - <code>end_taper</code> and the slot's floor radius is 0.70 + clearance + <code>end_taper</code>, each concentric with the full radius, and the root radius and the lip stay as they are. So <code>end_taper</code> must be less than 0.70.</p>",
        ),
        fig_taper_side(&n, &cuts.taper_side),
        fig_taper_rail(&n, &cuts.taper_rail, &cuts.taper_rail_end),
        fig_taper_slot(&n, &cuts.taper_slot, &cuts.taper_slot_end),
        table(
            &["at the very end, end_taper 0.5", "rail", &format!("slot, clearance {:.2}", n.c)],
            &[
                vec![
                    s("Width"),
                    format!("{:.2}, measured", n.width - 2.0 * TAPER),
                    format!("{:.2}, at its widest", n.slot_widest + 2.0 * TAPER),
                ],
                vec![s("Depth of the profile"), format!("{:.2}", n.depth - TAPER), format!("{:.2}", n.depth + TAPER)],
                vec![
                    s("Tip or floor radius"),
                    format!("{:.2}", n.r_tip - TAPER),
                    format!("{:.2}", n.r_tip + n.c + TAPER),
                ],
            ],
            &[1, 2],
        ),
        s("<h2>7. The printer width offset</h2>"),
        s(
            "<p>This keeps the printer out of the fit. <code>clearance</code> is only ever the gap between the printed parts; whatever the printer does to a part's width is corrected separately, on that part. Every size in this document is the design size, what the print should measure.</p>",
        ),
        s("<code class=\"formula\">width in the model = design width + printer_width_offset</code>"),
        s(
            "<p>Half goes to each side, across y only: the flanks move sideways, unchanged, so the depth, the angle and the radii stay exact. The groove and the guide stay at their design size and the flat tip face and floor take up the difference. Each part has its own value, and the block's outside doesn't change.</p>",
        ),
        format!(
            "<code class=\"formula\">rail:    printer_width_offset = {w:.2} - (width measured at 0)
housing: printer_width_offset = (design mouth, section 5) - (mouth measured at 0)

this rail, PETG, standing on end:
at model 61.60, measured 61.40  ->  0.20 under, so offset {o:.2}
model = {w:.2} + {o:.2} = {wo:.2}, should print {w:.2}</code>",
            w = n.width,
            o = n.offset,
            wo = n.width + n.offset
        ),
        s(
            "<p>The rail's default offset is that 0.20. The housing's default stays 0: no slot has been printed and measured yet. For another printer or filament, print the rail at offset 0 and use the formula above.</p>",
        ),
        s(
            "<p>A negative offset is allowed. If the two offsets differ, the two models won't show the printed gap, and may even overlap as models. That's expected: it's the printed parts that have the clearance.</p>",
        ),
        s("<h2>8. Where the width came from, and measuring a print</h2>"),
        s(
            "<p><code>topeak_rail_print_test.stl</code> in the <code>claude</code> project has seven pieces at model widths 60.4 to 62.2 in 0.3 steps. In PETG, standing on end, the one modelled at <b>61.6</b> fitted a real rack best, a whisker tight, and measured <b>61.4</b>. That print is the design width. The working below ties it back to the rack by the 1 : √3 : 2 triangle: a caliper reading at a rounded corner of radius r is 0.732 r per side from the sharp corner, and the flank runs 6.35 / √3 = 3.666 per side over the depth.</p>",
        ),
        s("<code class=\"formula\">rack, sharp mouth = mouth reading - 2 x 0.732 x mouth radius
rack, sharp floor = sharp mouth + 2 x 3.666
rack, widest      = sharp floor - 2 x 0.732 x floor radius

with the mean mouth reading 57.19, and one radius r at the mouth and floor:
rack, widest = 57.19 + 7.33 - 2.93 r
a rack of about 61.5, just over the print, gives r = 1.03</code>"),
        s("<p>That radius is plausible, but it's a consistency check, not a measurement of the rack.</p>"),
        table(
            &["part", "measure", "design", "how"],
            &[
                vec![
                    s("Rail"),
                    s("<b>Width</b>"),
                    format!("<b>{:.2}</b>", n.width),
                    s("Calipers across the tip radii, 0.70 up from the tip face, away from any lead-ins"),
                ],
                vec![
                    s("Rail"),
                    s("Neck"),
                    format!("{:.2}", n.neck),
                    s("Inside the root radii, 1.00 below the support"),
                ],
                vec![
                    s("Rail"),
                    s("Support width"),
                    format!("{:.2}", n.support),
                    s("Across the support's sides, at base_width -1"),
                ],
                vec![s("Rail"), s("Groove"), format!("{:.2}", n.groove), s("Across the groove at the tip face")],
                vec![
                    s("Rail"),
                    s("Depth plus base_depth"),
                    format!("{:.2}", n.depth + n.base_depth),
                    s("Tip face to the support's top"),
                ],
            ],
            &[],
        ),
        s("<h3>Against a real rack</h3>"),
        s(
            "<p>A real rack isn't modelled here; the test is the slide. A modelled rack at the mouth widths measured on real rails (56.8, 57.2, 58.4), checked on 2026-11-05 before that model was removed, gave no overlap and 0.150 clearance at each. The measured step is checked in section 9.</p>",
        ),
        s("<h2>9. Verification</h2>"),
        s(
            "<p>Each row compares the working above with a measurement of the actual solid, made when this page was generated. The script stops rather than write the page if any differ by more than 0.0005.</p>",
        ),
        table(&["what", "design", "on the solid", "how"], &checked, &[1, 2]),
    ];
    Ok(page("Topeak rail specification", &format!("{EXTRA_CSS}{}", body.concat())))
}
