use std::path::Path;

use super::expand::turn;
use super::library::{self, Files};
use super::*;
use crate::recipe::{Recipe, mirror};
use crate::{Document, json};

/// The library's old reading of `key` (recipe or assembly), from its own
/// record.
fn old(key: &str) -> Recipe {
    let doc = match crate::composite::document(key) {
        Some(crate::composite::Document::Composite(c)) => crate::composite::record_composite(c).unwrap(),
        _ => panic!("{key} is not a composite"),
    };
    match Document::parse(&crate::dumps(&doc).unwrap()).unwrap() {
        Document::Recipe(r) => r,
        Document::Primitive(_) => unreachable!(),
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// The old layout and the new expansion place the same shapes the same
/// way: name, part, values, colour, pieces, print, and transform (mirror
/// included).
fn same_as_old(key: &str, values: &[(&str, &str)]) {
    let values: Vec<(String, String)> = values.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let r = old(key);
    let env = r.names(&values).unwrap();
    assert!(r.failed_checks(&env).unwrap().is_empty(), "{key} {values:?}: old checks fail");
    let layout = r.layout(&env).unwrap();
    let leaves = r.leaves(&env).unwrap();
    let node = library::get(key).unwrap();
    let e = node.expand(&values).unwrap();
    assert!(e.failed.is_empty(), "{key} {values:?}: {:?}", e.failed);
    assert_eq!(e.instances.len(), layout.len(), "{key} {values:?}: how many placed");
    for (p, i) in layout.iter().zip(&e.instances) {
        let what = format!("{key} {values:?}: {}", p.name);
        let leaf = leaves.iter().find(|l| l.path == p.part).unwrap();
        assert_eq!((&i.name, &i.part), (&p.name, &p.part), "{what}");
        assert_eq!(i.values, super::expand::settled(&i.node, leaf.values.clone()), "{what}: values");
        assert_eq!(i.colour, leaf.colour, "{what}: colour");
        assert_eq!(i.pieces.as_deref(), leaf.pieces, "{what}: pieces");
        assert_eq!(i.prints.as_deref(), leaf.prints, "{what}: prints");
        assert_eq!(i.print, leaf.print, "{what}: print");
        assert_eq!(i.mirror, leaf.mirror, "{what}: mirror");
        let m = leaf.mirror.map_or(p.rotation, |a| {
            let mm = mirror(a);
            let mut out = [[0.0; 3]; 3];
            for (r, row) in out.iter_mut().enumerate() {
                for (c, v) in row.iter_mut().enumerate() {
                    *v = (0..3).map(|k| p.rotation[r][k] * mm[k][c]).sum();
                }
            }
            out
        });
        for r in 0..3 {
            assert!(near(i.place.t[r], p.at[r]), "{what}: at {:?} not {:?}", i.place.t, p.at);
            for c in 0..3 {
                assert!(near(i.place.m[r][c], m[r][c]), "{what}: turned {:?} not {m:?}", i.place.m);
            }
        }
    }
}

#[test]
fn every_composite_lays_out_as_before() {
    for e in library::entries().into_iter().filter(|e| e.composite) {
        same_as_old(e.key, &[]);
    }
}

#[test]
fn the_case_lays_out_as_before_at_other_values() {
    for values in [
        &[("open_angle", "70"), ("key_x", "'SMSFSMS"), ("key_hinge", "'TSMSFSMST")][..],
        &[("length", "330"), ("width", "225"), ("height", "175"), ("split_height", "130")],
        &[("rail_on", "0"), ("mount_on", "0"), ("strap_on", "0")],
        &[("width", "140"), ("key_y", "'SFS"), ("key_rail", "'SFS")],
    ] {
        same_as_old("hybrid_case", values);
    }
}

#[test]
fn checks_fail_as_before() {
    let values = vec![("split_height".to_string(), "170".to_string())];
    let r = old("hybrid_case");
    let before = r.failed_checks(&r.names(&values).unwrap()).unwrap();
    assert!(!before.is_empty());
    let after = library::get("hybrid_case").unwrap().expand(&values).unwrap().failed;
    assert_eq!(after, before);
}

#[test]
fn every_library_node_reads_back_from_its_text() {
    for e in library::entries() {
        let node = library::get(e.key).unwrap();
        let again = library::parse(&node.to_text(), Path::new(".")).unwrap();
        assert_eq!(again, *node, "{}", e.key);
    }
}

#[test]
fn a_shape_builds_as_its_primitive_does() {
    let node = library::get("hinge").unwrap();
    let prim = match Document::parse(
        &crate::dumps(&crate::record::record(crate::primitives::get("hinge").unwrap()).unwrap()).unwrap(),
    )
    .unwrap()
    {
        Document::Primitive(p) => p,
        Document::Recipe(_) => unreachable!(),
    };
    let new = node.meshes(&[], false).unwrap();
    let old = Document::Primitive(prim.clone()).meshes(&prim.names(&[]).unwrap(), false).unwrap();
    assert_eq!(new.len(), old.len());
    for (a, b) in new.iter().zip(&old) {
        assert_eq!(a.name, b.name);
        assert_eq!(a.triangles.len(), b.triangles.len());
    }
}

#[test]
fn the_case_meshes_as_before() {
    let node = library::get("hinged_lid").unwrap();
    let r = old("hinged_lid");
    let before = Document::Recipe(r.clone()).meshes(&r.names(&[]).unwrap(), false).unwrap();
    let after = node.meshes(&[], false).unwrap();
    assert_eq!(
        after.iter().map(|m| (&m.name, m.triangles.len())).collect::<Vec<_>>(),
        before.iter().map(|m| (&m.name, m.triangles.len())).collect::<Vec<_>>()
    );
    let p_before = Document::Recipe(r.clone()).printed(&r.names(&[]).unwrap()).unwrap();
    let p_after = node.printed(&[]).unwrap();
    assert_eq!(
        p_after.iter().map(|(m, n)| (&m.name, m.triangles.len(), *n)).collect::<Vec<_>>(),
        p_before.iter().map(|(m, n)| (&m.name, m.triangles.len(), *n)).collect::<Vec<_>>()
    );
}

#[test]
fn a_value_that_only_moves_builds_nothing_new() {
    let node = library::get("hinged_lid").unwrap();
    let at = |angle: &str| node.expand(&[("open_angle".into(), angle.into())]).unwrap().instances;
    let (shut, open) = (at("0"), at("80"));
    assert_eq!(shut.len(), open.len());
    // The same shapes at the same values: the build cache hands back the same.
    let a = build::instances(&shut);
    let b = build::instances(&open);
    assert!(a.iter().zip(&b).all(|(x, y)| std::sync::Arc::ptr_eq(x, y)));
    assert!(shut.iter().zip(&open).any(|(x, y)| x.place != y.place), "the lid moved");
}

#[test]
fn the_same_object_however_its_values_are_written_is_built_once() {
    // Four pins: the default left out, the default given, as 12.0, and as a formula.
    let c = r#"{"format": "primlib.node", "version": "0.3", "params": [{"name": "h", "default": "6"}],
        "parts": [{"name": "a", "node": "pin"}, {"name": "b", "node": "pin", "values": {"height": "10"}},
                  {"name": "c", "node": "pin", "values": {"height": "10.0"}},
                  {"name": "d", "node": "pin", "values": {"height": "h + 4"}},
                  {"name": "e", "node": "pin", "values": {"height": "13"}}],
        "children": [{"name": "a", "part": "a"}, {"name": "b", "part": "b"}, {"name": "c", "part": "c"},
                     {"name": "d", "part": "d"}, {"name": "e", "part": "e"}]}"#;
    let node = library::parse(c, std::path::Path::new(".")).unwrap();
    let pin = library::get("pin").unwrap();
    assert_eq!(pin.head.params.iter().find(|p| p.name == "height").unwrap().default, "10", "the pin's default");
    let laid = node.expand(&[]).unwrap().instances;
    assert!(
        laid[1..4].iter().all(|i| i.values == laid[0].values),
        "{:?}",
        laid[..4].iter().map(|i| &i.values).collect::<Vec<_>>()
    );
    assert_ne!(laid[4].values, laid[0].values);
    let built = build::instances(&laid);
    assert!(built[1..4].iter().all(|b| std::sync::Arc::ptr_eq(b, &built[0])), "one build for the four");
    assert!(!std::sync::Arc::ptr_eq(&built[4], &built[0]));
}

#[test]
fn opacity_multiplies_down_and_reads_back() {
    let c = r#"{"format": "primlib.node", "version": "0.3", "params": [{"name": "see", "default": "0.5"}],
        "parts": [{"name": "b", "node": "box"},
                  {"name": "inner", "node": {"parts": [{"name": "b", "node": "box"}],
                                             "children": [{"name": "b", "part": "b", "opacity": "0.5"}]}}],
        "children": [{"name": "solid", "part": "b"}, {"name": "half", "part": "b", "opacity": "see"},
                     {"name": "both", "part": "inner", "opacity": "see"}, {"name": "over", "part": "b", "opacity": "2"}]}"#;
    let node = library::parse(c, Path::new(".")).unwrap();
    let o: Vec<f64> = node.expand(&[]).unwrap().instances.iter().map(|i| i.opacity).collect();
    assert_eq!(o, [1.0, 0.5, 0.25, 1.0], "1 when none; multiplied down; at most 1");
    let again = library::parse(&node.to_text(), Path::new(".")).unwrap();
    assert_eq!(again, node, "written and read back");
    assert!(node.to_text().contains("\"opacity\": \"see\""));
}

#[test]
fn a_param_has_a_title_on_screen() {
    let c = r#"{"format": "primlib.node", "version": "0.3",
        "params": [{"name": "lid", "title": "Lid opening angle", "default": "0"}, {"name": "n", "default": "1"}]}"#;
    let node = library::parse(c, Path::new(".")).unwrap();
    let labels: Vec<&str> = node.head.params.iter().map(|p| p.label()).collect();
    assert_eq!(labels, ["Lid opening angle", "n"]);
    assert_eq!(library::parse(&node.to_text(), Path::new(".")).unwrap(), node);
    let case = library::get("hybrid_case").unwrap();
    let open = case.head.params.iter().find(|p| p.name == "open_angle").unwrap();
    assert_eq!(open.label(), "Lid opening angle", "the library's titles");
    assert!(
        !crate::dumps(
            &crate::composite::record_composite(match crate::composite::document("hybrid_case") {
                Some(crate::composite::Document::Composite(c)) => c,
                _ => unreachable!(),
            })
            .unwrap()
        )
        .unwrap()
        .contains("Lid opening"),
        "not in the files the Python reads"
    );
}

#[test]
fn a_parts_value_may_read_its_own_params() {
    let lay = |values: &str, params: &str| {
        let c = format!(
            r#"{{"format": "primlib.node", "version": "0.3", "params": [{params}],
                "parts": [{{"name": "b", "node": "box", "values": {{{values}}}}}],
                "children": [{{"name": "b", "part": "b"}}]}}"#
        );
        library::parse(&c, Path::new(".")).and_then(|n| n.expand(&[])).map(|e| {
            let v = &e.instances[0].values;
            let get = |k: &str| v.iter().find(|(n, _)| n == k).unwrap().1.clone();
            (get("length"), get("width"))
        })
    };
    let box_length = library::get("box").unwrap().head.params[0].default.clone();
    // Its own length, given (from the holder's names) or its default.
    assert_eq!(lay(r#""length": "l", "width": "length / 2""#, r#"{"name": "l", "default": "50"}"#).unwrap().1, "25.0");
    assert_eq!(
        lay(r#""width": "length / 2""#, "").unwrap().1,
        format!("{:?}", box_length.parse::<f64>().unwrap() / 2.0)
    );
    // Given in either order.
    assert_eq!(lay(r#""width": "length / 2", "length": "l""#, r#"{"name": "l", "default": "50"}"#).unwrap().1, "25.0");
    // The holder's name first.
    assert_eq!(lay(r#""width": "length""#, r#"{"name": "length", "default": "7"}"#).unwrap().1, "7.0");
    let e = lay(r#""length": "width", "width": "length""#, "").unwrap_err().0;
    assert!(e.contains("read each other"), "{e}");
    let e = lay(r#""width": "nope""#, r#"{"name": "box_length", "default": "330"}"#).unwrap_err().0;
    assert!(e.contains("unknown name nope") && e.contains("the names here: box_length"), "{e}");
}

#[test]
fn a_place_scales_turns_about_its_pivot_then_moves() {
    let c = r#"{"format": "primlib.node", "version": "0.3", "params": [{"name": "a", "default": "90"}],
        "parts": [{"name": "b", "node": "box"}],
        "children": [{"name": "b", "part": "b", "at": ["10", "0", "0"], "turn": [{"axis": "z", "angle": "a"}],
                      "pivot": ["1", "0", "0"], "scale": ["2", "1", "1"]}]}"#;
    let node = library::parse(c, Path::new(".")).unwrap();
    let i = &node.expand(&[]).unwrap().instances[0];
    // (1, 0, 0): scaled to (2, 0, 0), turned a quarter about (1, 0, 0) to (1, 1, 0), moved to (11, 1, 0).
    assert_eq!(i.place.apply([1.0, 0.0, 0.0]), [11.0, 1.0, 0.0]);
    assert_eq!(turn(2, 90.0)[0][1], -1.0);
}

#[test]
fn repeat_when_and_a_row() {
    let c = r#"{"format": "primlib.node", "version": "0.3",
        "params": [{"name": "n", "default": "3"}, {"name": "key", "default": "'ABA"}, {"name": "on", "default": "1"}],
        "parts": [{"name": "a", "node": "box", "values": {"length": "10 + i"}}, {"name": "b", "node": "box"}],
        "children": [
          {"name": "posts", "part": "a", "at": ["20 * i", "0", "0"], "repeat": {"count": "n", "index": "i"}, "when": "on"},
          {"name": "r", "row": {"key": "key", "along": "y", "gap": "1", "lead": "0",
                                 "pieces": {"A": {"part": "b", "length": "5"}, "B": {"part": "b", "length": "2"}}}}]}"#;
    let node = library::parse(&c.replace("10 + i", "10"), Path::new(".")).unwrap();
    let e = node.expand(&[]).unwrap();
    let names: Vec<&str> = e.instances.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, ["posts", "posts", "posts", "r_1A", "r_2B", "r_3A"]);
    assert_eq!(e.instances[2].place.t, [40.0, 0.0, 0.0]);
    assert_eq!(e.instances[5].place.t, [0.0, 9.0, 0.0]);
    let off = node.expand(&[("on".into(), "0".into())]).unwrap();
    assert_eq!(off.instances.len(), 3);
    // A repeat's index can size what it repeats.
    let sized = library::parse(c, Path::new(".")).unwrap();
    let e = sized.expand(&[]).unwrap();
    let lengths: Vec<&str> = e.instances[..3].iter().map(|i| i.values[0].1.as_str()).collect();
    assert_eq!(lengths, ["10.0", "11.0", "12.0"]);
}

#[test]
fn a_track_plays_a_param() {
    let c = r#"{"format": "primlib.node", "version": "0.3", "params": [{"name": "a", "default": "0"}],
        "motion": [{"param": "a", "keys": [[0, 0], [2, 90]], "ease": "linear", "repeat": "pingpong"}],
        "parts": [{"name": "b", "node": "box"}], "children": [{"name": "b", "part": "b"}]}"#;
    let node = library::parse(c, Path::new(".")).unwrap();
    let at = |t: f64| node.values_at(&[], t).unwrap()[0].1.clone();
    assert_eq!([at(0.0), at(1.0), at(2.0), at(3.0)], ["0.0", "45.0", "90.0", "45.0"]);
    assert_eq!(node.duration(), 2.0);
    let again = library::parse(&node.to_text(), Path::new(".")).unwrap();
    assert_eq!(again.motion, node.motion);
}

#[test]
fn a_primcad_document_upgrades_with_its_groups() {
    let doc = r#"{"format": "primcad", "version": 1, "objects": [
        {"name": "Lid", "group": true, "at": [0, 0, 50], "rotate": [0, 0, 0], "scale": [1, 1, 1]},
        {"name": "pin_1", "primitive": "pin", "values": {"height": "12"}, "at": [5, 0, 0], "rotate": [90, 0, 0],
         "scale": [1, 1, 1], "parent": "Lid"},
        {"name": "box_1", "primitive": "box", "values": {}, "at": [0, 0, 0], "rotate": [0, 0, 0], "scale": [1, 1, 1], "hidden": true}]}"#;
    let (up, form) = upgrade::upgrade(&json::parse(doc).unwrap()).unwrap();
    assert_eq!(form, upgrade::Form::Document);
    let node = Node::from_json(&up, &Files { dir: ".".into() }).unwrap();
    let e = node.expand(&[]).unwrap();
    assert_eq!(
        e.instances.iter().map(|i| (i.name.as_str(), i.hidden)).collect::<Vec<_>>(),
        [("pin_1", false), ("box_1", true)]
    );
    assert_eq!(e.instances[0].place.t, [5.0, 0.0, 50.0]);
    assert!(e.instances[0].values.contains(&("height".to_string(), "12.0".to_string())), "{:?}", e.instances[0].values);
}

#[test]
fn a_part_file_upgrades_to_a_use() {
    let doc = r#"{"format": "primlib.prim", "version": "0.1", "primitive": "hybrid_case", "title": "Box",
                  "params": {"length": 330, "key_x": "SMS"}}"#;
    let (up, form) = upgrade::upgrade(&json::parse(doc).unwrap()).unwrap();
    assert_eq!(form, upgrade::Form::Part);
    let node = Node::from_json(&up, &Files { dir: ".".into() }).unwrap();
    assert_eq!(node.head.title, "Box");
    let env = node.names(&[]).unwrap();
    assert_eq!(env.get("length"), Some(&Value::Number(330.0)));
    assert_eq!(env.get("key_x"), Some(&Value::Text("SMS".into())));
}

#[test]
fn refused() {
    for (doc, why) in [
        (r#"{"format": "primlib.node", "version": "9"}"#, "a node of version"),
        (
            r#"{"format": "primlib.node", "version": "0.3", "parts": [{"name": "a", "node": "nothing"}]}"#,
            "part a: the library has no",
        ),
        (
            r#"{"format": "primlib.node", "version": "0.3", "parts": [{"name": "a", "node": "box", "values": {"x": "1"}}]}"#,
            "part a: box has no param x",
        ),
        (
            r#"{"format": "primlib.node", "version": "0.3", "children": [{"name": "c", "part": "q"}]}"#,
            "child c: no part",
        ),
        (
            r#"{"format": "primlib.node", "version": "0.3", "parts": [{"name": "a", "node": "box"}, {"name": "a", "node": "box"}]}"#,
            "two parts named a",
        ),
    ] {
        let e = library::parse(doc, Path::new(".")).unwrap_err();
        assert!(e.0.starts_with(why), "{doc}: {e}");
    }
}
