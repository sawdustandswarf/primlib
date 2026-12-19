//! Building shapes, once: every shape built is kept, by its node's id and
//! its values, in one cache shared by everything that builds (a document's
//! objects, a composite's parts, frame after frame of motion). A value that
//! moves things builds nothing; one that resizes a part builds that part.
//! The cache holds the most recently used builds, up to `KEEP`.
//!
//! A build's triangles are made the first time they're asked for, and kept
//! with it.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use super::expand::{Affine, Instance};
use super::{Body, Node};
use crate::Error;
use crate::build::Piece;
use crate::csg::V3;
use crate::mesh::{Mesh, watertight};

/// How many builds are kept.
pub const KEEP: usize = 1024;

/// A shape at values: its pieces, or why it won't build.
#[derive(Debug)]
pub struct Built {
    pub pieces: Result<Vec<Piece>, Error>,
    triangles: OnceLock<Vec<Vec<[V3; 3]>>>,
}

impl Built {
    /// Each piece's triangles, closed (`mesh::watertight`), in its own frame.
    pub fn triangles(&self) -> &[Vec<[V3; 3]>] {
        self.triangles.get_or_init(|| match &self.pieces {
            Ok(ps) => crate::par::map(ps, |p| watertight(&p.solid)),
            Err(_) => vec![],
        })
    }
}

type Key = (u64, Vec<(String, String)>);

#[derive(Default)]
struct Cache {
    builds: HashMap<Key, (Arc<Built>, u64)>,
    checks: HashMap<Key, (Arc<Vec<String>>, u64)>,
    clock: u64,
}

fn cache() -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(Mutex::default)
}

fn lock() -> std::sync::MutexGuard<'static, Cache> {
    cache().lock().unwrap_or_else(|e| e.into_inner())
}

/// Keeps the `KEEP` most recently used of `map`.
fn trim<V>(map: &mut HashMap<Key, (V, u64)>) {
    if map.len() <= KEEP {
        return;
    }
    let mut ages: Vec<u64> = map.values().map(|v| v.1).collect();
    ages.sort_unstable();
    let cut = ages[map.len() - KEEP];
    map.retain(|_, v| v.1 >= cut);
}

/// The messages of `node`'s own checks that fail at `values` (a shape's: a
/// composite's are made as it is laid out).
pub fn checks(node: &Node, values: &[(String, String)]) -> Arc<Vec<String>> {
    let key = (node.id, values.to_vec());
    {
        let mut c = lock();
        c.clock += 1;
        let now = c.clock;
        if let Some(v) = c.checks.get_mut(&key) {
            v.1 = now;
            return v.0.clone();
        }
    }
    let failed = node
        .head
        .names(values)
        .and_then(|env| Ok(node.head.failed_checks(&env)?.into_iter().map(String::from).collect()))
        .unwrap_or_else(|e| vec![e.0]);
    let failed = Arc::new(failed);
    let mut c = lock();
    let now = c.clock;
    c.checks.insert(key, (failed.clone(), now));
    trim(&mut c.checks);
    failed
}

/// Each `(shape, values)` built: from the cache, or now, those not in it in
/// parallel.
pub fn builds(items: &[(&Node, &[(String, String)])]) -> Vec<Arc<Built>> {
    let mut found: Vec<Option<Arc<Built>>> = {
        let mut c = lock();
        c.clock += 1;
        let now = c.clock;
        items
            .iter()
            .map(|(n, v)| {
                c.builds.get_mut(&(n.id, v.to_vec())).map(|b| {
                    b.1 = now;
                    b.0.clone()
                })
            })
            .collect()
    };
    // Each missing build once, however many items want it.
    let mut todo: Vec<usize> = vec![];
    for (i, f) in found.iter().enumerate() {
        if f.is_none() && !todo.iter().any(|&j| items[j].0.id == items[i].0.id && items[j].1 == items[i].1) {
            todo.push(i);
        }
    }
    if !todo.is_empty() {
        let made = crate::par::map(&todo, |&i| {
            let (node, values) = items[i];
            let pieces = match node.body {
                Body::Shape => node.head.names(values).and_then(|env| node.head.build(&env)),
                Body::Composite(_) => Err(Error(format!("{} is not a shape", node.key()))),
            };
            Arc::new(Built { pieces, triangles: OnceLock::new() })
        });
        let mut c = lock();
        let now = c.clock;
        for (&i, b) in todo.iter().zip(made) {
            c.builds.insert((items[i].0.id, items[i].1.to_vec()), (b, now));
        }
        for (i, f) in found.iter_mut().enumerate() {
            if f.is_none() {
                *f = c.builds.get(&(items[i].0.id, items[i].1.to_vec())).map(|b| b.0.clone());
            }
        }
        trim(&mut c.builds);
    }
    found.into_iter().map(|f| f.expect("every item built")).collect()
}

/// The instances' builds, in order.
pub fn instances(instances: &[Instance]) -> Vec<Arc<Built>> {
    let items: Vec<(&Node, &[(String, String)])> = instances.iter().map(|i| (&*i.node, i.values.as_slice())).collect();
    builds(&items)
}

/// The indexes of `built`'s pieces `take` names (all of them if none), or
/// why not: a name not in the compound.
pub fn taken(pieces: &[Piece], take: Option<&[String]>) -> Result<Vec<usize>, Error> {
    let Some(take) = take else { return Ok((0..pieces.len()).collect()) };
    let out: Vec<usize> =
        (0..pieces.len()).filter(|&i| pieces[i].name.as_ref().is_some_and(|n| take.contains(n))).collect();
    if out.len() != take.len() {
        return Err(Error(format!("pieces {take:?}, not all in its compound")));
    }
    Ok(out)
}

fn place(a: &Affine, v: V3) -> V3 {
    let [x, y, z] = a.apply([v.x, v.y, v.z]);
    V3 { x, y, z }
}

/// `instance`'s pieces (those it takes, or with `printed` those it prints
/// as) placed by `at` (its own place, or another), each named `name:piece`.
pub fn meshes_of(instance: &Instance, built: &Built, at: &Affine, printed: bool) -> Result<Vec<Mesh>, Error> {
    let named = |e: Error| Error(format!("{}: {}", instance.name, e.0));
    let pieces = built.pieces.as_ref().map_err(|e| named(e.clone()))?;
    let take =
        if printed { instance.prints.as_deref().or(instance.pieces.as_deref()) } else { instance.pieces.as_deref() };
    let which = taken(pieces, take).map_err(named)?;
    let tris = built.triangles();
    let flip = at.mirrored();
    Ok(which
        .into_iter()
        .map(|i| {
            let name = match pieces[i].name.as_deref() {
                Some(p) if !instance.name.is_empty() => format!("{}:{p}", instance.name),
                Some(p) => p.to_string(),
                None => instance.name.clone(),
            };
            let colour = instance.colour.or_else(|| instance.node.head.colour(pieces[i].name.as_deref()));
            let triangles = tris[i]
                .iter()
                .map(|t| {
                    let [a, b, c] = t.map(|v| place(at, v));
                    // A mirror turns the surface inside out: keep it facing out.
                    if flip { [a, c, b] } else { [a, b, c] }
                })
                .collect();
            Mesh { name, colour, triangles }
        })
        .collect())
}

impl Node {
    /// Its shapes at `values`, built and placed, those hidden left out; an
    /// error if a check fails. `printed`: only parts on the print list.
    pub fn meshes(&self, values: &[(String, String)], printed: bool) -> Result<Vec<Mesh>, Error> {
        let e = self.expand(values)?;
        if !e.failed.is_empty() {
            return Err(Error(format!("{} fails its checks: {}", self.key(), e.failed.join("; "))));
        }
        let shown: Vec<Instance> = e.instances.into_iter().filter(|i| !i.hidden && (!printed || i.print)).collect();
        let built = instances(&shown);
        let mut out = vec![];
        for (i, b) in shown.iter().zip(&built) {
            out.extend(meshes_of(i, b, &i.place, false)?);
        }
        Ok(out)
    }

    /// What is printed, each once as it prints (in its own frame, mirrored
    /// if its part is, its `prints` pieces), with how many there are: the
    /// parts on the print list, or every part if none is on it.
    pub fn printed(&self, values: &[(String, String)]) -> Result<Vec<(Mesh, usize)>, Error> {
        let e = self.expand(values)?;
        if !e.failed.is_empty() {
            return Err(Error(format!("{} fails its checks: {}", self.key(), e.failed.join("; "))));
        }
        let any = e.instances.iter().any(|i| i.print);
        let mut kinds: Vec<(&Instance, usize)> = vec![];
        for i in e.instances.iter().filter(|i| !i.hidden && (i.print || !any)) {
            match kinds.iter_mut().find(|(k, _)| k.part == i.part && k.values == i.values) {
                Some(k) => k.1 += 1,
                None => kinds.push((i, 1)),
            }
        }
        let one: Vec<Instance> = kinds.iter().map(|(i, _)| Instance { name: i.part.clone(), ..(*i).clone() }).collect();
        let built = instances(&one);
        let mut out = vec![];
        for ((i, b), (_, n)) in one.iter().zip(&built).zip(&kinds) {
            // In its own frame: only its part's mirror kept.
            let own = i.mirror.map_or(Affine::IDENTITY, Affine::mirror);
            out.extend(meshes_of(i, b, &own, true)?.into_iter().map(|m| (m, *n)));
        }
        Ok(out)
    }
}
