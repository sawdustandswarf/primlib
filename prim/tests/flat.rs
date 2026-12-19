//! A recipe or assembly brought to primitives (`flat::flatten`) places the
//! same pieces as the library's definition: the same primitives at the same
//! values, coloured the same, at the same places, named the same; for every
//! recipe and assembly at its defaults, and the hybrid case at others.

use primlib_prim::compact::{dumps_part, recipe as recipe_file};
use primlib_prim::composite::record_composite;
use primlib_prim::flat::flatten;
use primlib_prim::json::{self, Value as Json};
use primlib_prim::node::library::Library;
use primlib_prim::node::{Node, upgrade::upgrade};
use primlib_prim::{assemblies, recipes};

/// A recipe or assembly document as a node.
fn node(doc: &Json) -> Node {
    let (v, _) = upgrade(doc).unwrap();
    Node::from_json(&v, &Library).unwrap()
}

/// Every placed shape (laid out by `Node::expand`): its name, primitive,
/// values, pieces, colour and place.
fn pieces(n: &Node, values: &[(&str, &str)]) -> Vec<String> {
    let values: Vec<(String, String)> = values.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let e = n.expand(&values).unwrap();
    let mut out: Vec<String> = e
        .instances
        .iter()
        .map(|i| {
            // Every parameter's value, given or its default: a file may
            // write a default out, and binds those it takes last.
            let env = i.node.head.names(&i.values).unwrap();
            let vals: Vec<String> =
                i.node.head.params.iter().map(|q| format!("{}={:?}", q.name, env.get(&q.name))).collect();
            // To a nanometre: a joint over a nested part turns in another order.
            let r = |v: f64| format!("{:.6}", v + 0.0);
            let m: Vec<String> = i.place.m.iter().flatten().chain(&i.place.t).map(|&v| r(v)).collect();
            format!("{} {} {:?} {:?} {:?} {}", i.name, i.node.key(), vals, i.pieces, i.colour, m.join(","))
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
    let a = pieces(&node(full), values);
    // The file `primlib export --recipe` writes, tidied, read back.
    let file = recipe_file(full).unwrap_or_else(|e| panic!("{key}: {e}"));
    let text = dumps_part(&file, full).unwrap();
    let read = node(&json::parse(&text).unwrap_or_else(|e| panic!("{key}: {e}\n{text}")));
    for b in [pieces(&node(&flat), values), pieces(&read, values)] {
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
