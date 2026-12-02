//! Geometry for the pages' drawings, on the meshes: a mesh cut by a plane,
//! its sharp edges and outlines seen from a view with the hidden ones
//! found, a solid's top faces, and a section's outline as lines and arcs
//! with the exact distances between them.

use std::collections::HashMap;

use primlib_prim::csg::V3;

pub type P2 = [f64; 2];

/// Faces meeting at more than this are a sharp edge: a curved face's facets
/// turn by 22.5 degrees at most (16 to a circle), and a tangent join less.
const SHARP_COS: f64 = 0.866; // cos 30 degrees

/// A mesh with its vertices shared: triangles by vertex index.
#[derive(Debug, Clone, Default)]
pub struct Indexed {
    pub verts: Vec<V3>,
    pub tris: Vec<[usize; 3]>,
    /// Each triangle's face's outward normal.
    pub normals: Vec<V3>,
}

impl Indexed {
    /// `faces` (a triangle and its face's normal), welded already (their
    /// vertices' copies equal to the bit).
    pub fn new(faces: &[([V3; 3], V3)]) -> Indexed {
        let mut out = Indexed::default();
        let mut index: HashMap<[u64; 3], usize> = HashMap::new();
        for (t, n) in faces {
            let ids = t.map(|v| {
                *index.entry([v.x, v.y, v.z].map(f64::to_bits)).or_insert_with(|| {
                    out.verts.push(v);
                    out.verts.len() - 1
                })
            });
            if ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2] {
                out.tris.push(ids);
                out.normals.push(*n);
            }
        }
        out
    }

    fn normal(&self, t: usize) -> V3 {
        self.normals[t]
    }

    /// Each edge (low index first) and the triangles on it.
    fn edges(&self) -> HashMap<(usize, usize), Vec<usize>> {
        let mut out: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        for (t, tri) in self.tris.iter().enumerate() {
            for k in 0..3 {
                let (a, b) = (tri[k], tri[(k + 1) % 3]);
                out.entry((a.min(b), a.max(b))).or_default().push(t);
            }
        }
        out
    }

    pub fn bounds(&self) -> (V3, V3) {
        let first = self.verts.first().copied().unwrap_or(V3 { x: 0.0, y: 0.0, z: 0.0 });
        self.verts.iter().fold((first, first), |(lo, hi), &v| (lo.min(v), hi.max(v)))
    }
}

/// The mesh cut by the plane where coordinate `axis` is `at`: closed loops
/// of points on it. A vertex on the plane counts as above it.
pub fn slice(m: &Indexed, axis: usize, at: f64) -> Vec<Vec<V3>> {
    let above = |i: usize| m.verts[i].at(axis) >= at;
    let point = |(a, b): (usize, usize)| {
        let (pa, pb) = (m.verts[a], m.verts[b]);
        let t = (at - pa.at(axis)) / (pb.at(axis) - pa.at(axis));
        pa.lerp(pb, t).with(axis, at)
    };
    let mut links: HashMap<(usize, usize), Vec<(usize, usize)>> = HashMap::new();
    for tri in &m.tris {
        let crossing: Vec<(usize, usize)> = (0..3)
            .map(|k| (tri[k], tri[(k + 1) % 3]))
            .filter(|&(a, b)| above(a) != above(b))
            .map(|(a, b)| (a.min(b), a.max(b)))
            .collect();
        if let [p, q] = crossing[..] {
            links.entry(p).or_default().push(q);
            links.entry(q).or_default().push(p);
        }
    }
    let mut keys: Vec<(usize, usize)> = links.keys().copied().collect();
    keys.sort_unstable();
    let mut seen: HashMap<(usize, usize), bool> = HashMap::new();
    let mut loops = vec![];
    for start in keys {
        if seen.contains_key(&start) {
            continue;
        }
        let (mut at_, mut chain) = (start, vec![]);
        loop {
            seen.insert(at_, true);
            chain.push(point(at_));
            match links[&at_].iter().find(|k| !seen.contains_key(k)) {
                Some(&next) => at_ = next,
                None => break,
            }
        }
        if chain.len() >= 3 {
            loops.push(chain);
        }
    }
    loops
}

/// The edges where faces meet at an angle, as chains of vertex indices.
pub fn sharp_edges(m: &Indexed) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = m
        .edges()
        .into_iter()
        .filter(|(_, ts)| ts.len() != 2 || m.normal(ts[0]).dot(m.normal(ts[1])) < SHARP_COS)
        .map(|(e, _)| e)
        .collect();
    out.sort_unstable();
    out
}

/// The edges between a face turned towards `w` and one turned away, that
/// aren't sharp: a curved face's outline seen along -`w`.
fn outline_edges(m: &Indexed, w: V3) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = m
        .edges()
        .into_iter()
        .filter(|(_, ts)| {
            ts.len() == 2 && {
                let (a, b) = (m.normal(ts[0]), m.normal(ts[1]));
                a.dot(b) >= SHARP_COS && (a.dot(w) > 1e-9) != (b.dot(w) > 1e-9)
            }
        })
        .map(|(e, _)| e)
        .collect();
    out.sort_unstable();
    out
}

/// `edges` joined end to end into chains of vertex indices.
fn chains(edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut next: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(a, b) in edges {
        next.entry(a).or_default().push(b);
        next.entry(b).or_default().push(a);
    }
    let mut used: HashMap<(usize, usize), bool> = HashMap::new();
    let key = |a: usize, b: usize| (a.min(b), a.max(b));
    let mut out = vec![];
    // Ends and branches first, then what is left (closed loops).
    let mut starts: Vec<usize> = next.iter().filter(|(_, n)| n.len() != 2).map(|(&v, _)| v).collect();
    starts.sort_unstable();
    let mut rest: Vec<usize> = next.keys().copied().collect();
    rest.sort_unstable();
    starts.extend(rest);
    for s in starts {
        while let Some(&first) = next[&s].iter().find(|&&n| !used.contains_key(&key(s, n))) {
            let mut chain = vec![s];
            let (mut prev, mut at) = (s, first);
            loop {
                used.insert(key(prev, at), true);
                chain.push(at);
                if next[&at].len() != 2 {
                    break;
                }
                match next[&at].iter().find(|&&n| !used.contains_key(&key(at, n))) {
                    Some(&n) => (prev, at) = (at, n),
                    None => break,
                }
            }
            out.push(chain);
        }
    }
    out
}

/// The whole circles among a mesh's sharp edges (a hole's rim, a boss's
/// ends): (centre, unit normal, radius). A closed chain of at least eight
/// points, flat and all at one distance from their middle.
pub fn circles(m: &Indexed) -> Vec<(V3, V3, f64)> {
    let mut out = vec![];
    for chain in chains(&sharp_edges(m)) {
        if chain.len() < 9 || chain[0] != chain[chain.len() - 1] {
            continue;
        }
        let pts: Vec<V3> = chain[1..].iter().map(|&i| m.verts[i]).collect();
        let centre = pts.iter().fold(V3 { x: 0.0, y: 0.0, z: 0.0 }, |a, &p| a + p) * (1.0 / pts.len() as f64);
        let r = pts.iter().map(|&p| (p - centre).len()).sum::<f64>() / pts.len() as f64;
        if r < 1e-9 || pts.iter().any(|&p| ((p - centre).len() - r).abs() > 0.02 * r) {
            continue;
        }
        // Newell's normal
        let mut n = V3 { x: 0.0, y: 0.0, z: 0.0 };
        for (k, &a) in pts.iter().enumerate() {
            let b = pts[(k + 1) % pts.len()];
            n = n + V3 { x: (a.y - b.y) * (a.z + b.z), y: (a.z - b.z) * (a.x + b.x), z: (a.x - b.x) * (a.y + b.y) };
        }
        if n.len() < 1e-12 {
            continue;
        }
        let n = n.unit();
        if pts.iter().any(|&p| (p - centre).dot(n).abs() > 0.01 * r) {
            continue;
        }
        out.push((centre, n, r));
    }
    out
}

/// A view's axes: across (u), up (v), and towards the viewer (w = u × v).
pub fn axes(u: [f64; 3], v: [f64; 3]) -> (V3, V3, V3) {
    let (u, v) = (V3 { x: u[0], y: u[1], z: u[2] }, V3 { x: v[0], y: v[1], z: v[2] });
    (u, v, u.cross(v))
}

/// The triangles, seen along -w, binned on a grid over the view.
struct Depth<'a> {
    m: &'a Indexed,
    proj: Vec<[f64; 3]>,
    lo: P2,
    cell: f64,
    n: usize,
    bins: Vec<Vec<usize>>,
    eps: f64,
}

impl<'a> Depth<'a> {
    fn new(m: &'a Indexed, (u, v, w): (V3, V3, V3)) -> Depth<'a> {
        let proj: Vec<[f64; 3]> = m.verts.iter().map(|p| [p.dot(u), p.dot(v), p.dot(w)]).collect();
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for p in &proj {
            for i in 0..2 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        let size = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1e-9);
        let n = 96;
        let cell = size / n as f64 * 1.0001;
        let mut bins = vec![vec![]; n * n];
        let at = |c: f64, o: f64| (((c - o) / cell).floor().max(0.0) as usize).min(n - 1);
        for (t, tri) in m.tris.iter().enumerate() {
            let ps = tri.map(|i| proj[i]);
            let (i0, i1) = (
                at(ps.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min), lo[0]),
                at(ps.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max), lo[0]),
            );
            let (j0, j1) = (
                at(ps.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min), lo[1]),
                at(ps.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max), lo[1]),
            );
            for i in i0..=i1 {
                for j in j0..=j1 {
                    bins[i * n + j].push(t);
                }
            }
        }
        Depth { m, proj, lo, cell, n, bins, eps: size * 1e-6 + 1e-6 }
    }

    /// Something lies in front of the point (u, v) at depth w.
    fn hidden(&self, p: [f64; 3]) -> bool {
        let at = |c: f64, o: f64| (((c - o) / self.cell).floor().max(0.0) as usize).min(self.n - 1);
        for &t in &self.bins[at(p[0], self.lo[0]) * self.n + at(p[1], self.lo[1])] {
            let [a, b, c] = self.m.tris[t].map(|i| self.proj[i]);
            let d = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
            if d.abs() < 1e-12 {
                continue; // edge on: no area seen
            }
            let l1 = ((b[0] - p[0]) * (c[1] - p[1]) - (c[0] - p[0]) * (b[1] - p[1])) / d;
            let l2 = ((c[0] - p[0]) * (a[1] - p[1]) - (a[0] - p[0]) * (c[1] - p[1])) / d;
            let l3 = 1.0 - l1 - l2;
            let inside = -1e-9;
            if l1 < inside || l2 < inside || l3 < inside {
                continue;
            }
            if l1 * a[2] + l2 * b[2] + l3 * c[2] > p[2] + self.eps {
                return true;
            }
        }
        false
    }
}

/// The pieces seen along -w (`axes`): each one's sharp edges and outlines,
/// as (u, v) polylines, split into those seen and those hidden by any piece.
pub fn view_edges(pieces: &[Indexed], view: (V3, V3, V3)) -> (Vec<Vec<P2>>, Vec<Vec<P2>>) {
    let mut all = Indexed::default();
    for m in pieces {
        let base = all.verts.len();
        all.verts.extend(&m.verts);
        all.tris.extend(m.tris.iter().map(|t| t.map(|i| i + base)));
        all.normals.extend(&m.normals);
    }
    let depth = Depth::new(&all, view);
    let (lo, hi) = all.bounds();
    let step = (hi - lo).len() / 400.0;
    let (mut seen, mut hidden) = (vec![], vec![]);
    let mut base = 0;
    for m in pieces {
        let mut edges = sharp_edges(m);
        edges.extend(outline_edges(m, view.2));
        for chain in chains(&edges) {
            let mut run: Vec<P2> = vec![];
            let mut run_hidden = None;
            for pair in chain.windows(2) {
                let (a, b) = (depth.proj[pair[0] + base], depth.proj[pair[1] + base]);
                let length = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
                if length < 1e-9 {
                    continue; // end on, a point in this view
                }
                let n = ((length / step).ceil() as usize).clamp(1, 200);
                for k in 0..n {
                    let (t0, t1) = (k as f64 / n as f64, (k + 1) as f64 / n as f64);
                    let mid = (t0 + t1) / 2.0;
                    let h = depth.hidden([0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * mid));
                    let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                    if run_hidden != Some(h) {
                        if run.len() >= 2 {
                            let done = std::mem::take(&mut run);
                            if run_hidden == Some(true) { hidden.push(done) } else { seen.push(done) }
                        }
                        run = vec![at(t0)];
                        run_hidden = Some(h);
                    }
                    run.push(at(t1));
                }
            }
            if run.len() >= 2 {
                if run_hidden == Some(true) { hidden.push(run) } else { seen.push(run) }
            }
        }
        base += m.verts.len();
    }
    (seen.into_iter().map(simplify).collect(), hidden.into_iter().map(simplify).collect())
}

/// Points in a straight line run joined.
fn simplify(pts: Vec<P2>) -> Vec<P2> {
    let mut out: Vec<P2> = vec![];
    for p in pts {
        if out.len() >= 2 {
            let (a, b) = (out[out.len() - 2], out[out.len() - 1]);
            let cross = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
            let scale = ((p[0] - a[0]).abs() + (p[1] - a[1]).abs()).max(1e-12);
            if cross.abs() / scale < 1e-9 && (b[0] - a[0]) * (p[0] - b[0]) + (b[1] - a[1]) * (p[1] - b[1]) >= 0.0 {
                out.pop();
            }
        }
        out.push(p);
    }
    out
}

/// The faces at the mesh's top (its highest z), as closed (x, y) loops.
pub fn top_loops(m: &Indexed) -> Vec<Vec<P2>> {
    let top = m.bounds().1.z;
    face_loops(m, 2, top).into_iter().map(|l| l.iter().map(|v| [v.x, v.y]).collect()).collect()
}

/// The faces lying in the plane where coordinate `axis` is `at`, as closed
/// loops round them.
pub fn face_loops(m: &Indexed, axis: usize, at: f64) -> Vec<Vec<V3>> {
    let flat = |t: &[usize; 3]| t.iter().all(|&i| (m.verts[i].at(axis) - at).abs() < 1e-6);
    let mut next: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut directed: HashMap<(usize, usize), i32> = HashMap::new();
    for t in m.tris.iter().filter(|t| flat(t)) {
        for k in 0..3 {
            *directed.entry((t[k], t[(k + 1) % 3])).or_default() += 1;
        }
    }
    let mut boundary: Vec<(usize, usize)> =
        directed.keys().copied().filter(|&(a, b)| !directed.contains_key(&(b, a))).collect();
    boundary.sort_unstable();
    for &(a, b) in &boundary {
        next.entry(a).or_default().push(b);
    }
    let mut used: HashMap<(usize, usize), bool> = HashMap::new();
    let mut loops = vec![];
    for &(a, b) in &boundary {
        if used.contains_key(&(a, b)) {
            continue;
        }
        let mut chain = vec![a];
        let (mut from, mut to) = (a, b);
        loop {
            used.insert((from, to), true);
            if to == a {
                break;
            }
            chain.push(to);
            match next.get(&to).and_then(|ns| ns.iter().find(|&&n| !used.contains_key(&(to, n)))) {
                Some(&n) => (from, to) = (to, n),
                None => break,
            }
        }
        loops.push(chain.iter().map(|&i| m.verts[i]).collect());
    }
    loops
}

/// A closed loop's signed area (anticlockwise positive).
pub fn area(pts: &[P2]) -> f64 {
    (0..pts.len())
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        / 2.0
}

fn inside(p: P2, pts: &[P2]) -> bool {
    let mut c = false;
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            c = !c;
        }
    }
    c
}

/// The area inside `loops` (even-odd: a loop inside another a hole).
pub fn region_area(loops: &[Vec<P2>]) -> f64 {
    loops
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let depth = loops.iter().enumerate().filter(|&(j, o)| j != i && inside(l[0], o)).count();
            if depth % 2 == 0 { area(l).abs() } else { -area(l).abs() }
        })
        .sum()
}

/// A piece of a section's outline: a line, or an arc (centre, radius, the
/// angle it starts at and how far it turns, anticlockwise +).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Curve {
    Line(P2, P2),
    Arc { c: P2, r: f64, start: f64, sweep: f64 },
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn dist(a: P2, b: P2) -> f64 {
    let d = sub(a, b);
    (d[0] * d[0] + d[1] * d[1]).sqrt()
}

impl Curve {
    pub fn ends(&self) -> (P2, P2) {
        match *self {
            Curve::Line(a, b) => (a, b),
            Curve::Arc { c, r, start, sweep } => {
                let at = |t: f64| [c[0] + r * t.cos(), c[1] + r * t.sin()];
                (at(start), at(start + sweep))
            }
        }
    }

    fn on_arc(start: f64, sweep: f64, t: f64) -> bool {
        let tau = std::f64::consts::TAU;
        let off = if sweep >= 0.0 { (t - start).rem_euclid(tau) } else { (start - t).rem_euclid(tau) };
        off <= sweep.abs() + 1e-12
    }

    /// The point on it nearest `p`.
    pub fn nearest(&self, p: P2) -> P2 {
        match *self {
            Curve::Line(a, b) => {
                let (d, w) = (sub(b, a), sub(p, a));
                let l2 = d[0] * d[0] + d[1] * d[1];
                let t = if l2 == 0.0 { 0.0 } else { ((w[0] * d[0] + w[1] * d[1]) / l2).clamp(0.0, 1.0) };
                [a[0] + d[0] * t, a[1] + d[1] * t]
            }
            Curve::Arc { c, r, start, sweep } => {
                let t = (p[1] - c[1]).atan2(p[0] - c[0]);
                if dist(p, c) > 0.0 && Curve::on_arc(start, sweep, t) {
                    [c[0] + r * t.cos(), c[1] + r * t.sin()]
                } else {
                    let (a, b) = self.ends();
                    if dist(p, a) <= dist(p, b) { a } else { b }
                }
            }
        }
    }

    /// Points on it where its distance to `o` may be least: its ends, and
    /// on an arc where it faces the other's centre or line square on.
    fn candidates(&self, o: &Curve) -> Vec<P2> {
        let (a, b) = self.ends();
        let mut out = vec![a, b];
        if let Curve::Arc { c, r, start, sweep } = *self {
            let dirs: Vec<P2> = match *o {
                Curve::Line(p, q) => {
                    let d = sub(q, p);
                    vec![[-d[1], d[0]], [d[1], -d[0]]]
                }
                Curve::Arc { c: oc, .. } => {
                    let d = sub(oc, c);
                    vec![d, [-d[0], -d[1]]]
                }
            };
            for d in dirs {
                let t = d[1].atan2(d[0]);
                if (d[0] != 0.0 || d[1] != 0.0) && Curve::on_arc(start, sweep, t) {
                    out.push([c[0] + r * t.cos(), c[1] + r * t.sin()]);
                }
            }
        }
        if let (Curve::Line(..), Curve::Arc { c, .. }) = (self, o) {
            out.push(self.nearest(*c));
        }
        out
    }

    /// The least distance to `o`, with the points on each.
    pub fn distance(&self, o: &Curve) -> (f64, P2, P2) {
        let mut best = (f64::INFINITY, [0.0; 2], [0.0; 2]);
        for p in self.candidates(o) {
            let q = o.nearest(p);
            if dist(p, q) < best.0 {
                best = (dist(p, q), p, q);
            }
        }
        for q in o.candidates(self) {
            let p = self.nearest(q);
            if dist(p, q) < best.0 {
                best = (dist(p, q), p, q);
            }
        }
        best
    }
}

/// The circle through three points: (centre, radius).
fn circle(a: P2, b: P2, c: P2) -> Option<(P2, f64)> {
    let d = 2.0 * (a[0] * (b[1] - c[1]) + b[0] * (c[1] - a[1]) + c[0] * (a[1] - b[1]));
    if d.abs() < 1e-12 {
        return None;
    }
    let s = |p: P2| p[0] * p[0] + p[1] * p[1];
    let x = (s(a) * (b[1] - c[1]) + s(b) * (c[1] - a[1]) + s(c) * (a[1] - b[1])) / d;
    let y = (s(a) * (c[0] - b[0]) + s(b) * (a[0] - c[0]) + s(c) * (b[0] - a[0])) / d;
    Some(([x, y], dist([x, y], a)))
}

/// A closed loop of points as lines and arcs: straight runs joined, and runs
/// of equal facets turning equally (an arc's) as one arc through them.
pub fn curves(loop_: &[P2]) -> Vec<Curve> {
    // Drop repeated points and points in a straight line.
    let mut pts: Vec<P2> = vec![];
    for &p in loop_ {
        if pts.last().is_none_or(|&q| dist(p, q) > 1e-9) {
            pts.push(p);
        }
    }
    while pts.len() > 1 && dist(pts[0], pts[pts.len() - 1]) <= 1e-9 {
        pts.pop();
    }
    let n0 = pts.len();
    let turn = |pts: &[P2], i: usize| {
        let n = pts.len();
        let (a, b, c) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
        let (u, v) = (sub(b, a), sub(c, b));
        (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1])
    };
    let mut changed = true;
    while changed && pts.len() > 3 {
        changed = false;
        for i in 0..pts.len() {
            if turn(&pts, i).abs() < 1e-7 {
                pts.remove(i);
                changed = true;
                break;
            }
        }
    }
    let n = pts.len();
    if n < 3 {
        return (0..n).map(|i| Curve::Line(pts[i], pts[(i + 1) % n])).collect();
    }
    let _ = n0;
    // Segment i runs from point i to i + 1. A vertex is inside an arc if its
    // turn is small and the facets either side are the same length and turn
    // the same as the next.
    let len = |i: usize| dist(pts[i % n], pts[(i + 1) % n]);
    let arc_vertex = |i: usize| {
        let t = turn(&pts, i);
        t.abs() < 0.5 && (len(i + n - 1) - len(i)).abs() < 1e-6 * len(i).max(1e-9)
    };
    // Start at a vertex that is no arc's inside.
    let Some(first) = (0..n).find(|&i| !arc_vertex(i)) else {
        // Wholly round: one circle.
        let (c, r) = circle(pts[0], pts[n / 3], pts[2 * n / 3]).unwrap_or(([0.0; 2], 0.0));
        let start = (pts[0][1] - c[1]).atan2(pts[0][0] - c[0]);
        let sign = if area(&pts) >= 0.0 { 1.0 } else { -1.0 };
        return vec![Curve::Arc { c, r, start, sweep: sign * std::f64::consts::TAU }];
    };
    let mut out = vec![];
    let mut i = first;
    let mut done = 0;
    while done < n {
        // A run of segments from vertex i through arc vertices.
        let mut j = i + 1;
        while j < first + n && arc_vertex(j % n) && (turn(&pts, j % n) - turn(&pts, (i + 1) % n)).abs() < 1e-6 {
            j += 1;
        }
        let (a, b) = (pts[i % n], pts[j % n]);
        if j - i >= 2 {
            let mid = pts[(i + (j - i) / 2) % n];
            match circle(a, mid, b) {
                Some((c, r)) => {
                    let start = (a[1] - c[1]).atan2(a[0] - c[0]);
                    let end = (b[1] - c[1]).atan2(b[0] - c[0]);
                    let tau = std::f64::consts::TAU;
                    let sweep = if turn(&pts, (i + 1) % n) > 0.0 {
                        (end - start).rem_euclid(tau)
                    } else {
                        -(start - end).rem_euclid(tau)
                    };
                    out.push(Curve::Arc { c, r, start, sweep });
                }
                None => out.push(Curve::Line(a, b)),
            }
        } else {
            out.push(Curve::Line(a, b));
        }
        done += j - i;
        i = j;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rounded_square_is_four_lines_and_four_arcs() {
        let (h, r) = (5.0, 1.0);
        let mut pts = vec![];
        for (cx, cy, a0) in
            [(h - r, -(h - r), -90.0f64), (h - r, h - r, 0.0), (-(h - r), h - r, 90.0), (-(h - r), -(h - r), 180.0)]
        {
            for k in 0..=4 {
                let t = (a0 + 90.0 * k as f64 / 4.0).to_radians();
                pts.push([cx + r * t.cos(), cy + r * t.sin()]);
            }
        }
        let cs = curves(&pts);
        assert_eq!(cs.iter().filter(|c| matches!(c, Curve::Line(..))).count(), 4, "{cs:?}");
        let arcs: Vec<_> = cs
            .iter()
            .filter_map(|c| if let Curve::Arc { r, sweep, .. } = c { Some((*r, *sweep)) } else { None })
            .collect();
        assert_eq!(arcs.len(), 4);
        for (rr, s) in arcs {
            assert!((rr - 1.0).abs() < 1e-9 && (s - std::f64::consts::FRAC_PI_2).abs() < 1e-9, "{rr} {s}");
        }
        // Concentric arcs 0.2 apart are 0.2 apart, exactly.
        let a = Curve::Arc { c: [0.0, 0.0], r: 1.0, start: 0.0, sweep: 1.0 };
        let b = Curve::Arc { c: [0.0, 0.0], r: 1.2, start: 0.5, sweep: 1.0 };
        assert!((a.distance(&b).0 - 0.2).abs() < 1e-12);
        let l = Curve::Line([2.0, -1.0], [2.0, 1.0]);
        assert!((a.distance(&l).0 - 1.0).abs() < 1e-12);
    }
}
