//! A primitive at its values as a tree of leaves, for drawing (plan G2):
//! each leaf a shape meshed alone and placed by an affine map, the leaves
//! joined by union, intersection and subtraction, which are never built.
//! A drawing app resolves them per pixel (image-space CSG), so a value that
//! only moves, turns or scales a leaf needs no new geometry at all.
//!
//! `move`, `turn`, `array` and `polar` become placements; a box is the one
//! unit cube, scaled and placed. Every other shape is meshed as `build`
//! meshes it, at its own values. The pieces are those `build` makes, named
//! the same, and inside and outside agree with its solids (tests/tree.rs).
//!
//! A tool far bigger than what it is cut from (a `beyond` cube, a metre
//! across) is clipped to that, grown a little: outside it, the tool changes
//! nothing, and a drawing would otherwise follow every pixel's ray through
//! it. So are an intersection's operands, to the others.
//!
//! A shape is kept once, its corner at the origin: one the same but moved
//! (a hinge's every ring is built where it goes) is the first placed. A
//! clip is made relative to what it cuts, and kept likewise: each ring's
//! tool, cut the same, is cut once. The shapes to mesh and to draw are
//! then a ring's, not every ring's.
//!
//! An extruded text is its outlines' prisms, each less its holes' (a
//! glyph's counters), joined: none of it built, a letter that comes again
//! one shape placed again.

use std::collections::HashMap;

use super::{Builder, index_key, op_name};
use crate::Error;
use crate::csg::{Bounds, Polygon, Solid, V3, cuboid, v3};
use crate::expr::Env;
use crate::json::Value as Json;

/// An affine map: `p ↦ m p + t` (`m` by rows).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub m: [[f64; 3]; 3],
    pub t: [f64; 3],
}

impl Place {
    pub const IDENTITY: Place = Place { m: crate::recipe::IDENTITY, t: [0.0; 3] };

    pub fn moved(d: V3) -> Place {
        Place { t: [d.x, d.y, d.z], ..Place::IDENTITY }
    }

    pub fn linear(m: [[f64; 3]; 3]) -> Place {
        Place { m, t: [0.0; 3] }
    }

    /// `p` placed.
    pub fn apply(&self, p: V3) -> V3 {
        let m = &self.m;
        v3(
            m[0][0] * p.x + m[0][1] * p.y + m[0][2] * p.z + self.t[0],
            m[1][0] * p.x + m[1][1] * p.y + m[1][2] * p.z + self.t[1],
            m[2][0] * p.x + m[2][1] * p.y + m[2][2] * p.z + self.t[2],
        )
    }

    /// This, then `outer`.
    pub fn then(&self, outer: &Place) -> Place {
        let (a, b) = (&outer.m, &self.m);
        let mut m = [[0.0; 3]; 3];
        for (i, row) in m.iter_mut().enumerate() {
            for (j, x) in row.iter_mut().enumerate() {
                *x = (0..3).map(|k| a[i][k] * b[k][j]).sum();
            }
        }
        let t = outer.apply(v3(self.t[0], self.t[1], self.t[2]));
        Place { m, t: [t.x, t.y, t.z] }
    }

    /// The map back, if there is one.
    pub fn inverse(&self) -> Option<Place> {
        let m = &self.m;
        let c = |i: usize, j: usize| {
            let (r0, r1) = ((i + 1) % 3, (i + 2) % 3);
            let (c0, c1) = ((j + 1) % 3, (j + 2) % 3);
            m[r0][c0] * m[r1][c1] - m[r0][c1] * m[r1][c0]
        };
        let det: f64 = (0..3).map(|j| m[0][j] * c(0, j)).sum();
        if det.abs() < 1e-300 {
            return None;
        }
        let mut inv = [[0.0; 3]; 3];
        for (i, row) in inv.iter_mut().enumerate() {
            for (j, x) in row.iter_mut().enumerate() {
                *x = c(j, i) / det;
            }
        }
        let back = Place::linear(inv);
        let t = back.apply(v3(-self.t[0], -self.t[1], -self.t[2]));
        Some(Place { m: inv, t: [t.x, t.y, t.z] })
    }
}

/// Leaves joined: a solid as booleans of placed shapes.
#[derive(Debug, Clone, PartialEq)]
pub enum Csg {
    /// Shape `shape` (an index into [`Tree::shapes`]), placed.
    Leaf(usize, Place),
    /// In any.
    Union(Vec<Csg>),
    /// In all.
    Intersect(Vec<Csg>),
    /// In the first and in none of the rest.
    Subtract(Box<Csg>, Vec<Csg>),
}

impl Csg {
    fn placed(self, p: &Place) -> Csg {
        match self {
            Csg::Leaf(s, q) => Csg::Leaf(s, q.then(p)),
            Csg::Union(v) => Csg::Union(v.into_iter().map(|c| c.placed(p)).collect()),
            Csg::Intersect(v) => Csg::Intersect(v.into_iter().map(|c| c.placed(p)).collect()),
            Csg::Subtract(b, v) => Csg::Subtract(Box::new(b.placed(p)), v.into_iter().map(|c| c.placed(p)).collect()),
        }
    }

    /// Its leaves, in order.
    pub fn leaves(&self) -> Vec<(usize, Place)> {
        let mut out = vec![];
        self.each_leaf(&mut |s, p| out.push((s, *p)));
        out
    }

    fn each_leaf(&self, f: &mut impl FnMut(usize, &Place)) {
        match self {
            Csg::Leaf(s, p) => f(*s, p),
            Csg::Union(v) | Csg::Intersect(v) => v.iter().for_each(|c| c.each_leaf(f)),
            Csg::Subtract(b, v) => {
                b.each_leaf(f);
                v.iter().for_each(|c| c.each_leaf(f));
            }
        }
    }

    /// Whether it holds `p`, by `inside(shape, p)` for each leaf (`p` taken
    /// back into the shape's own frame).
    pub fn contains(&self, p: V3, inside: &impl Fn(usize, V3) -> bool) -> bool {
        match self {
            Csg::Leaf(s, place) => place.inverse().is_some_and(|back| inside(*s, back.apply(p))),
            Csg::Union(v) => v.iter().any(|c| c.contains(p, inside)),
            Csg::Intersect(v) => !v.is_empty() && v.iter().all(|c| c.contains(p, inside)),
            Csg::Subtract(b, v) => b.contains(p, inside) && !v.iter().any(|c| c.contains(p, inside)),
        }
    }

    /// Its extent: every leaf's shape's corners, placed.
    pub fn bounds(&self, shapes: &[Solid]) -> Option<Bounds> {
        let mut out: Option<Bounds> = None;
        for (s, place) in self.leaves() {
            let Some((lo, hi)) = shapes[s].bounds() else { continue };
            for k in 0..8 {
                let pick = |bit: usize, a: f64, b: f64| if k >> bit & 1 == 1 { b } else { a };
                let p = place.apply(v3(pick(0, lo.x, hi.x), pick(1, lo.y, hi.y), pick(2, lo.z, hi.z)));
                out = Some(out.map_or((p, p), |(a, b)| (a.min(p), b.max(p))));
            }
        }
        out
    }

    /// The same inside `region` (all of it if none), each oversized leaf
    /// cut down to what it can change.
    fn clipped(self, region: Option<Bounds>, trees: &mut Trees) -> Csg {
        match self {
            Csg::Leaf(s, place) => match region {
                Some(r) => clip_leaf(s, place, r, trees),
                None => Csg::Leaf(s, place),
            },
            Csg::Union(v) => Csg::Union(v.into_iter().map(|c| c.clipped(region, trees)).collect()),
            Csg::Intersect(v) => {
                let mut r = region;
                for c in &v {
                    r = meet(r, c.bounds(&trees.shapes));
                }
                Csg::Intersect(v.into_iter().map(|c| c.clipped(r, trees)).collect())
            }
            Csg::Subtract(b, v) => {
                let b = b.clipped(region, trees);
                let r = meet(region, b.bounds(&trees.shapes));
                Csg::Subtract(Box::new(b), v.into_iter().map(|c| c.clipped(r, trees)).collect())
            }
        }
    }

    /// One solid of several.
    fn union(mut parts: Vec<Csg>) -> Csg {
        if parts.len() == 1 { parts.pop().expect("one") } else { Csg::Union(parts) }
    }
}

/// Both, or whichever there is.
fn meet(a: Option<Bounds>, b: Option<Bounds>) -> Option<Bounds> {
    match (a, b) {
        (Some((a0, a1)), Some((b0, b1))) => Some((a0.max(b0), a1.min(b1))),
        (a, None) => a,
        (None, b) => b,
    }
}

/// Leaf `s` placed, cut down to `region` grown a little if it reaches more
/// than the region's own size beyond it; else as it is.
fn clip_leaf(s: usize, place: Place, (lo, hi): Bounds, trees: &mut Trees) -> Csg {
    let size = hi - lo;
    let grow = size * 0.01 + v3(0.1, 0.1, 0.1);
    let (lo, hi) = (lo - grow, hi + grow);
    let leaf = Csg::Leaf(s, place);
    let Some((a, b)) = leaf.bounds(&trees.shapes) else { return leaf };
    let reach = (0..3).map(|i| (lo.at(i) - a.at(i)).max(b.at(i) - hi.at(i)) / size.at(i).max(1e-9)).fold(0.0, f64::max);
    if reach <= 1.0 {
        return leaf;
    }
    if (0..3).any(|i| hi.at(i) <= lo.at(i) || b.at(i) <= lo.at(i) || a.at(i) >= hi.at(i)) {
        // Nowhere near: nothing.
        return Csg::Union(vec![]);
    }
    // Cut where it reaches past the region, relative to its own corner
    // `a`: the same tool placed the same, anywhere, cut the same.
    let (cut_lo, cut_hi) = (lo.max(a) - a, hi.min(b) - a);
    let local = Place { m: place.m, t: [place.t[0] - a.x, place.t[1] - a.y, place.t[2] - a.z] };
    let mut key = vec![s as i64];
    key.extend(local.m.iter().flatten().chain(&local.t).map(|&v| nm(v)));
    key.extend([cut_lo, cut_hi].iter().flat_map(|c| [c.x, c.y, c.z]).map(nm));
    let clipped = match trees.clips.get(&key) {
        Some(c) => c.clone(),
        None => {
            let placed = Solid::new(
                trees.shapes[s]
                    .polys
                    .iter()
                    .filter_map(|p| Polygon::new(p.verts.iter().map(|&v| local.apply(v)).collect()))
                    .collect(),
            );
            let c = trees.leaf(placed.intersect(cuboid(cut_lo, cut_hi)));
            trees.clips.insert(key, c.clone());
            c
        }
    };
    clipped.placed(&Place::moved(a))
}

/// `v` (mm) to a nanometre: keys for shapes the same, though built at
/// places that add up a little differently.
fn nm(v: f64) -> i64 {
    (v * 1e6).round() as i64
}

/// A piece as a tree: the name `build` gives it, and its booleans.
#[derive(Debug, Clone, PartialEq)]
pub struct TreePiece {
    pub name: Option<String>,
    pub csg: Csg,
}

/// A primitive at its values for drawing: the shapes, each meshed once,
/// and the pieces made of them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tree {
    pub shapes: Vec<Solid>,
    pub pieces: Vec<TreePiece>,
}

/// What [`Builder::tree`] keeps between operations.
#[derive(Debug, Default)]
pub(super) struct Trees {
    made: HashMap<(usize, Option<u64>), Vec<TreePiece>>,
    shapes: Vec<Solid>,
    unit_cube: Option<usize>,
    /// Each shape kept, by its corners to a nanometre, its corner at the origin.
    kept: HashMap<Vec<i64>, usize>,
    /// Clips made (`clip_leaf`): by the shape, its placement and the cut,
    /// relative to its corner, the leaf it is cut to.
    clips: HashMap<Vec<i64>, Csg>,
}

impl Trees {
    fn shape(&mut self, s: Solid) -> usize {
        self.shapes.push(s);
        self.shapes.len() - 1
    }

    /// `s` as a leaf: a shape kept already, moved, if it is one.
    fn leaf(&mut self, s: Solid) -> Csg {
        let Some((lo, _)) = s.bounds() else { return Csg::Leaf(self.shape(s), Place::IDENTITY) };
        let s = s.translated(V3::default() - lo);
        let key: Vec<i64> = s.polys.iter().flat_map(|p| &p.verts).flat_map(|v| [nm(v.x), nm(v.y), nm(v.z)]).collect();
        let i = match self.kept.get(&key) {
            Some(&i) => i,
            None => {
                let i = self.shape(s);
                self.kept.insert(key, i);
                i
            }
        };
        Csg::Leaf(i, Place::moved(lo))
    }

    fn unit_cube(&mut self) -> usize {
        match self.unit_cube {
            Some(i) => i,
            None => {
                let i = self.shape(cuboid(v3(0.0, 0.0, 0.0), v3(1.0, 1.0, 1.0)));
                self.unit_cube = Some(i);
                i
            }
        }
    }
}

impl Builder<'_> {
    /// Operation `id` at `env` as a tree, and every shape it uses.
    pub fn tree(&mut self, id: usize, env: &Env) -> Result<Tree, Error> {
        let mut trees = Trees::default();
        let pieces: Vec<TreePiece> = self
            .tree_of(id, env, &mut trees)?
            .into_iter()
            .map(|p| TreePiece { name: p.name, csg: p.csg.clipped(None, &mut trees) })
            .collect();
        Ok(Tree { shapes: trees.shapes, pieces })
    }

    fn tree_of(&mut self, id: usize, env: &Env, trees: &mut Trees) -> Result<Vec<TreePiece>, Error> {
        let key = (id, if self.uses_index[id] { index_key(env) } else { None });
        if let Some(p) = trees.made.get(&key) {
            return Ok(p.clone());
        }
        let op = &self.ops[id];
        let made = self
            .tree_op(op, env, trees)
            .map_err(|e| if e.0.starts_with("operation ") { e } else { Error(format!("{}: {e}", op_name(op))) })?;
        trees.made.insert(key, made.clone());
        Ok(made)
    }

    /// Operation `id`'s pieces as one solid.
    fn csg(&mut self, id: usize, env: &Env, trees: &mut Trees) -> Result<Csg, Error> {
        Ok(Csg::union(self.tree_of(id, env, trees)?.into_iter().map(|p| p.csg).collect()))
    }

    fn tree_op(&mut self, op: &Json, env: &Env, trees: &mut Trees) -> Result<Vec<TreePiece>, Error> {
        let kind = op.get("op").and_then(Json::as_str).unwrap_or("");
        let placed = |pieces: Vec<TreePiece>, p: &Place| {
            pieces.into_iter().map(|t| TreePiece { name: t.name, csg: t.csg.placed(p) }).collect()
        };
        let csg = match kind {
            "box" => {
                let (x, y, z) = (self.span(op, "x", env)?, self.span(op, "y", env)?, self.span(op, "z", env)?);
                if x.1 > x.0 && y.1 > y.0 && z.1 > z.0 {
                    let scale = [[x.1 - x.0, 0.0, 0.0], [0.0, y.1 - y.0, 0.0], [0.0, 0.0, z.1 - z.0]];
                    Csg::Leaf(trees.unit_cube(), Place { m: scale, t: [x.0, y.0, z.0] })
                } else {
                    trees.leaf(cuboid(v3(x.0, y.0, z.0), v3(x.1, y.1, z.1)))
                }
            }
            "move" => {
                let d = self.nums(Self::field(op, "by")?, env)?;
                let base = self.tree_of(Self::reference(op, "base")?, env, trees)?;
                return Ok(placed(base, &Place::moved(v3(d[0], d[1], d[2]))));
            }
            "turn" => {
                let axis = match Self::field(op, "axis")?.as_str() {
                    Some("x") => 0,
                    Some("y") => 1,
                    Some("z") => 2,
                    a => return Err(Error(format!("turn about {a:?}"))),
                };
                let m = crate::recipe::turn(axis, self.num(op, "angle", env)?);
                let base = self.tree_of(Self::reference(op, "base")?, env, trees)?;
                return Ok(placed(base, &Place::linear(m)));
            }
            "array" => {
                let base = self.csg(Self::reference(op, "base")?, env, trees)?;
                let along =
                    Self::field(op, "along")?.as_object().ok_or_else(|| Error("\"along\" is not an object".into()))?;
                let mut copies = vec![base];
                for (axis, a) in along {
                    let i = match axis.as_str() {
                        "x" => 0,
                        "y" => 1,
                        "z" => 2,
                        _ => return Err(Error(format!("array along {axis:?}"))),
                    };
                    let n = self.count(a, "count", env)?;
                    let (start, step) = (self.num(a, "start", env)?, self.num(a, "step", env)?);
                    let mut next = Vec::with_capacity(copies.len() * n);
                    for c in &copies {
                        for k in 0..n {
                            let d = V3::default().with(i, start + k as f64 * step);
                            next.push(c.clone().placed(&Place::moved(d)));
                        }
                    }
                    copies = next;
                }
                Csg::Union(copies)
            }
            "polar" => {
                let base = self.csg(Self::reference(op, "base")?, env, trees)?;
                let n = self.count(op, "count", env)?;
                let angle = self.num(op, "angle", env)?;
                let step = if (angle - 360.0).abs() < 1e-9 { angle / n as f64 } else { angle / (n.max(2) - 1) as f64 };
                Csg::Union(
                    (0..n)
                        .map(|k| {
                            let (s, c) = (k as f64 * step).to_radians().sin_cos();
                            base.clone().placed(&Place::linear([[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]]))
                        })
                        .collect(),
                )
            }
            "fuse" | "common" | "compound" => {
                let of = Self::references(op, "of")?;
                if kind == "compound" {
                    let mut out = vec![];
                    for id in of {
                        out.extend(self.tree_of(id, env, trees)?);
                    }
                    return Ok(out);
                }
                let mut solids = vec![];
                for id in of {
                    solids.push(self.csg(id, env, trees)?);
                }
                if kind == "fuse" { Csg::Union(solids) } else { Csg::Intersect(solids) }
            }
            "cut" => {
                let base = self.csg(Self::reference(op, "base")?, env, trees)?;
                let mut tools = vec![];
                for id in Self::references(op, "tools")? {
                    tools.push(self.csg(id, env, trees)?);
                }
                Csg::Subtract(Box::new(base), tools)
            }
            "choose" => {
                let guard = self.num(op, "guard", env)?;
                let next = Self::reference(op, if guard > 0.0 { "then" } else { "otherwise" })?;
                return self.tree_of(next, env, trees);
            }
            // A text's outlines as prisms, each less its holes: no booleans built.
            "extrude" => {
                let (flat, range) = self.extrusion(op, env)?;
                let mut parts = vec![];
                for (outer, holes) in crate::text::prisms(&flat, range)? {
                    let outer = trees.leaf(outer);
                    parts.push(match holes.is_empty() {
                        true => outer,
                        false => Csg::Subtract(Box::new(outer), holes.into_iter().map(|h| trees.leaf(h)).collect()),
                    });
                }
                Csg::union(parts)
            }
            "series" => {
                let n = self.num(op, "count", env)?.trunc();
                if n < 1.0 {
                    return Err(Error(format!("a count of {n}: nothing to build")));
                }
                let item = Self::reference(op, "item")?;
                let mut pieces = vec![];
                for k in 0..n as usize {
                    let mut env = env.clone();
                    env.set("i", k as f64);
                    pieces.extend(self.tree_of(item, &env, trees)?);
                }
                if op.get("join").and_then(Json::as_str) == Some("compound") {
                    return Ok(pieces);
                }
                Csg::Union(pieces.into_iter().map(|p| p.csg).collect())
            }
            // A shape of its own, meshed as `build` meshes it.
            _ => {
                let mut built = self.op(op, env)?;
                let solid = built.pop().filter(|_| built.is_empty()).ok_or_else(|| Error("not one solid".into()))?;
                trees.leaf(solid.solid)
            }
        };
        let name = op.get("name").and_then(Json::as_str).map(String::from);
        Ok(vec![TreePiece { name, csg }])
    }
}

/// The pieces of `ops` from `result` at `env`, as trees.
pub fn tree(ops: &[Json], result: usize, env: &Env) -> Result<Tree, Error> {
    Builder::new(ops)?.tree(result, env)
}
