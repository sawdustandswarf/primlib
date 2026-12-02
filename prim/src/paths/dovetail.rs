//! The dovetail section of the rails and their housings: a tongue `depth` deep whose
//! flanks lean out at `angle` to its tip face, so it is wider at the tip than at the
//! root and can't pull out of its slot. It is `width` across where calipers read it
//! (between vertical tangents to the tip radii), and everything else is worked from
//! that. The tip corners are rounded `tip_radius`, the root corners `root_radius`.
//!
//! **Frame** (`docs/GLOSSARY.md`): u across, centred on u = 0, sizes along it widths; v
//! up, sizes along it heights. The root line is v = 0, the base above it and the tongue
//! below, its tip at v = -`depth` (a rail hangs down from its support; `depth` is how
//! far the tongue goes into its slot). A primitive maps (u, v) to its own plane: a
//! rail's (y, z), or (r, z) about an axis for a revolved dovetail.
//!
//! **The outline is closed** by a base: a rectangle `base_width` across and
//! `base_height` high, standing on the root line (a rail's support, or the part of an
//! object the tongue joins). It runs from the left root corner down the left flank,
//! across the tip face, up the right flank to the right root corner, then round the
//! base: anticlockwise, the tongue on its left. The root corners are rounded
//! `root_radius` where the flanks turn onto the base's underside, so the base must be
//! wider than the root and its rounds.
//!
//! **One offset gives every mate.** `points(grow, face)` moves the flanks and the tip
//! face `grow` normal to themselves (outwards when positive), and the base's faces
//! `face` (its underside, the root line, down; its sides out; its top up), keeping the
//! rounds concentric: the tip radius becomes `tip_radius` + `grow`, the root radius
//! `root_radius` - `face`. A round of 0 or less is a sharp corner. So:
//!
//! - the tongue itself: `grow` 0, `face` 0; - its slot, the tongue grown by a clearance
//! `c` normal to every face, base and all: `grow` = `face` = c (the mating face moves
//! down by c); - a lead-in, the dovetail shrunk by `e` while its base stays: `grow` =
//! -e, `face` 0; a slot's lead-in, c + e and c.
//!
//! `widen` is added to every u but the groove's, half to each side: a printer's width
//! offset.
//!
//! **Option `groove`:** a centre groove in the tip face, `groove_width` at the tip
//! face, `groove_depth` deep, its sides at `groove_angle`. It takes the same offset (a
//! slot's guide is the groove shrunk by c).

// The doc is the Python's docstring, word for word: its list is one paragraph.
#![allow(clippy::doc_lazy_continuation)]

use crate::primitive::{Declared, Path, PathOption, check, named, param, total};

pub fn path() -> Path {
    Path {
        key: "dovetail",
        source: include_str!("dovetail.rs"),
        title: "Dovetail",
        params: vec![
            param("width", "15", "the outside width, between vertical tangents to the tip radii, what calipers read"),
            param("angle", "60", "the slope of the sides, flank to the tip face, deg"),
            param("depth", "4", "root to tip, down v: how far the tongue goes into its slot"),
            param("tip_radius", "1", "the radius of the two tip corners"),
            param("root_radius", "0.2", "the radius of the two root corners, where the flanks turn onto the base"),
            param("base_width", "15", "the base above the root: its width, centred"),
            param("base_height", "1", "the base's height, up from the root line"),
        ],
        derived: vec![
            named("t_tip", "tip_radius / tan(angle / 2)", "tip radius's tangent length"),
            named(
                "t_root",
                "root_radius / tan(angle / 2)",
                "root radius's tangent length, into a base wider than the root",
            ),
            named("tip_hw", "width / 2 + t_tip - tip_radius", "tip half-width, sharp"),
            named("root_hw", "tip_hw - depth / tan(angle)", "root half-width, sharp"),
            named("width_check", "2 * (tip_hw - t_tip + tip_radius)", "the width, worked back from the sharp corners"),
        ],
        checks: vec![
            check("angle", "angle must be more than 0"),
            check("90 - angle", "angle must be less than 90"),
            check("tip_radius >= 0 ? 1 : 0", "tip_radius can't be negative"),
            check("root_radius >= 0 ? 1 : 0", "root_radius can't be negative"),
            check("0.000001 - abs(width_check - width)", "the tip radii don't come to the width"),
            check("root_hw", "depth leaves no root"),
            check(
                "depth / sin(angle) - t_tip - t_root",
                "depth is too small: the flanks are too short for their radii",
            ),
            check("base_width / 2 - root_hw - t_root", "base_width is narrower than the root and its radius"),
            check("base_height", "base_height must be more than 0"),
        ],
        options: vec![PathOption {
            name: "groove",
            adds: Declared {
                params: vec![
                    param("groove_width", "6", "the width of the centre groove at the tip face"),
                    param("groove_depth", "0.6", "the depth of the centre groove, up from the tip face"),
                    param("groove_angle", "45", "the slope of the groove's sides to the tip face, deg"),
                ],
                derived: vec![],
                checks: vec![
                    check("groove_depth", "groove_depth must be more than 0"),
                    check("depth - groove_depth", "the groove is deeper than the dovetail"),
                    check("groove_angle", "groove_angle must be more than 0"),
                    check("90 - groove_angle >= 0 ? 1 : 0", "groove_angle can't be more than 90"),
                    check(
                        "groove_width / 2 - groove_depth / tan(groove_angle)",
                        "the groove's sides meet before its top (groove_width or groove_depth)",
                    ),
                    check(
                        "tip_hw - t_tip - groove_width / 2",
                        "the groove and the tip radii leave no tip face between them",
                    ),
                ],
            },
        }],
    }
}

/// `-expr`: a bare name as `-name`, anything else bracketed.
fn neg(expr: &str) -> String {
    let mut cs = expr.chars();
    let name = cs.next().is_some_and(|c| c.is_alphabetic() || c == '_') && cs.all(|c| c.is_alphanumeric() || c == '_');
    if name { format!("-{expr}") } else { format!("-({expr})") }
}

/// The groove's four corners, (u, v) from the left, its faces moved `g`
/// normal to themselves into the groove.
fn groove_points(g: &str) -> Vec<Vec<String>> {
    let off = [("+", g, Some("tan(groove_angle)")), ("-", g, Some("sin(groove_angle)"))];
    let foot_u = total("groove_width / 2", &off);
    let top_u = total("groove_width / 2 - groove_depth / tan(groove_angle)", &off);
    let foot_v = total("-depth", &[("-", g, None)]);
    let top_v = total("-depth + groove_depth", &[("-", g, None)]);
    vec![vec![neg(&foot_u), foot_v.clone()], vec![neg(&top_u), top_v.clone()], vec![top_u, top_v], vec![foot_u, foot_v]]
}

/// The closed outline, from the left root corner anticlockwise: (u, v,
/// radius) at the four rounded corners, (u, v) at the sharp ones. `face`
/// `None` is `grow`.
pub fn points(grow: &str, face: Option<&str>, widen: &str, groove: bool) -> Vec<Vec<String>> {
    let g = grow;
    let f = face.unwrap_or(g);
    let tip_u = total("tip_hw", &[("+", g, Some("tan(angle / 2)")), ("+", widen, None)]);
    let root_u = total("root_hw", &[("+", g, Some("sin(angle)")), ("+", f, Some("tan(angle)")), ("+", widen, None)]);
    let tip_v = total("-depth", &[("-", g, None)]);
    let root_v = if f == "0" { "0".to_string() } else { neg(f) };
    let base_u = total("base_width / 2", &[("+", f, None), ("+", widen, None)]);
    let top_v = total("base_height", &[("+", f, None)]);
    let tip_r = total("tip_radius", &[("+", g, None)]);
    let root_r = total("root_radius", &[("-", f, None)]);
    let mut out =
        vec![vec![neg(&root_u), root_v.clone(), root_r.clone()], vec![neg(&tip_u), tip_v.clone(), tip_r.clone()]];
    if groove {
        out.extend(groove_points(g));
    }
    out.extend([
        vec![tip_u, tip_v, tip_r],
        vec![root_u, root_v.clone(), root_r],
        vec![base_u.clone(), root_v.clone()],
        vec![base_u.clone(), top_v.clone()],
        vec![neg(&base_u), top_v],
        vec![neg(&base_u), root_v],
    ]);
    out
}
