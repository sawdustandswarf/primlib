//! A document as meshes, placed, and written out for a slicer: binary STL
//! (one surface, everything in it) or 3MF (an object per piece, named and
//! coloured).
//!
//! A primitive is its pieces (one solid, or a compound's named parts). A
//! recipe or assembly is laid out (`Recipe::layout`), and each placed part
//! is its primitive built at the part's values, only the pieces it takes,
//! mirrored across its origin, turned, then moved.

use std::collections::HashMap;
use std::fmt::Write as _;

use crate::build::Piece;
use crate::csg::{EPSILON, Solid, V3};
use crate::expr::Env;
use crate::hash::FastMap;
use crate::par;
use crate::recipe::{IDENTITY, Leaf, Rotation, apply, build_leaves, mirror};
use crate::{Document, Error, Prim};

/// A placed piece: its name (`edge_2F`, or a compound piece's
/// `Latch_Left_knob:knob`), its colour if it has one, and its triangles,
/// each anticlockwise seen from outside.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    pub name: String,
    pub colour: Option<[f64; 3]>,
    pub triangles: Vec<[V3; 3]>,
}

impl Document {
    /// Its key (`hinge`, `hybrid_case`).
    pub fn key(&self) -> &str {
        match self {
            Document::Primitive(p) => &p.primitive,
            Document::Recipe(r) => &r.head.primitive,
        }
    }

    /// Every name at `values` over the file's own, over the defaults.
    pub fn names(&self, values: &[(String, String)]) -> Result<Env, Error> {
        match self {
            Document::Primitive(p) => p.names(values),
            Document::Recipe(r) => r.names(values),
        }
    }

    /// The messages of the checks that fail at `env` (a recipe's parts' too).
    pub fn failed_checks(&self, env: &Env) -> Result<Vec<String>, Error> {
        match self {
            Document::Primitive(p) => Ok(p.failed_checks(env)?.into_iter().map(String::from).collect()),
            Document::Recipe(r) => r.failed_checks(env),
        }
    }

    /// What is printed, each as it is printed: a primitive's pieces, or a
    /// recipe's parts on the print list (all its parts, if none are on it),
    /// each once in its own frame (mirrored, not placed) as it prints (its
    /// `prints`), with how many of it there are.
    pub fn printed(&self, env: &Env) -> Result<Vec<(Mesh, usize)>, Error> {
        let Document::Recipe(r) = self else {
            return Ok(self.meshes(env, false)?.into_iter().map(|m| (m, 1)).collect());
        };
        let placed = r.layout(env)?;
        let mut out = vec![];
        let leaves = r.leaves(env)?;
        let any = leaves.iter().any(|l| l.print);
        let counted: Vec<(&Leaf, usize)> = leaves
            .iter()
            .filter(|l| l.print || !any)
            .map(|l| (l, placed.iter().filter(|p| p.part == l.path).count()))
            .filter(|(_, n)| *n > 0)
            .collect();
        // Each as it prints: the pieces it prints as, if not those it takes.
        let as_printed: Vec<Leaf> =
            counted.iter().map(|(l, _)| Leaf { pieces: l.prints.or(l.pieces), ..(*l).clone() }).collect();
        let chosen: Vec<&Leaf> = as_printed.iter().collect();
        let made = leaf_meshes(&chosen, true)?;
        for ((_, count), ms) in counted.iter().zip(made) {
            out.extend(ms.into_iter().map(|m| (m, *count)));
        }
        Ok(out)
    }

    /// Its pieces at `env`, placed. `printed`: a recipe's parts on the print
    /// list only.
    pub fn meshes(&self, env: &Env, printed: bool) -> Result<Vec<Mesh>, Error> {
        match self {
            Document::Primitive(p) => pieces(p, env, None, self.key(), None, None, IDENTITY, [0.0; 3]),
            Document::Recipe(r) => {
                let leaves = r.leaves(env)?;
                let layout = r.layout(env)?;
                // The leaves placed (printed ones only, if asked), each once.
                let mut used: Vec<&Leaf> = vec![];
                for placed in &layout {
                    let leaf = leaves
                        .iter()
                        .find(|l| l.path == placed.part)
                        .ok_or_else(|| Error(format!("{}: no part {}", placed.name, placed.part)))?;
                    if (!printed || leaf.print) && !used.iter().any(|u| u.path == leaf.path) {
                        used.push(leaf);
                    }
                }
                let built: HashMap<&str, Vec<Mesh>> =
                    used.iter().map(|l| l.path.as_str()).zip(leaf_meshes(&used, false)?).collect();
                let mut out = vec![];
                for placed in layout {
                    let Some(made) = built.get(placed.part.as_str()) else { continue };
                    for m in made {
                        let name =
                            if m.name.is_empty() { placed.name.clone() } else { format!("{}:{}", placed.name, m.name) };
                        let triangles =
                            m.triangles.iter().map(|t| t.map(|v| place(&placed.rotation, placed.at, v))).collect();
                        out.push(Mesh { name, colour: m.colour, triangles });
                    }
                }
                Ok(out)
            }
        }
    }
}

fn place(rotation: &Rotation, at: [f64; 3], v: V3) -> V3 {
    let [x, y, z] = apply(rotation, [v.x, v.y, v.z]);
    V3 { x: x + at[0], y: y + at[1], z: z + at[2] }
}

/// `prim`'s pieces at `env` (only `take`'s, if given), each named
/// `name:piece` (or `name` alone), mirrored then placed.
#[allow(clippy::too_many_arguments)]
fn pieces(
    prim: &Prim,
    env: &Env,
    take: Option<&[String]>,
    name: &str,
    colour: Option<[f64; 3]>,
    mirrored: Option<usize>,
    rotation: Rotation,
    at: [f64; 3],
) -> Result<Vec<Mesh>, Error> {
    let mut built = prim.build(env)?;
    built.retain(|p| take.is_none_or(|t| t.iter().any(|n| Some(n) == p.name.as_ref())));
    Ok(meshed(built, name, colour, mirrored, rotation, at))
}

/// Each leaf's pieces as meshes, mirrored, not placed: built by
/// `build_leaves`, meshed in parallel. `named`: each named by its leaf's
/// path (`path:piece`), else by its piece alone.
fn leaf_meshes(leaves: &[&Leaf], named: bool) -> Result<Vec<Vec<Mesh>>, Error> {
    let built = build_leaves(leaves);
    let jobs: Vec<(&Leaf, &Result<Vec<Piece>, Error>)> = leaves.iter().copied().zip(&built).collect();
    par::map(&jobs, |(leaf, pieces)| {
        let pieces = (*pieces).clone()?;
        Ok(meshed(pieces, if named { &leaf.path } else { "" }, leaf.colour, leaf.mirror, IDENTITY, [0.0; 3]))
    })
    .into_iter()
    .collect()
}

/// Pieces as meshes, each named `name:piece` (or `name` alone), mirrored
/// then placed.
fn meshed(
    built: Vec<Piece>,
    name: &str,
    colour: Option<[f64; 3]>,
    mirrored: Option<usize>,
    rotation: Rotation,
    at: [f64; 3],
) -> Vec<Mesh> {
    let m = mirrored.map_or(IDENTITY, mirror);
    let mut out = vec![];
    for piece in built {
        let piece_name = piece.name.as_deref().unwrap_or("");
        let triangles = watertight(&piece.solid)
            .into_iter()
            .map(|t| {
                let [a, b, c] = t.map(|v| place(&rotation, at, place(&m, [0.0; 3], v)));
                // A mirror turns the surface inside out: keep it facing out.
                if mirrored.is_some() { [a, c, b] } else { [a, b, c] }
            })
            .collect();
        let name = match (name, piece_name) {
            (n, "") => n.to_string(),
            ("", p) => p.to_string(),
            (n, p) => format!("{n}:{p}"),
        };
        out.push(Mesh { name, colour, triangles });
    }
    out
}

/// `solid`'s triangles, closed: each edge one triangle's one way and
/// another's the other. The CSG leaves T-junctions (a vertex of one face
/// partway along an edge of the next), which a slicer would flag as holes:
/// vertices within `EPSILON` are welded, each such vertex is put into the
/// edge it lies on, and a polygon that gained one is fanned from its centre
/// (a convex polygon's centre sees every edge, however many points are on
/// it, without a triangle of no area).
pub fn watertight(solid: &Solid) -> Vec<[V3; 3]> {
    watertight_faces(solid).into_iter().map(|(t, _)| t).collect()
}

/// `watertight`'s triangles, each with the outward normal of the face it
/// came from: exact where a thin triangle's own would not be.
pub fn watertight_faces(solid: &Solid) -> Vec<([V3; 3], V3)> {
    let mut verts: Vec<V3> = vec![];
    let mut cells: FastMap<[i64; 3], Vec<usize>> = FastMap::default();
    let size = 4.0 * EPSILON;
    let mut weld = |v: V3| -> usize {
        let at = [v.x, v.y, v.z].map(|c| c / size);
        let [i, j, k] = at.map(|c| c.floor() as i64);
        // A vertex within EPSILON is in a neighbouring cell only if this one
        // lies within EPSILON of that side.
        let reach = |c: f64| {
            let f = c - c.floor();
            (if f * size <= EPSILON { -1 } else { 0 })..=(if (1.0 - f) * size <= EPSILON { 1 } else { 0 })
        };
        for di in reach(at[0]) {
            for dj in reach(at[1]) {
                for dk in reach(at[2]) {
                    if let Some(ids) = cells.get(&[i + di, j + dj, k + dk])
                        && let Some(&id) = ids.iter().find(|&&id| (verts[id] - v).len() <= EPSILON)
                    {
                        return id;
                    }
                }
            }
        }
        verts.push(v);
        cells.entry([i, j, k]).or_default().push(verts.len() - 1);
        verts.len() - 1
    };
    let mut polys: Vec<Vec<usize>> = vec![];
    let mut normals: Vec<V3> = vec![];
    for p in &solid.polys {
        let mut ids: Vec<usize> = p.verts.iter().map(|&v| weld(v)).collect();
        ids.dedup();
        while ids.len() > 1 && ids.first() == ids.last() {
            ids.pop();
        }
        if ids.len() >= 3 {
            polys.push(ids);
            normals.push(p.plane.n);
        }
    }
    let edges = |polys: &[Vec<usize>]| {
        let mut count: FastMap<(usize, usize), i32> = FastMap::default();
        for p in polys {
            for k in 0..p.len() {
                *count.entry((p[k], p[(k + 1) % p.len()])).or_default() += 1;
            }
        }
        count
    };
    let count = edges(&polys);
    let lone = |a: usize, b: usize| count.get(&(b, a)).copied().unwrap_or(0) != count[&(a, b)];
    // Only an unpaired edge's ends can lie on another unpaired edge.
    let mut ends: Vec<usize> = count.keys().filter(|&&(a, b)| lone(a, b)).flat_map(|&(a, b)| [a, b]).collect();
    ends.sort_unstable();
    ends.dedup();
    // By x, so an edge looks only at the ends within its run along x.
    ends.sort_by(|&p, &q| verts[p].x.total_cmp(&verts[q].x));
    let xs: Vec<f64> = ends.iter().map(|&r| verts[r].x).collect();
    let mut grown = vec![false; polys.len()];
    for (p, poly) in polys.iter_mut().enumerate() {
        let mut out = Vec::with_capacity(poly.len());
        for k in 0..poly.len() {
            let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
            out.push(a);
            if !lone(a, b) {
                continue;
            }
            let (va, d) = (verts[a], verts[b] - verts[a]);
            let len2 = d.dot(d);
            let (x0, x1) = (va.x.min(verts[b].x) - EPSILON, va.x.max(verts[b].x) + EPSILON);
            let (lo, hi) = (xs.partition_point(|&x| x < x0), xs.partition_point(|&x| x <= x1));
            let mut on: Vec<(f64, usize)> = ends[lo..hi]
                .iter()
                .filter(|&&r| r != a && r != b)
                .filter_map(|&r| {
                    let w = verts[r] - va;
                    let t = w.dot(d) / len2;
                    let off = w - d * t;
                    (t > 0.0 && t < 1.0 && off.dot(off) <= EPSILON * EPSILON && t * t * len2 > EPSILON * EPSILON)
                        .then_some((t, r))
                })
                .collect();
            if !on.is_empty() {
                on.sort_by(|x, y| x.0.total_cmp(&y.0));
                out.extend(on.into_iter().map(|(_, r)| r));
                grown[p] = true;
            }
        }
        *poly = out;
    }
    let mut out = vec![];
    for ((poly, grown), n) in polys.iter().zip(grown).zip(normals) {
        let v: Vec<V3> = poly.iter().map(|&i| verts[i]).collect();
        if grown {
            let c = v.iter().fold(V3 { x: 0.0, y: 0.0, z: 0.0 }, |s, &p| s + p) * (1.0 / v.len() as f64);
            out.extend((0..v.len()).map(|k| ([c, v[k], v[(k + 1) % v.len()]], n)));
        } else {
            out.extend(v[1..].windows(2).map(|w| ([v[0], w[0], w[1]], n)));
        }
    }
    out
}

/// Binary STL: every mesh in one surface.
pub fn stl(meshes: &[Mesh]) -> Vec<u8> {
    let count: usize = meshes.iter().map(|m| m.triangles.len()).sum();
    let mut out = Vec::with_capacity(84 + 50 * count);
    let mut header = b"primlib".to_vec();
    header.resize(80, b' ');
    out.extend(header);
    out.extend((count as u32).to_le_bytes());
    for t in meshes.iter().flat_map(|m| &m.triangles) {
        let n = (t[1] - t[0]).cross(t[2] - t[0]).unit();
        for v in std::iter::once(n).chain(t.iter().copied()) {
            for c in [v.x, v.y, v.z] {
                out.extend((c as f32).to_le_bytes());
            }
        }
        out.extend([0, 0]);
    }
    out
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The 3MF model's XML: an object per mesh (vertices shared), named, its
/// colour a base material, each on the build plate where it was placed.
pub fn model_xml(meshes: &[Mesh]) -> String {
    let mut colours: Vec<[u8; 3]> = vec![];
    let hex = |c: [f64; 3]| c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    for c in meshes.iter().filter_map(|m| m.colour).map(hex) {
        if !colours.contains(&c) {
            colours.push(c);
        }
    }
    let mut x = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<model unit=\"millimeter\" xml:lang=\"en-US\" \
         xmlns=\"http://schemas.microsoft.com/3dmanufacturing/core/2015/02\">\n <resources>\n",
    );
    if !colours.is_empty() {
        x.push_str("  <basematerials id=\"1\">\n");
        for (i, [r, g, b]) in colours.iter().enumerate() {
            x.push_str(&format!("   <base name=\"colour {i}\" displaycolor=\"#{r:02X}{g:02X}{b:02X}\"/>\n"));
        }
        x.push_str("  </basematerials>\n");
    }
    for (i, m) in meshes.iter().enumerate() {
        let id = i + 2;
        let material = match m.colour.map(hex).and_then(|c| colours.iter().position(|k| *k == c)) {
            Some(k) => format!(" pid=\"1\" pindex=\"{k}\""),
            None => String::new(),
        };
        x.push_str(&format!(
            "  <object id=\"{id}\" type=\"model\" name=\"{}\"{material}>\n   <mesh>\n    <vertices>\n",
            escape(&m.name)
        ));
        // Welded, a vertex's copies are the same to the bit.
        let mut index: HashMap<[u64; 3], usize> = HashMap::new();
        let mut tris = vec![];
        for t in &m.triangles {
            let ids = t.map(|v| {
                let n = index.len();
                *index.entry([v.x, v.y, v.z].map(f64::to_bits)).or_insert_with(|| {
                    let _ = writeln!(x, "     <vertex x=\"{:.6}\" y=\"{:.6}\" z=\"{:.6}\"/>", v.x, v.y, v.z);
                    n
                })
            });
            if ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2] {
                tris.push(ids);
            }
        }
        x.push_str("    </vertices>\n    <triangles>\n");
        for [a, b, c] in tris {
            let _ = writeln!(x, "     <triangle v1=\"{a}\" v2=\"{b}\" v3=\"{c}\"/>");
        }
        x.push_str("    </triangles>\n   </mesh>\n  </object>\n");
    }
    x.push_str(" </resources>\n <build>\n");
    for i in 0..meshes.len() {
        x.push_str(&format!("  <item objectid=\"{}\"/>\n", i + 2));
    }
    x.push_str(" </build>\n</model>\n");
    x
}

/// A 3MF file: the model in a zip, with its content types and relations.
pub fn three_mf(meshes: &[Mesh]) -> Vec<u8> {
    const TYPES: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Types \
        xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\n \
        <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\n \
        <Default Extension=\"model\" ContentType=\"application/vnd.ms-package.3dmanufacturing-3dmodel+xml\"/>\n</Types>\n";
    const RELS: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Relationships \
        xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n \
        <Relationship Target=\"/3D/3dmodel.model\" Id=\"rel0\" \
        Type=\"http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel\"/>\n</Relationships>\n";
    zip(&[
        ("[Content_Types].xml", TYPES.as_bytes()),
        ("_rels/.rels", RELS.as_bytes()),
        ("3D/3dmodel.model", model_xml(meshes).as_bytes()),
    ])
}

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, t) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *t = c;
    }
    !data.iter().fold(!0u32, |c, &b| table[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8))
}

/// A zip of `files`, stored (not compressed), dated 1980-01-01.
pub fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let (mut out, mut central) = (vec![], vec![]);
    let le16 = |v: &mut Vec<u8>, n: u16| v.extend(n.to_le_bytes());
    let le32 = |v: &mut Vec<u8>, n: u32| v.extend(n.to_le_bytes());
    for (name, data) in files {
        let (offset, crc, size) = (out.len() as u32, crc32(data), data.len() as u32);
        // Version 2.0, no flags, stored, time 0, date 1980-01-01.
        let common = |v: &mut Vec<u8>| {
            for n in [20, 0, 0, 0, 0x21] {
                le16(v, n);
            }
            for n in [crc, size, size] {
                le32(v, n);
            }
            le16(v, name.len() as u16);
            le16(v, 0);
        };
        le32(&mut out, 0x0403_4B50);
        common(&mut out);
        out.extend(name.as_bytes());
        out.extend(*data);
        le32(&mut central, 0x0201_4B50);
        le16(&mut central, 20);
        common(&mut central);
        for n in [0, 0, 0] {
            le16(&mut central, n); // comment, disk, internal attributes
        }
        le32(&mut central, 0);
        le32(&mut central, offset);
        central.extend(name.as_bytes());
    }
    let (at, size, n) = (out.len() as u32, central.len() as u32, files.len() as u16);
    out.extend(central);
    le32(&mut out, 0x0605_4B50);
    for v in [0, 0, n, n] {
        le16(&mut out, v);
    }
    le32(&mut out, size);
    le32(&mut out, at);
    le16(&mut out, 0);
    out
}

/// A mesh's volume (mm³): the signed volumes of its triangles to the origin.
pub fn volume(m: &Mesh) -> f64 {
    m.triangles.iter().map(|[a, b, c]| a.dot(b.cross(*c)) / 6.0).sum()
}

/// Its bounds, (min, max), or None if it has no triangles.
pub fn bounds(m: &Mesh) -> Option<(V3, V3)> {
    let mut vs = m.triangles.iter().flatten().copied();
    let first = vs.next()?;
    Some(vs.fold((first, first), |(lo, hi), v| (lo.min(v), hi.max(v))))
}

/// Closed: each edge one triangle's one way and another's the other.
pub fn closed(m: &Mesh) -> bool {
    let key = |v: V3| [v.x, v.y, v.z].map(f64::to_bits);
    let mut edges: HashMap<([u64; 3], [u64; 3]), i32> = HashMap::new();
    for t in &m.triangles {
        for k in 0..3 {
            *edges.entry((key(t[k]), key(t[(k + 1) % 3]))).or_default() += 1;
        }
    }
    edges.iter().all(|((a, b), n)| edges.get(&(*b, *a)) == Some(n))
}

/// The steepest surface facing down, off the bed (the lowest z), in degrees
/// past vertical (90: flat, facing down), and its height above the bed.
pub fn steepest_overhang(m: &Mesh) -> (f64, f64) {
    let Some((lo, _)) = bounds(m) else { return (0.0, 0.0) };
    let mut worst = (0.0, 0.0);
    for [a, b, c] in &m.triangles {
        let n = (*b - *a).cross(*c - *a);
        if n.len() == 0.0 {
            continue;
        }
        let n = n.unit();
        let high = a.z.max(b.z).max(c.z) - lo.z;
        if n.z >= -1e-6 || high < 1e-6 {
            continue; // facing up or sideways, or on the bed
        }
        let angle = (-n.z).min(1.0).asin().to_degrees();
        if angle > worst.0 + 1e-9 {
            worst = (angle, (a.z + b.z + c.z) / 3.0 - lo.z);
        }
    }
    worst
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_of_a_known_string() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }
}
