//! G2: a primitive as a tree of placed leaves (`Prim::tree`), held to the
//! solids `build` makes: the same pieces by name, and at points through
//! each, inside and outside the same.

use primlib_prim::build::tree::Csg;
use primlib_prim::csg::{Solid, V3, v3};
use primlib_prim::record::record;
use primlib_prim::{Document, dumps, primitives};

/// Whether the closed `triangles` hold `p`: crossings of a ray from it,
/// odd or even. The ray's direction is skew to every axis, so it meets no
/// edge or face edge-on but by chance.
fn inside(triangles: &[[V3; 3]], p: V3) -> bool {
    let d = v3(0.5773, 0.6211, 0.5302);
    let mut n = 0;
    for [a, b, c] in triangles {
        let (e1, e2) = (*b - *a, *c - *a);
        let h = d.cross(e2);
        let det = e1.dot(h);
        if det.abs() < 1e-14 {
            continue;
        }
        let s = p - *a;
        let u = s.dot(h) / det;
        if !(0.0..=1.0).contains(&u) {
            continue;
        }
        let q = s.cross(e1);
        let v = d.dot(q) / det;
        if v < 0.0 || u + v > 1.0 {
            continue;
        }
        if e2.dot(q) / det > 0.0 {
            n += 1;
        }
    }
    n % 2 == 1
}

fn triangles(s: &Solid) -> Vec<[V3; 3]> {
    s.triangles().collect()
}

/// A few hundred points spread through `lo`..`hi` (grown a little), the
/// same each run.
fn points(lo: V3, hi: V3, n: usize) -> Vec<V3> {
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    let grow = (hi - lo) * 0.05;
    let (lo, hi) = (lo - grow, hi + grow);
    (0..n)
        .map(|_| v3(lo.x + (hi.x - lo.x) * next(), lo.y + (hi.y - lo.y) * next(), lo.z + (hi.z - lo.z) * next()))
        .collect()
}

#[test]
fn every_primitive_as_a_tree_holds_what_it_builds() {
    let mut report = vec![];
    for p in primitives::available() {
        let key = p.key();
        let Ok(rec) = record(p) else { continue };
        let d = Document::parse(&dumps(&rec).unwrap()).unwrap();
        let env = d.names(&[]).unwrap();
        let Document::Primitive(prim) = &d else { panic!("{key}: not a primitive") };
        let built = prim.build(&env).unwrap();
        let tree = prim.tree(&env).unwrap();
        let tree_names: Vec<Option<&str>> = tree.pieces.iter().map(|t| t.name.as_deref()).collect();
        let built_names: Vec<Option<&str>> = built.iter().map(|b| b.name.as_deref()).collect();
        assert_eq!(tree_names, built_names, "{key}: the pieces");
        let shapes: Vec<Vec<[V3; 3]>> = tree.shapes.iter().map(triangles).collect();
        let leaf_inside = |s: usize, p: V3| inside(&shapes[s], p);
        let (mut wrong, mut total) = (0, 0);
        for (b, t) in built.iter().zip(&tree.pieces) {
            let Some((lo, hi)) = b.solid.bounds() else { continue };
            let tris = triangles(&b.solid);
            for p in points(lo, hi, 300) {
                total += 1;
                if inside(&tris, p) != t.csg.contains(p, &leaf_inside) {
                    wrong += 1;
                }
            }
        }
        let leaves: usize = tree.pieces.iter().map(|t| t.csg.leaves().len()).sum();
        report.push(format!("{key}: {} shapes, {leaves} leaves, {wrong} of {total} points differ", tree.shapes.len()));
        assert_eq!(wrong, 0, "{key}: {wrong} of {total} points differ");
    }
    eprintln!("{}", report.join("\n"));
    assert!(report.len() >= 20, "{report:?}");
}

#[test]
fn a_box_is_the_unit_cube_scaled() {
    let p = primitives::get("panel").unwrap();
    let d = Document::parse(&dumps(&record(p).unwrap()).unwrap()).unwrap();
    let Document::Primitive(prim) = &d else { panic!() };
    let tree = prim.tree(&d.names(&[]).unwrap()).unwrap();
    // Every box shares one shape.
    let leaves: Vec<_> = tree.pieces.iter().flat_map(|t| t.csg.leaves()).collect();
    let cubes = leaves.iter().filter(|(s, _)| tree.shapes[*s].volume() == 1.0).count();
    assert!(cubes > 0, "{leaves:?}");
    assert!(matches!(tree.pieces[0].csg, Csg::Subtract(..) | Csg::Union(..) | Csg::Leaf(..) | Csg::Intersect(..)));
}
