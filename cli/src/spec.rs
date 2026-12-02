//! The rails' specifications (`make_rail15_spec.py`, `make_topeak_rail_spec.py`):
//! the working by hand, figures sliced from the real solids, and a table
//! measuring the solids against the working. A page isn't written if any
//! measurement differs from its design by more than 0.0005.
//!
//! Measures work on sections: a mesh's slice, rebuilt as lines and arcs, so
//! a round's extent and radius are its true ones, not its facets'.

use primlib_prim::Error;
use primlib_prim::composite::{Document, document};
use primlib_prim::csg::{Polygon, Solid, V3};
use primlib_prim::expr::Env;
use primlib_prim::mesh::watertight_faces;

use crate::docs::{esc, eval, page, prim_of, table};
use crate::draw::{Curve, Indexed, P2, curves, face_loops, slice};

pub const EXTRA_CSS: &str = "<style>
.warn { border-left:4px solid var(--mate-edge); padding:8px 14px; background:var(--panel);
        margin:0 0 14px; }
h3 { font-size:1rem; margin:22px 0 6px; }
figure { margin:0 0 14px; }
.formula { font:0.92em ui-monospace, monospace; background:var(--panel); padding:10px 14px;
           border-radius:6px; overflow-x:auto; white-space:pre; display:block; margin:0 0 12px; }
</style>";

/// A float as Python writes it: `1.0`, `0.85`.
pub fn py(x: f64) -> String {
    if x.fract() == 0.0 { format!("{x:.1}") } else { format!("{x}") }
}

// ------------------------------------------------------------------ drawing

/// A text's style: anchor, size, weight, turn and colour.
#[derive(Clone, Copy)]
pub struct T {
    pub anchor: &'static str,
    pub size: u32,
    pub weight: &'static str,
    pub turn: i32,
    pub colour: &'static str,
}

impl Default for T {
    fn default() -> T {
        T { anchor: "middle", size: 12, weight: "normal", turn: 0, colour: "var(--fg)" }
    }
}

pub const START: T = T { anchor: "start", size: 12, weight: "normal", turn: 0, colour: "var(--fg)" };

/// An SVG of a (y, z) section, z up, with engineering dimensions.
pub struct Drawing {
    y0: f64,
    y1: f64,
    z0: f64,
    z1: f64,
    pub scale: f64,
    pad: f64,
    parts: Vec<String>,
}

impl Drawing {
    pub fn new(window: [f64; 4], scale: f64) -> Drawing {
        let [y0, y1, z0, z1] = window;
        Drawing { y0, y1, z0, z1, scale, pad: 14.0, parts: vec![] }
    }

    fn xy(&self, p: P2) -> P2 {
        [self.pad + (p[0] - self.y0) * self.scale, self.pad + (self.z1 - p[1]) * self.scale]
    }

    pub fn outline(&mut self, loops: &[Vec<P2>], fill: &str, stroke: &str, opacity: f64, width: f64) {
        let path: Vec<String> = loops
            .iter()
            .map(|l| {
                let pts: Vec<String> = l
                    .iter()
                    .map(|&p| {
                        let [x, y] = self.xy(p);
                        format!("{x:.2},{y:.2}")
                    })
                    .collect();
                format!("M {} Z", pts.join(" L "))
            })
            .collect();
        self.parts.push(format!(
            "<path d=\"{}\" fill=\"{fill}\" fill-opacity=\"{}\" fill-rule=\"evenodd\" stroke=\"{stroke}\" stroke-width=\"{}\" stroke-linejoin=\"round\"/>",
            path.join(" "),
            py(opacity),
            py(width)
        ));
    }

    /// The part itself: blue, as drawn by default.
    pub fn solid(&mut self, loops: &[Vec<P2>]) {
        self.outline(loops, "var(--solid)", "var(--edge)", 0.85, 1.5);
    }

    pub fn line(&mut self, a: P2, b: P2, kind: &str) {
        let style = match kind {
            "build" => "stroke=\"var(--axis)\" stroke-width=\"0.9\" stroke-dasharray=\"6 3\"",
            "centre" => "stroke=\"var(--axis)\" stroke-width=\"0.8\"",
            _ => "stroke=\"var(--muted)\" stroke-width=\"0.7\"",
        };
        let ([x1, y1], [x2, y2]) = (self.xy(a), self.xy(b));
        self.parts.push(format!("<line x1=\"{x1:.2}\" y1=\"{y1:.2}\" x2=\"{x2:.2}\" y2=\"{y2:.2}\" {style}/>"));
    }

    pub fn text(&mut self, at: P2, text: &str, t: T) {
        let [x, y] = self.xy(at);
        let rot = if t.turn != 0 { format!(" transform=\"rotate({} {x:.2} {y:.2})\"", t.turn) } else { String::new() };
        self.parts.push(format!(
            "<text x=\"{x:.2}\" y=\"{y:.2}\" text-anchor=\"{}\" font-size=\"{}\" font-weight=\"{}\" fill=\"{}\"{rot}>{}</text>",
            t.anchor,
            t.size,
            t.weight,
            t.colour,
            esc(text)
        ));
    }

    fn arrow(&mut self, a: P2, b: P2) {
        let ([x1, y1], [x2, y2]) = (self.xy(a), self.xy(b));
        self.parts.push(crate::figures::dim_line(
            (x1, y1),
            (x2, y2),
            "stroke=\"var(--fg)\" stroke-width=\"0.8\"",
            "arw",
            7.0 * 0.8,
        ));
    }

    /// A dimension across y at `z_at`, extension lines from `z_from`.
    pub fn across(&mut self, y1: f64, y2: f64, z_from: f64, z_at: f64, text: &str, weight: &'static str) {
        self.line([y1, z_from], [y1, z_at], "thin");
        self.line([y2, z_from], [y2, z_at], "thin");
        self.arrow([y1, z_at], [y2, z_at]);
        self.text([(y1 + y2) / 2.0, z_at + 4.0 / self.scale], text, T { weight, ..T::default() });
    }

    /// A dimension along z at `y_at`, extension lines from `y_from`.
    pub fn down(&mut self, z1: f64, z2: f64, y_from: f64, y_at: f64, text: &str) {
        self.line([y_from, z1], [y_at, z1], "thin");
        self.line([y_from, z2], [y_at, z2], "thin");
        self.arrow([y_at, z1], [y_at, z2]);
        self.text([y_at - 4.0 / self.scale, (z1 + z2) / 2.0], text, T { turn: -90, ..T::default() });
    }

    pub fn mark(&mut self, y: f64, z: f64, r: f64) {
        self.line([y - r, z], [y + r, z], "centre");
        self.line([y, z - r], [y, z + r], "centre");
    }

    pub fn dot(&mut self, y: f64, z: f64) {
        let [x, yy] = self.xy([y, z]);
        self.parts.push(format!("<circle cx=\"{x:.2}\" cy=\"{yy:.2}\" r=\"2.6\" fill=\"var(--axis)\"/>"));
    }

    pub fn leader(&mut self, tip: P2, label_at: P2, text: &str, anchor: &'static str) {
        self.line(tip, label_at, "thin");
        let below = anchor == "middle" && label_at[1] < tip[1];
        let off = if below { -13.0 } else { 4.0 };
        self.text([label_at[0], label_at[1] + off / self.scale], text, T { anchor, ..T::default() });
    }

    pub fn arc(&mut self, centre: P2, r: f64, a0: f64, a1: f64) {
        let coords: Vec<String> = (0..=24)
            .map(|i| {
                let a = (a0 + (a1 - a0) * i as f64 / 24.0).to_radians();
                let [x, y] = self.xy([centre[0] + r * a.cos(), centre[1] + r * a.sin()]);
                format!("{x:.2},{y:.2}")
            })
            .collect();
        self.parts.push(format!(
            "<polyline points=\"{}\" fill=\"none\" stroke=\"var(--fg)\" stroke-width=\"0.8\"/>",
            coords.join(" ")
        ));
    }

    pub fn svg(&self, label: &str) -> String {
        let w = (self.y1 - self.y0) * self.scale + 2.0 * self.pad;
        let h = (self.z1 - self.z0) * self.scale + 2.0 * self.pad;
        format!(
            "<svg viewBox=\"0 0 {w:.0} {h:.0}\" width=\"{w:.0}\" role=\"img\" aria-label=\"{}\"><defs><marker id=\"arw\" viewBox=\"0 0 10 10\" refX=\"10\" refY=\"5\" markerWidth=\"7\" markerHeight=\"7\" orient=\"auto-start-reverse\"><path d=\"M 0 2 L 10 5 L 0 8 z\" fill=\"var(--fg)\"/></marker></defs>{}</svg>",
            esc(label),
            self.parts.concat()
        )
    }
}

pub fn figure(d: &Drawing, label: &str, caption: &str) -> String {
    format!("<figure>{}<figcaption>{caption}</figcaption></figure>", d.svg(label))
}

// ------------------------------------------------------------------ the solids

/// A primitive built: its names, its solid and the solid as a mesh.
pub struct Part {
    pub env: Env,
    pub solid: Solid,
    pub mesh: Indexed,
}

/// `key` built 20 long, with `sets`; Err if it fails its checks.
pub fn make(key: &str, sets: &[(&str, &str)]) -> Result<Part, Error> {
    let Some(Document::Primitive(p)) = document(key) else {
        return Err(Error(format!("{key} isn't a primitive")));
    };
    let prim = prim_of(p)?;
    let mut values: Vec<(String, String)> = vec![("length".into(), "20".into())];
    for (n, v) in sets {
        values.retain(|(k, _)| k != n);
        values.push((n.to_string(), v.to_string()));
    }
    let env = prim.names(&values)?;
    let failed = prim.failed_checks(&env)?;
    if !failed.is_empty() {
        return Err(Error(format!("{key} {sets:?} failed its checks: {}", failed.join("; "))));
    }
    let solid = Solid::union_all(prim.build(&env)?.into_iter().map(|p| p.solid).collect());
    let mesh = Indexed::new(&watertight_faces(&solid));
    Ok(Part { env, solid, mesh })
}

impl Part {
    /// A name's value.
    pub fn alias(&self, name: &str) -> Result<f64, Error> {
        eval(name, &self.env)
    }

    /// The (y, z) loops of the section at `x`.
    pub fn loops(&self, x: f64) -> Vec<Vec<P2>> {
        slice(&self.mesh, 0, x).into_iter().map(|l| l.iter().map(|v| [v.y, v.z]).collect()).collect()
    }

    /// The section at `x`, as lines and arcs.
    pub fn section(&self, x: f64) -> Vec<Curve> {
        self.loops(x).iter().flat_map(|l| curves(l)).collect()
    }

    /// The flat end face at `x`, as (y, z) loops.
    pub fn end_loops(&self, x: f64) -> Vec<Vec<P2>> {
        face_loops(&self.mesh, 0, x).into_iter().map(|l| l.iter().map(|v| [v.y, v.z]).collect()).collect()
    }

    /// The end face at `x`, as lines and arcs.
    pub fn end(&self, x: f64) -> Vec<Curve> {
        self.end_loops(x).iter().flat_map(|l| curves(l)).collect()
    }

    /// The (x, z) loops of the slice at `y`.
    pub fn side_loops(&self, y: f64) -> Vec<Vec<P2>> {
        slice(&self.mesh, 1, y).into_iter().map(|l| l.iter().map(|v| [v.x, v.z]).collect()).collect()
    }

    /// The volume it shares with `other`, moved `d`.
    pub fn overlap(&self, other: &Solid, d: [f64; 3]) -> f64 {
        let v = self.solid.clone().translated(V3 { x: d[0], y: d[1], z: d[2] }).intersect(other.clone()).volume();
        if v.abs() < 1e-9 { 0.0 } else { v }
    }

    /// The worst overlap as it slides along x through `housing`.
    pub fn slide_overlap(&self, housing: &Part) -> f64 {
        (0..20).map(|i| self.overlap(&housing.solid, [-21.0 + i as f64 * 42.0 / 19.0, 0.0, 0.0])).fold(0.0, f64::max)
    }
}

/// A prism along x from 0 to `length` over the closed (y, z) outline `pts`.
pub fn prism_x(pts: &[P2], length: f64) -> Solid {
    let at = |p: &P2, x: f64| V3 { x, y: p[0], z: p[1] };
    let n = pts.len();
    let mut polys = vec![];
    // The outline anticlockwise in (y, z) faces -x at x = 0.
    let ccw = (0..n).map(|i| pts[i][0] * pts[(i + 1) % n][1] - pts[(i + 1) % n][0] * pts[i][1]).sum::<f64>() > 0.0;
    let ordered: Vec<P2> = if ccw { pts.to_vec() } else { pts.iter().rev().copied().collect() };
    polys.extend(Polygon::new(ordered.iter().rev().map(|p| at(p, 0.0)).collect()));
    polys.extend(Polygon::new(ordered.iter().map(|p| at(p, length)).collect()));
    for i in 0..n {
        let (a, b) = (ordered[i], ordered[(i + 1) % n]);
        polys.extend(Polygon::new(vec![at(&a, 0.0), at(&b, 0.0), at(&b, length), at(&a, length)]));
    }
    Solid::new(polys)
}

// ------------------------------------------------------------------ measures

fn dist(a: P2, b: P2) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

fn on(c: &Curve, p: P2) -> bool {
    dist(c.nearest(p), p) < 1e-7
}

/// Where the curves cross the line where coordinate `k` is `at`: the other
/// coordinate. A curve lying along the line gives its ends.
pub fn crossings(cs: &[Curve], k: usize, at: f64) -> Vec<f64> {
    let o = 1 - k;
    let mut out = vec![];
    for c in cs {
        match *c {
            Curve::Line(p, q) => {
                let (dp, dq) = (p[k] - at, q[k] - at);
                if dp.abs() < 1e-9 && dq.abs() < 1e-9 {
                    out.extend([p[o], q[o]]);
                } else if dp.abs() < 1e-9 {
                    out.push(p[o]);
                } else if dq.abs() < 1e-9 {
                    out.push(q[o]);
                } else if (dp < 0.0) != (dq < 0.0) {
                    out.push(p[o] + (q[o] - p[o]) * dp / (dp - dq));
                }
            }
            Curve::Arc { c: ctr, r, .. } => {
                let s = ((at - ctr[k]) / r).clamp(-1.0, 1.0);
                if ((at - ctr[k]) / r).abs() > 1.0 + 1e-9 {
                    continue;
                }
                let w = (1.0 - s * s).max(0.0).sqrt();
                for sign in [-1.0, 1.0] {
                    let mut p = [0.0; 2];
                    p[k] = at;
                    p[o] = ctr[o] + sign * r * w;
                    if on(c, p) {
                        out.push(p[o]);
                    }
                }
            }
        }
    }
    out
}

/// The points where a span over the curves can end: every curve's ends,
/// and an arc's points square to the axes.
pub fn extremes(cs: &[Curve]) -> Vec<P2> {
    let mut out = vec![];
    for c in cs {
        let (a, b) = c.ends();
        out.extend([a, b]);
        if let Curve::Arc { c: o, r, .. } = *c {
            for p in [[o[0] + r, o[1]], [o[0], o[1] + r], [o[0] - r, o[1]], [o[0], o[1] - r]] {
                if on(c, p) {
                    out.push(p);
                }
            }
        }
    }
    out
}

/// `n` + 1 points along each curve, ends included.
pub fn sample(cs: &[Curve], n: usize) -> Vec<P2> {
    let mut out = vec![];
    for c in cs {
        for i in 0..=n {
            let t = i as f64 / n as f64;
            out.push(match *c {
                Curve::Line(a, b) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t],
                Curve::Arc { c: o, r, start, sweep } => {
                    let a = start + sweep * t;
                    [o[0] + r * a.cos(), o[1] + r * a.sin()]
                }
            });
        }
    }
    out
}

/// The curves' ends: a face's vertices.
pub fn ends(cs: &[Curve]) -> Vec<P2> {
    cs.iter()
        .flat_map(|c| {
            let (a, b) = c.ends();
            [a, b]
        })
        .collect()
}

/// The curves moved `dz` up.
pub fn raised(cs: &[Curve], dz: f64) -> Vec<Curve> {
    cs.iter()
        .map(|c| match *c {
            Curve::Line(a, b) => Curve::Line([a[0], a[1] + dz], [b[0], b[1] + dz]),
            Curve::Arc { c, r, start, sweep } => Curve::Arc { c: [c[0], c[1] + dz], r, start, sweep },
        })
        .collect()
}

/// Points on the curves as FreeCAD's discretizing by deflection gives
/// them: a line's ends, and along each arc (with its extremes).
pub fn points(cs: &[Curve]) -> Vec<P2> {
    let arcs: Vec<Curve> = cs.iter().copied().filter(|c| matches!(c, Curve::Arc { .. })).collect();
    let mut out = extremes(cs);
    out.extend(sample(&arcs, 60));
    out
}

/// max - min of coordinate `k`.
pub fn span(pts: &[P2], k: usize) -> f64 {
    let lo = pts.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min);
    let hi = pts.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max);
    hi - lo
}

/// The extent of the curves along coordinate `k`: their bounding box.
pub fn extent(cs: &[Curve], k: usize) -> f64 {
    span(&extremes(cs), k)
}

/// The width across y, cut level at `z`.
pub fn width_at(cs: &[Curve], z: f64) -> f64 {
    let ys = crossings(cs, 1, z);
    ys.iter().copied().fold(f64::NEG_INFINITY, f64::max) - ys.iter().copied().fold(f64::INFINITY, f64::min)
}

/// A slot's width, cut level at `z`: from the solid one side of the centre
/// line to the other.
pub fn slot_width(cs: &[Curve], z: f64) -> f64 {
    let ys = crossings(cs, 1, z);
    ys.iter().copied().filter(|&y| y > 0.0).fold(f64::INFINITY, f64::min)
        - ys.iter().copied().filter(|&y| y < 0.0).fold(f64::NEG_INFINITY, f64::max)
}

/// The radii of the arcs, to 6 places, smallest first.
pub fn radii(cs: &[Curve], places: i32) -> Vec<f64> {
    let k = 10f64.powi(places);
    let mut out: Vec<f64> =
        cs.iter().filter_map(|c| if let Curve::Arc { r, .. } = c { Some((r * k).round() / k) } else { None }).collect();
    out.sort_by(f64::total_cmp);
    out.dedup();
    out
}

/// The length of an arc of `radius`.
pub fn arc_length(cs: &[Curve], radius: f64) -> f64 {
    cs.iter()
        .find_map(|c| match c {
            Curve::Arc { r, sweep, .. } if (r - radius).abs() < 1e-6 => Some(r * sweep.abs()),
            _ => None,
        })
        .unwrap_or(f64::NAN)
}

/// The slope of the longest sloping line, degrees from y.
pub fn flank_angle(cs: &[Curve]) -> f64 {
    let mut best: Option<(f64, f64)> = None;
    for c in cs {
        if let Curve::Line(a, b) = *c {
            let (dy, dz) = ((a[0] - b[0]).abs(), (a[1] - b[1]).abs());
            if dy > 1e-6 && dz > 1e-6 && best.is_none_or(|(l, _)| dist(a, b) > l) {
                best = Some((dist(a, b), dz.atan2(dy).to_degrees()));
            }
        }
    }
    best.map_or(f64::NAN, |b| b.1)
}

/// The least distance between two sections.
pub fn gap(a: &[Curve], b: &[Curve]) -> f64 {
    a.iter().flat_map(|p| b.iter().map(move |q| p.distance(q).0)).fold(f64::INFINITY, f64::min)
}

/// The verification table's rows: what, design, measured, how. Collects
/// what disagrees by more than 0.0005.
#[derive(Default)]
pub struct Rows {
    pub rows: Vec<Vec<String>>,
    pub bad: Vec<String>,
}

impl Rows {
    pub fn row(&mut self, what: &str, design: f64, measured: f64, note: &str) {
        if (design - measured).abs() > 0.0005 || measured.is_nan() {
            self.bad.push(format!("{what}: {design} / {measured}"));
        }
        self.rows.push(vec![esc(what), format!("{design:.3}"), format!("{measured:.4}"), esc(note)]);
    }

    pub fn check(&self) -> Result<(), Error> {
        if self.bad.is_empty() {
            Ok(())
        } else {
            Err(Error(format!("the specification disagrees with the solids: {}", self.bad.join("; "))))
        }
    }
}

/// Rows of strings for `table`.
pub fn rows<const N: usize>(rs: &[[&str; N]]) -> Vec<Vec<String>> {
    rs.iter().map(|r| r.iter().map(|s| s.to_string()).collect()).collect()
}

// ------------------------------------------------------------------ the 15 mm rail

const CLEARANCE: f64 = 0.20;
const TAPER: f64 = 0.5;
const CLEARANCES: [&str; 5] = ["0.10", "0.20", "0.30", "0.40", "0.50"];

/// The working by hand, independent of the primitives.
struct Numbers {
    c: f64,
    depth: f64,
    r_tip: f64,
    r_root: f64,
    t_tip: f64,
    t_root: f64,
    tip_hw: f64,
    root_hw: f64,
    width_check: f64,
    neck: f64,
    support: f64,
    floor_hw: f64,
    mouth_hw: f64,
    slot_widest: f64,
    mouth: f64,
    lip: f64,
}

impl Numbers {
    fn new(c: f64, depth: f64) -> Numbers {
        let half = 30f64.to_radians().tan();
        let (width, r_tip, r_root) = (15.0, 1.0, 0.2);
        let t_tip = r_tip / half;
        let t_root = r_root / half;
        let run = depth / 60f64.to_radians().tan();
        let tip_hw = width / 2.0 + t_tip - r_tip;
        let root_hw = tip_hw - run;
        let neck = 2.0 * (root_hw + t_root - r_root);
        let grow = c / half;
        let mouth_hw = root_hw + grow;
        Numbers {
            c,
            depth,
            r_tip,
            r_root,
            t_tip,
            t_root,
            tip_hw,
            root_hw,
            width_check: 2.0 * (tip_hw - t_tip + r_tip),
            neck,
            support: 2.0 * (root_hw + t_root),
            floor_hw: tip_hw + grow,
            mouth_hw,
            slot_widest: width + 2.0 * c,
            mouth: if c >= r_root { 2.0 * mouth_hw } else { neck + 2.0 * c },
            lip: (r_root - c).max(0.0),
        }
    }
}

fn fig_rail(n: &Numbers, loops: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([-11.0, 13.0, -7.0, 3.3], 33.0);
    d.solid(loops);
    d.line([n.root_hw, 0.0], [n.tip_hw, -n.depth], "build");
    d.line([-n.root_hw, 0.0], [-n.tip_hw, -n.depth], "build");
    d.line([-n.tip_hw, -n.depth], [n.tip_hw, -n.depth], "build");
    d.mark(n.tip_hw - n.t_tip, n.r_tip - n.depth, 0.14);
    d.mark(-(n.tip_hw - n.t_tip), n.r_tip - n.depth, 0.14);
    d.dot(7.5, n.r_tip - n.depth);
    d.dot(-7.5, n.r_tip - n.depth);
    d.across(-7.5, 7.5, n.r_tip - n.depth, -5.3, "width 15.00", "700");
    d.down(-n.depth, 0.0, -n.root_hw, -9.6, "depth 4.00");
    d.down(0.0, 1.0, n.support / 2.0, 8.0, "");
    d.text([8.25, 0.38], "base_depth 1.00", START);
    d.across(
        -n.support / 2.0,
        n.support / 2.0,
        1.0,
        2.0,
        &format!("base_width -1: the root including its radius, {:.2}", n.support),
        "normal",
    );
    d.arc([n.tip_hw, -n.depth], 1.9, 120.0, 180.0);
    d.text([n.tip_hw - 2.35, -3.75], "angle 60°", T::default());
    d.leader([n.tip_hw - n.t_tip + 0.71, n.r_tip - n.depth - 0.71], [9.3, -5.3], "tip_radius 1.00", "start");
    d.leader([n.root_hw + n.t_root - 0.17, -0.1], [9.3, -1.1], "root_radius 0.20", "start");
    figure(
        &d,
        "the rail, dimensioned",
        "The rail at its defaults, section across its length, tip down as modelled, true scale. Blue is a slice of the real part. Red dashes are the sharp corners the tip radii cut off. Red dots are the two points the width is measured between, 1.00 above the tip face, where the tangent to the radius is vertical. Crosses are the radii's centres.",
    )
}

fn fig_root(n: &Numbers, loops: &[Vec<P2>]) -> String {
    let (cy, cz) = (n.root_hw + n.t_root, -n.r_root);
    let mut d = Drawing::new([cy - 1.0, cy + 1.0, cz - 0.8, cz + 0.75], 300.0);
    d.solid(loops);
    d.mark(cy, cz, 0.04);
    d.line([cy, cz], [cy - n.r_root * 0.707, cz + n.r_root * 0.707], "centre");
    d.text([cy + 0.08, cz - 0.03], "root_radius 0.20", START);
    d.across(cy - n.r_root, cy, cz, cz - 0.55, "", "normal");
    d.text([cy - 0.1, cz - 0.67], "0.20", T::default());
    figure(
        &d,
        "detail at the root",
        &format!(
            "Detail at the root, base_width -1, 300 px/mm. The radius turns the full 120° from the flank to the support's underside, and ends exactly at the support's edge, so half the support, {:.3}, is one radius more than half the neck, {:.3}.",
            n.support / 2.0,
            n.neck / 2.0
        ),
    )
}

fn fig_variant(loops: &[Vec<P2>], window: [f64; 4], scale: f64, caption: &str, dims: impl Fn(&mut Drawing)) -> String {
    let mut d = Drawing::new(window, scale);
    d.solid(loops);
    dims(&mut d);
    figure(&d, "a variant", caption)
}

fn fig_clearance(n: &Numbers, rail: &[Vec<P2>], housing: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([-13.5, 13.5, -5.8, 2.4], 30.0);
    d.outline(housing, "var(--solid)", "var(--mate-edge)", 0.0, 1.2);
    d.solid(rail);
    d.leader([n.floor_hw - 2.0, -n.depth - n.c], [8.5, -5.5], "the slot: the rail grown by the clearance", "middle");
    d.leader([0.0, -n.depth], [-3.0, -5.5], "rail", "middle");
    figure(
        &d,
        "the clearance around the rail",
        &format!(
            "The clearance. The rail (blue, with base_width 25 so the face gap shows) and, in orange, the rail grown {:.2} normal to every face, which is the slot, at true scale.",
            n.c
        ),
    )
}

fn fig_zoom_tip(n: &Numbers, rail: &[Vec<P2>], slot: &[Vec<P2>]) -> String {
    let (cy, cz) = (n.tip_hw - n.t_tip, n.r_tip - n.depth);
    let mut d = Drawing::new([cy - 0.3, cy + 2.2, cz - 1.6, cz + 0.95], 200.0);
    d.outline(slot, "var(--solid)", "var(--mate-edge)", 0.0, 1.3);
    d.solid(rail);
    d.mark(cy, cz, 0.08);
    d.line([cy, cz], [cy + n.r_tip * 0.707, cz - n.r_tip * 0.707], "centre");
    d.line([cy, cz], [cy + (n.r_tip + n.c) * 0.5, cz - (n.r_tip + n.c) * 0.866], "centre");
    d.text([cy + 0.28, cz - 0.62], "1.00", T { colour: "var(--edge)", ..T::default() });
    d.text([cy + 0.82, cz - 1.27], &format!("{:.2}", n.r_tip + n.c), T { colour: "var(--mate-edge)", ..T::default() });
    d.across(cy + n.r_tip, cy + n.r_tip + n.c, cz, cz + 0.42, &format!("{:.2}", n.c), "700");
    d.text([cy + n.r_tip + n.c + 0.06, cz - 0.03], "widest point", START);
    figure(
        &d,
        "detail at the tip",
        &format!(
            "Detail at the tip corner, 200 px/mm. The rail's radius and the slot's floor radius share a centre: {:.2} and {:.2}. The gap is {:.2} right round the corner.",
            n.r_tip,
            n.r_tip + n.c,
            n.c
        ),
    )
}

fn fig_zoom_lip(n: &Numbers, rail: &[Vec<P2>], slot: &[Vec<P2>]) -> String {
    let (cy, cz) = (n.root_hw + n.t_root, -n.r_root);
    let mut d = Drawing::new([cy - 1.0, cy + 1.0, cz - 0.9, cz + 0.6], 260.0);
    d.outline(slot, "var(--solid)", "var(--mate-edge)", 0.0, 1.3);
    d.solid(rail);
    d.leader([cy - 0.13, cz + 0.15], [cy - 0.85, cz - 0.28], "root_radius 0.20", "start");
    d.leader([cy, cz], [cy + 0.35, cz - 0.42], &format!("sharp lip, at clearance {:.2}", n.c), "start");
    figure(
        &d,
        "detail at the mouth",
        &format!(
            "Detail at the root and the mouth, 260 px/mm. The lip's radius would be root_radius - clearance, which is 0 at {:.2}: a sharp corner, exactly at the centre of the rail's root radius. The gap there is still {:.2}.",
            n.c, n.c
        ),
    )
}

fn fig_housing(n: &Numbers, loops: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([-15.0, 15.0, -9.0, 2.0], 30.0);
    d.solid(loops);
    let top = -n.c;
    d.across(-n.mouth_hw, n.mouth_hw, top, 1.0, &format!("mouth, narrowest {:.2}", n.mouth), "normal");
    d.line([-n.mouth_hw, top], [-n.floor_hw, -n.depth - n.c], "build");
    d.line([n.mouth_hw, top], [n.floor_hw, -n.depth - n.c], "build");
    d.line([-n.floor_hw, -n.depth - n.c], [n.floor_hw, -n.depth - n.c], "build");
    d.across(
        -n.slot_widest / 2.0,
        n.slot_widest / 2.0,
        n.r_tip - n.depth,
        -7.15,
        &format!("slot, widest {:.2} (15 + 2 x clearance)", n.slot_widest),
        "700",
    );
    d.across(-12.5, 12.5, -6.0 - n.c, -8.2, "block_width 25", "normal");
    d.down(-6.0 - n.c, top, 12.5, 13.8, "block_depth 6");
    d.down(-n.depth - n.c, top, -12.5, -13.4, "depth 4");
    d.leader(
        [n.tip_hw - n.t_tip + 0.85, n.r_tip - n.depth - 0.85],
        [9.3, -5.75],
        &format!("floor radius {:.2}", n.r_tip + n.c),
        "start",
    );
    figure(
        &d,
        "the housing, dimensioned",
        &format!(
            "The matching part: the housing at clearance {:.2}, section across its length, its mating face up, as modelled. Blue is a slice of the real part; the widths shown are the slot's, the empty space. Red dashes are the floor's sharp corners.",
            n.c
        ),
    )
}

fn fig_taper_side(n: &Numbers, loops: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([-1.3, 6.0, -5.2, 1.5], 70.0);
    d.solid(loops);
    d.across(0.0, TAPER, -n.depth, -4.6, "", "normal");
    d.text([TAPER + 0.12, -4.68], &format!("end_taper {TAPER:.2}"), START);
    d.down(-n.depth, -n.depth + TAPER, 0.0, -0.75, &format!("{TAPER:.2}"));
    d.text([0.62, -3.62], "45°", START);
    d.text([3.2, -3.3], "tip face, depth 4 from here on", T::default());
    d.line([0.0, 0.0], [5.0, 0.0], "build");
    d.text(
        [2.5, 0.4],
        "the support, unchanged to the very end",
        T { colour: "var(--edge)", weight: "600", ..T::default() },
    );
    d.text([2.5, -0.45], "the root, z = 0", T { colour: "var(--edge)", ..T::default() });
    figure(
        &d,
        "the taper along the rail",
        &format!(
            "A slice along the rail's centre line at one end, end_taper {TAPER:.1}. The rail carries on to the right. Its tip face comes in at 45° to the full depth; the flanks do the same, shown next."
        ),
    )
}

fn fig_taper_rail(n: &Numbers, full: &[Vec<P2>], end: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([-9.5, 9.5, -5.3, 1.5], 36.0);
    d.solid(full);
    d.outline(end, "var(--mate)", "var(--mate-edge)", 0.55, 1.2);
    d.across(-7.5, 7.5, n.r_tip - n.depth, -4.7, "width 15.00, between the lead-ins", "700");
    figure(
        &d,
        "the rail's end profile",
        &format!(
            "The rail's profile at its very end (orange) over its full profile (blue), end_taper {TAPER:.1}. Every face of the tapered part comes in {TAPER:.2}, normal to itself."
        ),
    )
}

fn fig_taper_slot(n: &Numbers, full: &[Vec<P2>], end: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([-13.0, 13.0, -7.3, 1.2], 33.0);
    d.outline(end, "var(--mate)", "var(--mate-edge)", 0.55, 1.2);
    d.outline(full, "none", "var(--edge)", 0.0, 1.5);
    d.across(
        -n.slot_widest / 2.0,
        n.slot_widest / 2.0,
        n.r_tip - n.depth,
        -6.85,
        &format!("slot, widest {:.2}, between the lead-ins", n.slot_widest),
        "700",
    );
    figure(
        &d,
        "the slot's end profile",
        &format!(
            "The housing at its very end (orange), and in blue the outline of the slot between the lead-ins, clearance {:.2}, end_taper {TAPER:.1}. Each face of the slot is {TAPER:.2} further out at the end, so the opening meets the rail with room to spare.",
            n.c
        ),
    )
}

fn fig_mated(n: &Numbers, rail: &[Vec<P2>], housing: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([-15.0, 15.0, -7.3, 2.5], 30.0);
    d.outline(housing, "var(--mate)", "var(--mate-edge)", 0.85, 1.5);
    d.solid(rail);
    d.leader([0.0, -n.depth - n.c / 2.0], [2.5, -5.9], &format!("floor gap {:.2}", n.c), "start");
    d.leader([-10.5, -n.c / 2.0], [-10.5, 1.4], &format!("face gap {:.2}", n.c), "middle");
    d.leader([7.0 + n.c * 0.58, -2.0], [11.5, 1.4], &format!("flank gap {:.2}", n.c), "middle");
    d.text([0.0, 0.3], "rail (base_width 25)", T { colour: "var(--edge)", weight: "600", ..T::default() });
    d.text([-9.0, -3.6], "housing", T { colour: "var(--mate-edge)", weight: "600", ..T::default() });
    figure(
        &d,
        "the pair mated, wide support",
        "The rail with base_width 25 (blue) in the housing (orange), built at the same origin and sliced from the real solids.",
    )
}

fn fig_mated_default(n: &Numbers, rail: &[Vec<P2>], housing: &[Vec<P2>]) -> String {
    let mut d = Drawing::new([-15.0, 15.0, -7.3, 2.5], 30.0);
    d.outline(housing, "var(--mate)", "var(--mate-edge)", 0.85, 1.5);
    d.solid(rail);
    d.leader(
        [n.support / 2.0, -n.c / 2.0],
        [10.5, 1.4],
        &format!("edge of the support to the lip {:.2}", n.c),
        "middle",
    );
    d.text([0.0, 0.3], "rail (defaults)", T { colour: "var(--edge)", weight: "600", ..T::default() });
    d.text([-9.0, -3.6], "housing", T { colour: "var(--mate-edge)", weight: "600", ..T::default() });
    figure(
        &d,
        "the pair mated, defaults",
        &format!(
            "The default rail in the housing. At clearance {:.2} the support and the mouth are the same width, {:.2}, and {:.2} apart: the support doesn't enter the mouth. The gaps are measured on the solids in section 9.",
            n.c, n.support, n.c
        ),
    )
}

/// The loops each figure draws.
struct Cuts {
    rail: Vec<Vec<P2>>,
    wide: Vec<Vec<P2>>,
    deep: Vec<Vec<P2>>,
    shallow: Vec<Vec<P2>>,
    housing: Vec<Vec<P2>>,
    taper_rail: Vec<Vec<P2>>,
    taper_slot: Vec<Vec<P2>>,
    taper_rail_end: Vec<Vec<P2>>,
    taper_slot_end: Vec<Vec<P2>>,
    taper_side: Vec<Vec<P2>>,
}

/// Builds everything and compares it with the working: the rows, and the
/// loops to draw; Err if anything disagrees by more than 0.0005.
fn verify(n: &Numbers) -> Result<(Vec<Vec<String>>, Cuts), Error> {
    let rail = make("rail15", &[])?;
    let wide = make("rail15", &[("base_width", "25")])?;
    let deep = make("rail15", &[("depth", "6")])?;
    let shallow = make("rail15", &[("depth", "2.5")])?;
    let offset = make("rail15", &[("printer_width_offset", "0.8")])?;
    let offset_h = make("rail15_housing", &[("printer_width_offset", "0.8")])?;
    let offset_neg = make("rail15_housing", &[("printer_width_offset", "-0.3")])?;
    let housings: Vec<(&str, Part)> = CLEARANCES
        .iter()
        .map(|c| Ok((*c, make("rail15_housing", &[("clearance", c)])?)))
        .collect::<Result<_, Error>>()?;
    let taper = TAPER.to_string();
    let taper_rail = make("rail15", &[("end_taper", &taper)])?;
    let taper_wide = make("rail15", &[("end_taper", &taper), ("base_width", "25")])?;
    let taper_h = make("rail15_housing", &[("end_taper", &taper)])?;
    let taper_h10 = make("rail15_housing", &[("end_taper", &taper), ("clearance", "0.10")])?;
    let housing = &housings[1].1;
    let x = 10.0;
    let (s_rail, s_wide, s_deep, s_shallow) = (rail.section(x), wide.section(x), deep.section(x), shallow.section(x));
    let s_housing = housing.section(x);
    let (s_taper_rail, s_taper_h) = (taper_rail.section(x), taper_h.section(x));
    let (s_offset, s_offset_h, s_offset_neg) = (offset.section(x), offset_h.section(x), offset_neg.section(x));
    let end_rail = points(&taper_rail.end(0.0));
    let end_rail_radii = radii(&taper_rail.end(0.0), 4);
    let end_h = points(&taper_h.end(0.0));
    let arc120 = 0.2 * 120f64.to_radians();
    let mut r = Rows::default();
    r.row("Width, defaults", 15.0, extent(&s_rail, 0), "bounding box of the solid");
    r.row("Width, base_width 25", 15.0, width_at(&s_wide, -3.0), "level slice, 1.00 above the tip");
    r.row("Width, depth 6", 15.0, extent(&s_deep, 0), "bounding box of the solid");
    r.row("Width, depth 2.5", 15.0, extent(&s_shallow, 0), "bounding box of the solid");
    for (n_, v) in [("width", 15.0), ("angle", 60.0), ("tip_radius", 1.0), ("root_radius", 0.2)] {
        r.row(&format!("Fixed on the sheet: {n_}"), v, rail.alias(n_)?, &format!("Rail_{n_}"));
    }
    r.row("Angle on the solid", 60.0, flank_angle(&s_rail), "from the flank's end points");
    r.row("Root radius on the solid", 0.2, radii(&s_rail, 6)[0], "smallest arc in the slice");
    r.row(
        "Root radius, arc length on the solid",
        arc120,
        arc_length(&s_rail, 0.2),
        "the full 120° turn, 0.20 x 120° in radians",
    );
    r.row("Root radius, arc length, base_width 25", arc120, arc_length(&s_wide, 0.2), "the same");
    r.row("Support width, defaults", n.support, width_at(&s_rail, 0.5), "level slice through the support");
    r.row("Neck, defaults", n.neck, width_at(&s_rail, -0.2), "level slice at the root radii's vertical tangent");
    r.row("Tip radius on the solid", 1.0, *radii(&s_rail, 6).last().unwrap_or(&f64::NAN), "largest arc in the slice");
    r.row("Depth plus base_depth, defaults", 5.0, extent(&s_rail, 1), "bounding box");
    r.row("Depth plus base_depth, depth 6", 7.0, extent(&s_deep, 1), "bounding box");
    r.row(
        "Slot widest, clearance 0.20",
        n.slot_widest,
        slot_width(&s_housing, -3.0),
        "15 + 2 x 0.20; level slice at the floor radii's vertical tangent",
    );
    r.row(
        "Mouth, clearance 0.20",
        n.mouth,
        slot_width(&s_housing, -n.c - 0.0001),
        "level slice just under the mating face",
    );
    let floor =
        sample(&s_housing, 20).iter().filter(|p| p[0].abs() < 3.0).map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max);
    r.row("Slot depth, mouth to floor", 4.0, -n.c - floor, "at the centre line");
    for (c, h) in &housings {
        let over = rail.overlap(&h.solid, [0.0; 3]) + wide.overlap(&h.solid, [0.0; 3]);
        let s_h = h.section(x);
        let cv: f64 = c.parse().unwrap_or(f64::NAN);
        r.row(
            &format!("Gap, clearance {c}, base_width 25"),
            cv,
            gap(&s_wide, &s_h),
            &format!("closest points; overlap {over:.3} mm³"),
        );
        r.row(&format!("Gap, clearance {c}, base_width -1"), cv, gap(&s_rail, &s_h), "closest points on the solids");
    }
    let end_tongue: Vec<P2> = end_rail.iter().copied().filter(|p| p[1] < -0.5).collect();
    let end_slot: Vec<P2> =
        end_h.iter().copied().filter(|p| p[0].abs() < 12.4 && -5.65 < p[1] && p[1] < -0.21).collect();
    r.row(
        "end_taper 0.5: rail's width between the lead-ins",
        15.0,
        extent(&s_taper_rail, 0),
        "bounding box of the solid",
    );
    r.row("end_taper 0.5: rail's width at the very end", 14.0, span(&end_tongue, 0), "end face, the tapered part");
    r.row(
        "end_taper 0.5: rail's depth at the very end",
        4.5,
        span(&end_rail, 1),
        "end face, tip to support top: 3.5 + 1",
    );
    r.row(
        "end_taper 0.5: tip radius at the very end",
        0.5,
        *end_rail_radii.last().unwrap_or(&f64::NAN),
        "largest arc on the end face",
    );
    r.row(
        "end_taper 0.5: root radius at the very end",
        0.2,
        *end_rail_radii.first().unwrap_or(&f64::NAN),
        "smallest arc on the end face",
    );
    r.row(
        "end_taper 0.5: support width at the very end, unchanged",
        n.support,
        width_at(&s_taper_rail, 0.5),
        "level slice through the support",
    );
    r.row("end_taper 0.5: gap in the housing", 0.2, gap(&s_taper_rail, &s_taper_h), "closest points on the solids");
    r.row(
        "end_taper 0.5: gap, clearance 0.10, lip rounded",
        0.1,
        gap(&s_taper_rail, &taper_h10.section(x)),
        "closest points on the solids",
    );
    r.row(
        "end_taper 0.5: gap, base_width 25",
        0.2,
        gap(&taper_wide.section(x), &s_taper_h),
        "closest points on the solids",
    );
    r.row(
        "end_taper 0.5: slot widest between the lead-ins",
        n.slot_widest,
        slot_width(&s_taper_h, -3.0),
        "level slice, along the length",
    );
    r.row("end_taper 0.5: slot widest at the very end", n.slot_widest + 1.0, span(&end_slot, 0), "end face");
    r.row(
        "Slide, rail into housing: worst overlap",
        0.0,
        taper_rail.slide_overlap(&taper_h),
        "20 positions along x, from clear of one end to clear of the other, mm³",
    );
    r.row("Offset 0.8: rail's width in the model", 15.8, extent(&s_offset, 0), "15 + 0.8; bounding box");
    r.row("Offset 0.8: depth plus base_depth, unchanged", 5.0, extent(&s_offset, 1), "bounding box");
    r.row("Offset 0.8: angle, unchanged", 60.0, flank_angle(&s_offset), "from the flank's end points");
    r.row("Offset 0.8 on both parts: gap, unchanged", 0.2, gap(&s_offset, &s_offset_h), "closest points on the solids");
    r.row("Housing offset -0.3: slot widest", n.slot_widest - 0.3, slot_width(&s_offset_neg, -3.0), "level slice");
    r.row("Housing offset -0.3: block width, unchanged", 25.0, extent(&s_offset_neg, 0), "bounding box");
    r.check()?;
    let cuts = Cuts {
        rail: rail.loops(x),
        wide: wide.loops(x),
        deep: deep.loops(x),
        shallow: shallow.loops(x),
        housing: housing.loops(x),
        taper_rail: taper_rail.loops(x),
        taper_slot: taper_h.loops(x),
        taper_rail_end: taper_rail.end_loops(0.0),
        taper_slot_end: taper_h.end_loops(0.0),
        taper_side: taper_rail.side_loops(0.0),
    };
    Ok((r.rows, cuts))
}

/// The 15 mm rail's specification, `rail15_spec.html`.
pub fn rail15() -> Result<String, Error> {
    let n = Numbers::new(CLEARANCE, 4.0);
    let (checked, cuts) = verify(&n)?;
    let (shallow, deep) = (Numbers::new(CLEARANCE, 2.5), Numbers::new(CLEARANCE, 6.0));
    let dim_wide = |d: &mut Drawing| {
        d.across(-12.5, 12.5, 1.0, 2.0, "base_width 25", "normal");
        d.down(0.0, 1.0, -12.5, -13.2, "");
        d.text([-12.5, 1.25], "base_depth 1", START);
        d.leader([n.root_hw + 0.1, -0.02], [9.5, -1.6], "root_radius 0.20", "start");
    };
    let dim_depth = |m: &Numbers| {
        let (r_tip, depth, root_hw) = (m.r_tip, m.depth, m.root_hw);
        move |d: &mut Drawing| {
            d.across(-7.5, 7.5, r_tip - depth, -depth - 0.9, "width 15.00", "700");
            d.down(-depth, 0.0, -root_hw, -9.2, &format!("depth {depth}"));
        }
    };
    let clearance_rows: Vec<Vec<String>> = CLEARANCES
        .iter()
        .map(|c| {
            let m = Numbers::new(c.parse().unwrap_or(f64::NAN), 4.0);
            vec![
                c.to_string(),
                format!("{:.2}", m.slot_widest),
                format!("{:.2}", m.mouth),
                if m.lip != 0.0 { format!("{:.2}", m.lip) } else { "sharp".into() },
            ]
        })
        .collect();
    let body = [
        "<h1>15 mm rail</h1>".to_string(),
        "<p class=\"sub\">Specification of <code>rail15</code> and <code>rail15_housing</code> · <a href=\"rail15.html\">rail page</a> · <a href=\"rail15_housing.html\">housing page</a> · <a href=\"../../index.html\">all primitives</a></p>".into(),
        "<p class=\"warn\">Four <b>fixed parameters</b> define the shape. The rail has no tolerance, and its width is <b>15.00</b> whatever the variable parameters are. All sizes are in mm.</p>".into(),
        "<h2>1. Parameters</h2>".into(),
        "<h3>Fixed parameters</h3>".into(),
        table(
            &["", "name", "value", "what it is"],
            &rows(&[
                ["1", "<code>width</code>", "15.00", "Outside width: between vertical tangents to the tip radii, what calipers read"],
                ["2", "<code>angle</code>", "60°", "Slope of the sides, flank to the tip face"],
                ["3", "<code>tip_radius</code>", "1.00", "The two tip corners"],
                ["4", "<code>root_radius</code>", "0.20", "The two root corners"],
            ]),
            &[2],
        ),
        "<h3>Variable parameters of the rail</h3>".into(),
        table(
            &["name", "default", "what it does"],
            &[
                vec!["<code>length</code>".into(), "20.00".into(), "Rail length, along x".into()],
                vec!["<code>depth</code>".into(), "4.00".into(), "Depth of the tapered part, root to tip".into()],
                vec![
                    "<code>base_depth</code>".into(),
                    "1.00".into(),
                    "Depth of the support on the root. Must be more than 0: the root radius needs it".into(),
                ],
                vec![
                    "<code>base_width</code>".into(),
                    "-1.00".into(),
                    format!("Width of the support. -1: as wide as the root including its radius, {:.2} at depth 4", n.support),
                ],
                vec!["<code>end_taper</code>".into(), "0.00".into(), "Option: lead-ins at both ends. 0: none. See section 6".into()],
                vec!["<code>printer_width_offset</code>".into(), "0.00".into(), "Added to the width in the model: see section 7".into()],
            ],
            &[1],
        ),
        "<p></p><code class=\"formula\">primlib.make(\"rail15\", doc, name, length=20, depth=4, base_depth=1, base_width=-1)\n# and optionally end_taper=0, printer_width_offset=0</code>".into(),
        "<p>The sheet shows these ten values and nothing else.</p>".into(),
        "<h3>Variable parameters of the matching part</h3>".into(),
        table(
            &["name", "default", "what it does"],
            &rows(&[
                ["<code>clearance</code>", "0.20", "The gap between the printed rail and housing, normal to every face, per side"],
                ["<code>length</code>", "20.00", "Along x"],
                ["<code>depth</code>", "4.00", "Depth of the slot; must match the rail"],
                ["<code>block_width</code>", "25.00", "The block, across"],
                ["<code>block_depth</code>", "6.00", "The block, down from the mating face"],
                ["<code>end_taper</code>", "0.00", "Option: lead-ins at both ends of the slot. 0: none. See section 6"],
                ["<code>printer_width_offset</code>", "0.00", "Added to the slot's width in the model; the housing's own value"],
            ]),
            &[1],
        ),
        "<h2>2. The rail</h2>".into(),
        fig_rail(&n, &cuts.rail),
        fig_root(&n, &cuts.rail),
        "<h2>3. Why the width is exactly 15.00</h2>".into(),
        "<p>A radius tangent to the tip face and the flank has its centre <code>t</code> in from the sharp corner, along the tip face, set by half the 60° angle. Its vertical tangent is one radius outside its centre. So half the width is the sharp corner, less <code>t</code>, plus the radius. The primitive turns that round to get the sharp corner from 15:</p>".into(),
        format!(
            "<code class=\"formula\">t      = tip_radius / tan(angle / 2)      = 1 / tan 30°             = {t:.6}
tip_hw = width / 2 + t - tip_radius       = 7.5 + {t:.6} - 1     = {hw:.6}

check, worked back from the sharp corner:
2 x (tip_hw - t + tip_radius) = 2 x ({hw:.6} - {t:.6} + 1) = {wc:.6}</code>",
            t = n.t_tip,
            hw = n.tip_hw,
            wc = n.width_check
        ),
        "<p>Substituting, <code>t</code> and <code>tip_radius</code> cancel, leaving <code>width</code>. So it's exactly 15, and neither <code>depth</code> nor the root enters it. The primitive refuses to build if the check differs from 15 by a millionth of a mm, and the print test script measures the finished solid and stops if it isn't 15.000000.</p>".into(),
        "<h2>4. The variable parameters, drawn</h2>".into(),
        fig_variant(
            &cuts.wide,
            [-14.5, 14.5, -5.0, 3.2],
            28.0,
            "<b>base_width 25.</b> The root radii run into the support's underside, as at the default, and the support carries on past them. It must be wider than the root including its radius.",
            dim_wide,
        ),
        "<div class=\"row\">".into(),
        fig_variant(
            &cuts.shallow,
            [-10.5, 10.5, -4.1, 2.0],
            19.0,
            "<b>depth 2.5.</b> The width stays 15.00; the root gets wider.",
            dim_depth(&shallow),
        ),
        fig_variant(
            &cuts.deep,
            [-10.5, 10.5, -7.6, 2.0],
            19.0,
            "<b>depth 6.</b> The width stays 15.00; the root gets narrower.",
            dim_depth(&deep),
        ),
        "</div>".into(),
        "<h2>5. The clearance and the matching part</h2>".into(),
        format!(
            "<p><code>clearance</code> (default {:.2}) is the gap between the printed parts. It's normal to every face and per side, so a width across the slot grows by twice it. The slot is the rail grown by it. The tip's radius keeps its centre and grows to 1 + clearance. The mouth's lip keeps the root radius's centre, with radius 0.20 - clearance. That can't go below 0, so from 0.20 up the lip is a sharp corner.</p>",
            n.c
        ),
        fig_clearance(&n, &cuts.wide, &cuts.housing),
        fig_zoom_tip(&n, &cuts.wide, &cuts.housing),
        fig_zoom_lip(&n, &cuts.wide, &cuts.housing),
        "<h3>The matching part</h3>".into(),
        fig_housing(&n, &cuts.housing),
        "<h3>The two parts together</h3>".into(),
        fig_mated_default(&n, &cuts.rail, &cuts.housing),
        fig_mated(&n, &cuts.wide, &cuts.housing),
        "<h3>The slot at other clearances, depth 4</h3>".into(),
        table(&["clearance", "slot, widest", "mouth, narrowest", "lip radius"], &clearance_rows, &[0, 1, 2, 3]),
        "<h2>6. Tapered ends</h2>".into(),
        format!(
            "<p><code>end_taper</code> is an option on both parts, off by default: lead-ins, so the rail finds its way into the slot rather than catching on the end of it. It's the same size on both ends of a part. Over the last <code>end_taper</code> of the length, the rail's tapered part shrinks by <code>end_taper</code> normal to its faces, and the slot grows by it. The change is the same as the distance along x, so the lead-in is at 45°. The print test uses {TAPER:.1}.</p>"
        ),
        "<p>The rail's support doesn't change, nor does the housing's mating face. Between the lead-ins, both parts have exactly the profile shown above, so the width and the mouth are measured there. At the very end the rail's tip radius is 1 - <code>end_taper</code> and the slot's floor radius is 1 + clearance + <code>end_taper</code>, each concentric with the full radius, and the root radius and the lip stay as they are. So <code>end_taper</code> must be less than 1.</p>".into(),
        fig_taper_side(&n, &cuts.taper_side),
        fig_taper_rail(&n, &cuts.taper_rail, &cuts.taper_rail_end),
        fig_taper_slot(&n, &cuts.taper_slot, &cuts.taper_slot_end),
        table(
            &["at the very end, end_taper 0.5", "rail", "slot, clearance 0.20"],
            &[
                vec![
                    "Width".into(),
                    format!("{:.2}, measured", 15.0 - 2.0 * TAPER),
                    format!("{:.2}, at its widest", n.slot_widest + 2.0 * TAPER),
                ],
                vec!["Depth of the profile".into(), format!("{:.2}", n.depth - TAPER), format!("{:.2}", n.depth + TAPER)],
                vec!["Tip or floor radius".into(), format!("{:.2}", n.r_tip - TAPER), format!("{:.2}", n.r_tip + n.c + TAPER)],
            ],
            &[1, 2],
        ),
        "<h2>7. The printer width offset</h2>".into(),
        "<p>This keeps the printer out of the fit. <code>clearance</code> is only ever the gap between the printed parts; whatever the printer does to a part's width is corrected separately, on that part. Every size in this document is the design size, what the print should measure.</p>".into(),
        "<code class=\"formula\">width in the model = design width + printer_width_offset</code>".into(),
        "<p>Half goes to each side, across y only: each half of the section moves sideways, unchanged, so the depth, the angle and the radii stay exact, and only the flat tip face and flat floor get wider. Each part has its own value, because a printer needn't move a slot's walls as it moves a rail's. The block's outside doesn't change.</p>".into(),
        format!(
            "<code class=\"formula\">rail:    printer_width_offset = 15.00 - (width measured at 0)
housing: printer_width_offset = (design mouth, section 5) - (mouth measured at 0)

examples, for illustration:
rail measured 14.60    ->  offset  0.40,  model 15.40, should print 15.00
clearance {:.2}, mouth measured 13.00  ->  offset {:.2},  model {:.2}, should print {:.2}</code>",
            n.c,
            n.mouth - 13.0,
            2.0 * n.mouth - 13.0,
            n.mouth
        ),
        "<p>A negative offset is allowed. If the two offsets differ, the two models won't show the printed gap, and may even overlap as models. That's expected: it's the printed parts that have the clearance.</p>".into(),
        "<h2>8. Printing and measuring the test part</h2>".into(),
        format!(
            "<p><code>rail15_print_test.stl</code> in the <code>claude</code> project: one rail (defaults, 30 long, no label) and five housings (25 x 6 x 15) at clearances 0.10, 0.20, 0.30, 0.40 and 0.50, each with its clearance in hundredths standing 0.4 proud of its mating face (\"10\" to \"50\"), all at offset 0 with end_taper {TAPER:.1}. None needs supports. The rail has no label because raised text on its tip face would jam against the slot floor. Positions are measured up from the bed.</p>"
        ),
        table(
            &["part", "measure", "design", "how"],
            &[
                vec![
                    "Rail".into(),
                    "<b>Width</b>".into(),
                    "<b>15.00</b>".into(),
                    "Calipers across the tip radii, 4.00 up, away from the lead-ins. Sets the rail's offset".into(),
                ],
                vec!["Rail".into(), "Depth plus base_depth".into(), "5.00".into(), "Bed to tip face".into()],
                vec![
                    "Rail".into(),
                    "Support width".into(),
                    format!("{:.2}", n.support),
                    "Across the support's sides, above the first layer".into(),
                ],
                vec![
                    "Each housing".into(),
                    "<b>Mouth, narrowest</b>".into(),
                    "<b>see section 5</b>".into(),
                    "Inside jaws, at the mating face in the middle of the length (just below it at 0.10, whose lip is rounded), against the table for its clearance. Sets the housing's offset".into(),
                ],
                vec!["Each housing".into(), "Block width".into(), "25.00".into(), "Across the block".into()],
                vec!["Each housing".into(), "block_depth".into(), "6.00".into(), "Bed to mating face, away from the raised label".into()],
                vec![
                    "Each housing".into(),
                    "Fit".into(),
                    "slides".into(),
                    "Slide the rail through, from each end; note where it catches, and any rattle".into(),
                ],
            ],
            &[],
        ),
        "<p></p><p>The slot's widest point can't be reached with calipers, so the slide is what tests it.</p>".into(),
        "<h2>9. Verification</h2>".into(),
        "<p>Each row compares the working above with a measurement of the actual solid, made when this page was generated. The script stops rather than write the page if any differ by more than 0.0005.</p>".into(),
        table(&["what", "design", "on the solid", "how"], &checked, &[1, 2]),
    ];
    Ok(page("15 mm rail specification", &format!("{EXTRA_CSS}{}", body.concat())))
}
