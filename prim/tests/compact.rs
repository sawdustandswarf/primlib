//! Version 0.1: a part file (key, title, every parameter's value) reads as
//! the library's definition at those values, for every primitive, recipe and
//! assembly; and says so when it names something the library hasn't got.

use primlib_prim::compact::{compact, dumps_part, expand};
use primlib_prim::composite::record_composite;
use primlib_prim::expr::Value;
use primlib_prim::json::{self, Value as Json};
use primlib_prim::record::record;
use primlib_prim::{Document, assemblies, dumps, primitives, recipes};

/// Every name of `doc` (params, fixed, derived) at its own values.
fn names(doc: &Json) -> Vec<(String, Value)> {
    let parsed = Document::parse(&dumps(doc).unwrap()).unwrap();
    let mut out: Vec<(String, Value)> =
        parsed.names(&[]).unwrap().iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn same(a: &[(String, Value)], b: &[(String, Value)], key: &str) {
    assert_eq!(a.len(), b.len(), "{key}");
    for ((n, x), (m, y)) in a.iter().zip(b) {
        assert_eq!(n, m, "{key}");
        match (x, y) {
            (Value::Number(x), Value::Number(y)) => {
                assert!((x - y).abs() <= 1e-6 * x.abs().max(1.0), "{key}.{n}: {x} {y}")
            }
            _ => assert_eq!(x, y, "{key}.{n}"),
        }
    }
}

/// The part file of `full`, its text, and what it reads as.
fn part(full: &Json) -> (String, Json) {
    let text = dumps_part(&compact(full).unwrap(), full).unwrap();
    let expanded = expand(&json::parse(&text).unwrap()).unwrap();
    (text, expanded)
}

#[test]
fn every_definition_reads_back_at_its_values() {
    let mut fulls: Vec<(String, Json)> = vec![];
    for p in primitives::available() {
        if let Ok(full) = record(p) {
            fulls.push((p.key().to_string(), full));
        }
    }
    for c in recipes::available().into_iter().chain(assemblies::available()) {
        fulls.push((c.key().to_string(), record_composite(c).unwrap()));
    }
    for (key, full) in fulls {
        let (text, expanded) = part(&full);
        assert!(text.contains("\"version\": \"0.1\""), "{key}");
        for k in ["ops", "parts", "place", "uses", "derived", "checks"] {
            assert!(!text.contains(&format!("\"{k}\"")), "{key}: {k} in the part file");
        }
        same(&names(&full), &names(&expanded), &key);
        // The definition is the library's, untouched but for the values.
        let mut bare = expanded.clone();
        if let Json::Object(f) = &mut bare {
            f.retain(|(k, _)| k != "values");
        }
        assert_eq!(dumps(&bare).unwrap(), dumps(&full).unwrap(), "{key}");
        assert!(Document::parse(&text).is_ok(), "{key}");
    }
}

#[test]
fn values_are_kept() {
    let mut full = record(primitives::get("hinge").unwrap()).unwrap();
    if let Json::Object(f) = &mut full {
        f.push(("values".into(), json::parse(r#"{"length": "60"}"#).unwrap()));
    }
    let (text, expanded) = part(&full);
    assert!(text.contains("\"length\": 60,"), "{text}");
    let Document::Primitive(p) = Document::parse(&text).unwrap() else { panic!() };
    assert!(p.values.contains(&("length".to_string(), "60".to_string())));
    same(&names(&full), &names(&expanded), "hinge");
}

#[test]
fn text_and_units_go_back_as_written() {
    let text = r#"{"format": "primlib.prim", "version": "0.1", "primitive": "edge_run", "title": "Run",
                   "params": {"key": "SF", "run": 200}}"#;
    let expanded = expand(&json::parse(text).unwrap()).unwrap();
    let values = expanded.get("values").unwrap();
    assert_eq!(values.get("key").and_then(Json::as_str), Some("'SF"));
    assert_eq!(values.get("run").and_then(Json::as_str), Some("200"));
    let text = r#"{"format": "primlib.prim", "version": "0.1", "primitive": "hole", "title": "Hole",
                   "params": {"head_angle": 82}}"#;
    let expanded = expand(&json::parse(text).unwrap()).unwrap();
    assert_eq!(expanded.get("values").unwrap().get("head_angle").and_then(Json::as_str), Some("82 deg"));
}

#[test]
fn what_the_library_has_not_got() {
    let err = |text: &str| Document::parse(text).unwrap_err().0;
    let head = r#""format": "primlib.prim", "version": "0.1", "title": "T""#;
    assert!(err(&format!(r#"{{{head}, "primitive": "widget", "params": {{}}}}"#)).contains("no primitive"));
    assert!(err(&format!(r#"{{{head}, "primitive": "pin", "params": {{"nope": 1}}}}"#)).contains("no parameter nope"));
    assert!(err(&format!(r#"{{{head}, "primitive": "pin", "params": {{"diam": [6]}}}}"#)).contains("a number or text"));
    let v3 = r#"{"format": "primlib.prim", "version": 3, "primitive": "hinge", "definition": 1}"#;
    assert!(err(v3).contains("version 3"), "{}", err(v3));
}

#[test]
fn a_part_file_checks_its_values() {
    let text = r#"{"format": "primlib.prim", "version": "0.1", "primitive": "pin", "title": "P",
                   "params": {"diam": -1}}"#;
    let doc = Document::parse(text).unwrap();
    assert!(!doc.failed_checks(&doc.names(&[]).unwrap()).unwrap().is_empty());
}
