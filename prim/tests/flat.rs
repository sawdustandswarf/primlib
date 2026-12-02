//! A recipe or assembly brought to primitives (`flat::flatten`) places the
//! same pieces as the library's definition: the same primitives at the same
//! values, coloured the same, at the same places, named the same; for every
//! recipe and assembly at its defaults, and the hybrid case at others.

use primlib_prim::compact::{dumps_part, recipe as recipe_file};
use primlib_prim::composite::record_composite;
use primlib_prim::flat::flatten;
use primlib_prim::json::Value as Json;
use primlib_prim::recipe::Recipe;
use primlib_prim::{Document, assemblies, dumps, recipes};

fn recipe(doc: &Json) -> Recipe {
    match Document::parse(&dumps(doc).unwrap()).unwrap() {
        Document::Recipe(r) => r,
        Document::Primitive(_) => panic!("a primitive"),
    }
}

/// Every placed piece: its name, primitive, values, piece, colour and place.
fn pieces(r: &Recipe, values: &[(&str, &str)]) -> Vec<String> {
    let values: Vec<(String, String)> = values.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let env = r.names(&values).unwrap();
    let t = r.tree(&env).unwrap();
    let mut out: Vec<String> = t
        .pieces
        .iter()
        .map(|p| {
            let (prim, vals) = &t.made_from[p.tree];
            // Every parameter's value, given or its default: a file may
            // write a default out, and binds those it takes last.
            let env = prim.names(vals).unwrap();
            let vals: Vec<String> = prim.params.iter().map(|q| format!("{}={:?}", q.name, env.get(&q.name))).collect();
            // To a nanometre: a joint over a nested part turns in another order.
            let r = |v: f64| format!("{:.6}", v + 0.0);
            let m: Vec<String> = p.place.m.iter().flatten().chain(&p.place.t).map(|&v| r(v)).collect();
            format!("{} {} {:?} {:?} {:?} {}", p.name, prim.primitive, vals, p.piece, p.colour, m.join(","))
        })
        .collect();
    out.sort();
    out
}

fn same(key: &str, full: &Json, values: &[(&str, &str)]) {
    let flat = flatten(full).unwrap_or_else(|e| panic!("{key}: {e}"));
    let uses = flat.get("uses").and_then(Json::as_object).unwrap();
    assert!(uses.iter().all(|(_, d)| d.get("kind").is_none()), "{key}: a recipe or assembly left in uses");
    let names: Vec<&str> = flat
        .get("derived")
        .and_then(Json::as_array)
        .unwrap()
        .iter()
        .chain(flat.get("params").and_then(Json::as_array).unwrap())
        .map(|n| n.get("name").and_then(Json::as_str).unwrap())
        .collect();
    for (i, n) in names.iter().enumerate() {
        assert!(!names[..i].contains(n), "{key}: {n} twice");
    }
    let a = pieces(&recipe(full), values);
    // The file `primlib export --recipe` writes, tidied, read back.
    let file = recipe_file(full).unwrap_or_else(|e| panic!("{key}: {e}"));
    let text = dumps_part(&file, full).unwrap();
    let read = match Document::parse(&text).unwrap_or_else(|e| panic!("{key}: {e}\n{text}")) {
        Document::Recipe(r) => r,
        Document::Primitive(_) => panic!("{key}: a primitive"),
    };
    for b in [pieces(&recipe(&flat), values), pieces(&read, values)] {
        assert_eq!(a.len(), b.len(), "{key} at {values:?}");
        for (x, y) in a.iter().zip(&b) {
            assert_eq!(x, y, "{key} at {values:?}");
        }
    }
}

#[test]
fn every_recipe_and_assembly_places_the_same() {
    for c in recipes::available().into_iter().chain(assemblies::available()) {
        same(c.key(), &record_composite(c).unwrap(), &[]);
    }
}

#[test]
fn the_hybrid_case_at_other_values() {
    let full = record_composite(assemblies::get("hybrid_case").unwrap()).unwrap();
    for values in [
        &[("length", "500"), ("width", "300"), ("open_angle", "70"), ("latch_spacing", "150")][..],
        &[("key_x", "'SMLF"), ("key_hinge", "'TSFT"), ("split_height", "90")],
        &[("rail_on", "0"), ("width", "150")],
    ] {
        same("hybrid_case", &full, values);
    }
}
