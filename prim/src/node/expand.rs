//! A node at values, laid out: every shape it holds, at any depth, as an
//! [`Instance`]: the shape node, its values worked out to plain numbers and
//! texts, and where it goes in the node's frame. Checks are made on the way,
//! of each node that is placed (one a `when` leaves out, or a row's key
//! hasn't got, isn't there and isn't checked).
//!
//! Laying out is arithmetic only; building is `build`'s, cached by shape and
//! values, so a value that only moves things builds nothing.

use std::collections::HashSet;
use std::sync::Arc;

use super::{Body, Child, Composite, Node, Part, Place, What, value_text};
use crate::Error;
use crate::expr::{Env, Value};

/// A rotation (rows).
pub type Matrix = [[f64; 3]; 3];

pub const IDENTITY: Matrix = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn mul(a: &Matrix, b: &Matrix) -> Matrix {
    let mut m = [[0.0; 3]; 3];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    m
}

fn apply(m: &Matrix, v: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| (0..3).map(|k| m[i][k] * v[k]).sum())
}

/// About `axis` (0–2) by `degrees`, anticlockwise seen from its + end;
/// quarter turns exact.
pub fn turn(axis: usize, degrees: f64) -> Matrix {
    let q = degrees / 90.0;
    let (c, s) = if q == q.round() {
        [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][(q.round() as i64).rem_euclid(4) as usize]
    } else {
        let (s, c) = degrees.to_radians().sin_cos();
        (c, s)
    };
    match axis {
        0 => [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
        1 => [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]],
        _ => [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
    }
}

/// `p' = m p + t`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine {
    pub m: Matrix,
    pub t: [f64; 3],
}

impl Affine {
    pub const IDENTITY: Affine = Affine { m: IDENTITY, t: [0.0; 3] };

    /// The mirror across the plane through the origin normal to `axis`.
    pub fn mirror(axis: usize) -> Affine {
        let mut m = IDENTITY;
        m[axis][axis] = -1.0;
        Affine { m, t: [0.0; 3] }
    }

    /// `inner`, then this.
    pub fn then(&self, inner: &Affine) -> Affine {
        let t = apply(&self.m, inner.t);
        Affine { m: mul(&self.m, &inner.m), t: [t[0] + self.t[0], t[1] + self.t[1], t[2] + self.t[2]] }
    }

    pub fn apply(&self, p: [f64; 3]) -> [f64; 3] {
        let q = apply(&self.m, p);
        [q[0] + self.t[0], q[1] + self.t[1], q[2] + self.t[2]]
    }

    /// Whether it turns a surface inside out (an odd number of mirrors).
    pub fn mirrored(&self) -> bool {
        let m = &self.m;
        let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
        det < 0.0
    }
}

impl Place {
    /// At `env`: scaled, turned about the pivot, moved.
    pub fn affine(&self, env: &Env) -> Result<Affine, Error> {
        let num3 = |p: &[super::Formula; 3]| -> Result<[f64; 3], Error> {
            Ok([p[0].num(env)?, p[1].num(env)?, p[2].num(env)?])
        };
        let mut r = IDENTITY;
        for (a, angle) in &self.turn {
            r = mul(&turn(*a, angle.num(env)?), &r);
        }
        let s = num3(&self.scale)?;
        let pivot = num3(&self.pivot)?;
        let at = num3(&self.at)?;
        let mut m = r;
        for row in &mut m {
            for (j, v) in row.iter_mut().enumerate() {
                *v *= s[j];
            }
        }
        let rp = apply(&r, pivot);
        Ok(Affine { m, t: [0, 1, 2].map(|i| pivot[i] - rp[i] + at[i]) })
    }
}

/// A shape placed.
#[derive(Debug, Clone, PartialEq)]
pub struct Instance {
    /// Where it came from, by the names of what placed it (`case/bottom/edge_3S`).
    pub name: String,
    /// The part it is, by part names (`bottom/edge_x/S`).
    pub part: String,
    /// The shape node.
    pub node: Arc<Node>,
    /// Its values, worked out: each a number or `'text`.
    pub values: Vec<(String, String)>,
    /// The compound's pieces it takes, or all.
    pub pieces: Option<Arc<[String]>>,
    /// The pieces it prints as, if not those it takes.
    pub prints: Option<Arc<[String]>>,
    pub colour: Option<[f64; 3]>,
    pub print: bool,
    pub hidden: bool,
    /// How solid it is drawn, 0 to 1: the opacities of what placed it,
    /// multiplied. For viewing only.
    pub opacity: f64,
    /// Its part's own mirror (across the plane through the part's origin
    /// normal to this axis), already in `place`: how it prints.
    pub mirror: Option<usize>,
    /// Into the node's frame, mirror included.
    pub place: Affine,
}

/// A node laid out: its shapes, and the messages of the checks that fail.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Expanded {
    pub instances: Vec<Instance>,
    pub failed: Vec<String>,
}

/// What a placed part inherits from what placed it.
#[derive(Clone, Copy)]
struct Path<'a> {
    name: &'a str,
    part: &'a str,
    /// Prefixed to its checks' messages (`part bottom: `).
    checks: &'a str,
    colour: Option<[f64; 3]>,
    print: bool,
    hidden: bool,
    opacity: f64,
}

struct Out {
    instances: Vec<Instance>,
    failed: Vec<String>,
    seen: HashSet<String>,
}

impl Out {
    fn fail(&mut self, message: String) {
        if self.seen.insert(message.clone()) {
            self.failed.push(message);
        }
    }
}

impl Node {
    /// Laid out at `values` over its own: every shape it holds, placed, and
    /// the checks that fail. A shape is one instance of itself.
    pub fn expand(&self, values: &[(String, String)]) -> Result<Expanded, Error> {
        let mut out = Out { instances: vec![], failed: vec![], seen: HashSet::new() };
        let root = Path { name: "", part: "", checks: "", colour: None, print: false, hidden: false, opacity: 1.0 };
        match &self.body {
            Body::Shape => {
                let node = Arc::new(self.clone());
                let values = self.names(values).map(|_| values.to_vec())?;
                shape(&node, values, Affine::IDENTITY, self.key(), self.key(), None, None, None, root, &mut out);
            }
            Body::Composite(c) => {
                let env = self.names(values)?;
                let own: Vec<String> = self.head.failed_checks(&env)?.into_iter().map(String::from).collect();
                if own.is_empty() {
                    for ch in &c.children {
                        child(c, ch, &env, &Affine::IDENTITY, root, &mut out)?;
                    }
                } else {
                    own.into_iter().for_each(|m| out.fail(m));
                }
            }
        }
        Ok(Expanded { instances: out.instances, failed: out.failed })
    }
}

/// A shape's instance, its checks made (once for its node and values).
#[allow(clippy::too_many_arguments)]
fn shape(
    node: &Arc<Node>,
    values: Vec<(String, String)>,
    place: Affine,
    name: &str,
    part: &str,
    pieces: Option<Arc<[String]>>,
    prints: Option<Arc<[String]>>,
    mirror: Option<usize>,
    at: Path,
    out: &mut Out,
) {
    let values = settled(node, values);
    for m in super::build::checks(node, &values).iter() {
        out.fail(format!("{}{m}", at.checks));
    }
    out.instances.push(Instance {
        name: name.to_string(),
        part: part.to_string(),
        node: node.clone(),
        values,
        pieces,
        prints,
        colour: at.colour,
        print: at.print,
        hidden: at.hidden,
        opacity: at.opacity,
        mirror,
        place,
    });
}

/// Every one of a shape's params at `values`, worked out, in its params'
/// order: the same object has the same values however they were written (a
/// default given or left out, `330` or `330.0`, a formula or its number), so
/// it is checked and built once ([`super::build`] keeps both by values).
/// Values that don't work out are kept as given, for the checks to say why.
pub(crate) fn settled(node: &Node, values: Vec<(String, String)>) -> Vec<(String, String)> {
    match node.names(&values) {
        Ok(env) => {
            node.head.params.iter().filter_map(|p| env.get(&p.name).map(|v| (p.name.clone(), value_text(v)))).collect()
        }
        Err(_) => values,
    }
}

fn join(prefix: &str, name: &str) -> String {
    if prefix.is_empty() { name.to_string() } else { format!("{prefix}/{name}") }
}

/// A child of `c`, at its parent's `env` and place.
fn child(c: &Composite, ch: &Child, env: &Env, parent: &Affine, at: Path, out: &mut Out) -> Result<(), Error> {
    let err = |e: Error| Error(format!("{}: {}", join(at.name, &ch.name), explained(e, env).0));
    match &ch.repeat {
        None => one(c, ch, env, parent, at, out).map_err(err),
        Some(r) => {
            let n = r.count.num(env).map_err(err)?.trunc().max(0.0) as usize;
            let mut env = env.clone();
            for k in 0..n {
                env.set(&r.index, k as f64);
                one(c, ch, &env, parent, at, out).map_err(err)?;
            }
            Ok(())
        }
    }
}

fn one(c: &Composite, ch: &Child, env: &Env, parent: &Affine, at: Path, out: &mut Out) -> Result<(), Error> {
    if let Some(w) = &ch.when
        && w.num(env)? <= 0.0
    {
        return Ok(());
    }
    let local = ch.place.affine(env)?;
    let here = parent.then(&local);
    let opacity = match &ch.opacity {
        Some(o) => at.opacity * o.num(env)?.clamp(0.0, 1.0),
        None => at.opacity,
    };
    let at = Path { hidden: at.hidden || ch.hidden, opacity, ..at };
    match &ch.what {
        What::Part(p) => use_part(c.part(p).expect("parts checked on read"), env, here, &ch.name, at, out),
        What::Group(cs) => cs.iter().try_for_each(|g| child(c, g, env, &here, at, out)),
        What::Row(r) => {
            let key = match r.key.eval(env)? {
                Value::Text(t) => t,
                Value::Number(n) => return Err(Error(format!("its key is {n}, a number, not text"))),
            };
            let (ax, neg) = r.along;
            let gap = r.gap.num(env)?;
            let mut s = r.lead.num(env)?;
            for (k, letter) in key.chars().enumerate() {
                let Some((_, part, length)) = r.pieces.iter().find(|(l, _, _)| *l == letter) else {
                    let letters: String = r.pieces.iter().map(|p| p.0).collect();
                    return Err(Error(format!("its key {key:?} has {letter:?}, not one of {letters:?}")));
                };
                // Along the row in the parent's frame, from where the child's
                // place puts the first.
                let mut piece = local;
                piece.t[ax] += if neg { -s } else { s };
                let name = format!("{}_{}{letter}", ch.name, k + 1);
                use_part(c.part(part).expect("parts checked on read"), env, parent.then(&piece), &name, at, out)?;
                s += length.num(env)? + gap;
            }
            Ok(())
        }
    }
}

/// `e`, and if it is about a name not known, the names that are.
pub(crate) fn explained(e: Error, env: &Env) -> Error {
    if !e.0.contains("unknown name") {
        return e;
    }
    let mut names: Vec<&str> = env.iter().map(|(n, _)| n).filter(|n| !n.contains('.')).collect();
    names.sort_unstable();
    let more = names.len().saturating_sub(16);
    names.truncate(16);
    let tail = if more > 0 { format!(" and {more} more") } else { String::new() };
    Error(format!("{} (the names here: {}{tail})", e.0, names.join(", ")))
}

/// A part's values worked out at its holder's `env`. A value may also read
/// the part's own params (`latch_spacing = length / 4`: the part's
/// `length`, given or its default) where the holder has no such name: the
/// holder's names come first.
fn part_values(part: &Part, env: &Env) -> Result<Vec<(String, String)>, Error> {
    let say = |k: &str, e: Error, env: &Env| Error(format!("part {}: {k}: {}", part.name, explained(e, env).0));
    let mut done: Vec<(String, String)> = Vec::with_capacity(part.values.len());
    let mut todo: Vec<&(String, super::Formula)> = vec![];
    for v in &part.values {
        match v.1.eval(env) {
            Ok(x) => done.push((v.0.clone(), value_text(&x))),
            Err(_) => todo.push(v),
        }
    }
    let own = |n: &str| part.node.head.params.iter().any(|p| p.name == n) && env.get(n).is_none();
    while !todo.is_empty() {
        // The part's own names at the values worked out so far, under the holder's.
        let mut both = part.node.names(&done).unwrap_or_default();
        for (n, v) in env.iter() {
            both.set_value(n, v.clone());
        }
        let before = todo.len();
        let mut left = vec![];
        for v in todo {
            let mut reads = vec![];
            v.1.names(&mut reads);
            // Only once every own value it reads is worked out.
            let waits = reads
                .iter()
                .any(|n| own(n) && part.values.iter().any(|(k, _)| k == n) && !done.iter().any(|(k, _)| k == n));
            match (waits, v.1.eval(&both)) {
                (false, Ok(x)) => done.push((v.0.clone(), value_text(&x))),
                _ => left.push(v),
            }
        }
        todo = left;
        if todo.len() == before {
            let (k, f) = todo[0];
            return Err(match f.eval(&both) {
                Err(e) => say(k, e, &both),
                Ok(_) => Error(format!("part {}: {k} and the values it reads read each other", part.name)),
            });
        }
    }
    // In the part's own order, as given.
    Ok(part.values.iter().filter_map(|(k, _)| done.iter().find(|(d, _)| d == k).cloned()).collect())
}

fn use_part(part: &Part, env: &Env, place: Affine, name: &str, at: Path, out: &mut Out) -> Result<(), Error> {
    let values = part_values(part, env)?;
    let place = match part.mirror {
        Some(m) => place.then(&Affine::mirror(m)),
        None => place,
    };
    let name = join(at.name, name);
    let path = join(at.part, &part.name);
    let checks = format!("{}part {}: ", at.checks, part.name);
    let here = Path {
        name: &name,
        part: &path,
        checks: &checks,
        colour: part.colour.or(at.colour),
        print: at.print || part.print,
        hidden: at.hidden,
        opacity: at.opacity,
    };
    match &part.node.body {
        Body::Shape => {
            shape(
                &part.node,
                values,
                place,
                &name,
                &path,
                part.pieces.clone(),
                part.prints.clone(),
                part.mirror,
                here,
                out,
            );
            Ok(())
        }
        Body::Composite(inner) => {
            let env = part.node.names(&values).map_err(|e| Error(format!("part {}: {}", part.name, e.0)))?;
            let own: Vec<&str> = part.node.head.failed_checks(&env)?;
            if !own.is_empty() {
                own.into_iter().for_each(|m| out.fail(format!("{checks}{m}")));
                return Ok(());
            }
            inner.children.iter().try_for_each(|ch| child(inner, ch, &env, &place, here, out))
        }
    }
}
