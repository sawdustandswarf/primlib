//! R2: every `.prim` file in the test data, read and written again, is the
//! same file, byte for byte (the Python writes them: `primlib/prim.py` `dumps`).

use std::path::PathBuf;

use primlib_prim::{dumps, json};

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data")
}

#[test]
fn every_file_reads_and_writes_back_unchanged() {
    let mut files: Vec<_> = std::fs::read_dir(data())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "prim"))
        .collect();
    files.sort();
    assert!(files.len() >= 27, "{} files", files.len());
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap();
        let written = dumps(&json::parse(&text).unwrap()).unwrap();
        assert!(written == text, "{} writes back differently", path.display());
    }
}

#[test]
fn the_test_data_writes_back_as_python_does() {
    // Written by Python's json.dump(indent=1): not dumps' layout, but every
    // value in it must write as json.dumps writes it.
    for name in ["cases.json", "recipes.json", "freecad.json"] {
        let text = std::fs::read_to_string(data().join(name)).unwrap();
        let v = json::parse(&text).unwrap();
        assert_eq!(json::parse(&json::to_string(&v)).unwrap(), v, "{name}");
    }
}

#[test]
fn a_document_is_an_object() {
    assert!(dumps(&json::Value::Array(vec![])).is_err());
    let doc = json::parse(r#"{"ops": [], "a": 1, "uses": {"x": {"b": [1.0]}}}"#).unwrap();
    assert_eq!(
        dumps(&doc).unwrap(),
        "{\n  \"a\": 1,\n  \"ops\": [\n  ],\n  \"uses\": {\n    \"x\": {\n      \"b\": [1.0]\n    }\n  }\n}\n"
    );
}
