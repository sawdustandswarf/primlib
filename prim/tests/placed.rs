//! G4: a recipe as placed pieces (`Recipe::tree`), held to the meshes
//! `Document::meshes` places: the same pieces in the same order, and at
//! points through each, inside and outside the same.

use primlib_prim::composite::record_composite;
use primlib_prim::csg::{Solid, V3, v3};
use primlib_prim::{Document, assemblies, dumps, recipes};

/// Whether the closed `triangles` hold `p`: crossings of a ray from it,
/// odd or even (the ray skew to every axis, as in tests/tree.rs).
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

/// `n` points spread through `lo`..`hi` (grown a little), the same each run.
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

fn bounds(triangles: &[[V3; 3]]) -> Option<(V3, V3)> {
    let mut it = triangles.iter().flatten();
    let first = *it.next()?;
    Some(it.fold((first, first), |(lo, hi), v| {
        (v3(lo.x.min(v.x), lo.y.min(v.y), lo.z.min(v.z)), v3(hi.x.max(v.x), hi.y.max(v.y), hi.z.max(v.z)))
    }))
}

#[test]
fn every_recipe_as_placed_trees_holds_what_it_meshes() {
    let mut report = vec![];
    for c in recipes::available().into_iter().chain(assemblies::available()) {
        let doc = Document::parse(&dumps(&record_composite(c).unwrap()).unwrap()).unwrap();
        let key = doc.key().to_string();
        let Document::Recipe(r) = &doc else { panic!("{key}: not a recipe") };
        let env = doc.names(&[]).unwrap();
        let meshes = doc.meshes(&env, false).unwrap();
        let placed = r.tree(&env).unwrap();
        let names: Vec<String> = placed
            .pieces
            .iter()
            .map(|p| match &p.piece {
                Some(k) => format!("{}:{k}", p.name),
                None => p.name.clone(),
            })
            .collect();
        let mesh_names: Vec<&str> = meshes.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, mesh_names, "{key}: the pieces");
        let shapes: Vec<Vec<Vec<[V3; 3]>>> =
            placed.trees.iter().map(|t| t.shapes.iter().map(|s: &Solid| s.triangles().collect()).collect()).collect();
        let (mut wrong, mut total) = (0, 0);
        for (p, m) in placed.pieces.iter().zip(&meshes) {
            assert_eq!(p.colour, m.colour, "{key} {}: the colour", m.name);
            let Some((lo, hi)) = bounds(&m.triangles) else { continue };
            let back = p.place.inverse().expect("a placement turns back");
            let tree = &placed.trees[p.tree];
            let leaf_inside = |s: usize, q: V3| inside(&shapes[p.tree][s], q);
            for q in points(lo, hi, 120) {
                total += 1;
                if inside(&m.triangles, q) != tree.pieces[p.index].csg.contains(back.apply(q), &leaf_inside) {
                    wrong += 1;
                }
            }
        }
        let leaves: usize = placed.pieces.iter().map(|p| placed.trees[p.tree].pieces[p.index].csg.leaves().len()).sum();
        report.push(format!(
            "{key}: {} pieces from {} trees, {leaves} leaves, {wrong} of {total} points differ",
            placed.pieces.len(),
            placed.trees.len()
        ));
        assert_eq!(wrong, 0, "{key}: {wrong} of {total} points differ");
    }
    eprintln!("{}", report.join("\n"));
    assert!(report.len() >= 7, "{report:?}");
}

#[test]
fn trees_reused_as_values_change_are_as_made_afresh() {
    let c = assemblies::get("hybrid_case").unwrap();
    let doc = Document::parse(&dumps(&record_composite(c).unwrap()).unwrap()).unwrap();
    let Document::Recipe(r) = &doc else { panic!("not a recipe") };
    let before = r.tree(&doc.names(&[]).unwrap()).unwrap();
    let env = doc.names(&[("length".to_string(), "400".to_string())]).unwrap();
    let (reused, kept) = r.tree_reusing(&env, &before).unwrap();
    assert_eq!(reused, r.tree(&env).unwrap(), "the same as made afresh");
    let n = kept.iter().filter(|k| k.is_some()).count();
    assert!(n > 0 && n < kept.len(), "some kept, some made: {n} of {}", kept.len());
    eprintln!("length 400: {n} of {} trees kept", kept.len());
    // Nothing changed: every tree kept.
    let (same, kept) = r.tree_reusing(&env, &reused).unwrap();
    assert!(kept.iter().all(Option::is_some) && same == reused);
}
