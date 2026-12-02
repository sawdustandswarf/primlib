//! R4: each Rust primitive writes the `.prim` file the Python exports
//! (`tests/data/<key>.prim`, from `tools/view4d_fixtures.py`), byte for byte.

use std::path::PathBuf;

use primlib_prim::dumps;
use primlib_prim::primitives::available;
use primlib_prim::record::record;

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data")
}

#[test]
fn every_primitive_writes_as_the_python_does() {
    let all = available();
    assert!(!all.is_empty());
    for p in all {
        let want = std::fs::read_to_string(data().join(format!("{}.prim", p.key()))).unwrap();
        let got = dumps(&record(p).unwrap()).unwrap();
        for (n, (g, w)) in got.lines().zip(want.lines()).enumerate() {
            assert_eq!(g, w, "{} line {}", p.key(), n + 1);
        }
        assert_eq!(got, want, "{}", p.key());
    }
}

#[test]
fn every_primitive_the_python_exports_is_here() {
    use primlib_prim::Document;
    let mut want = vec![];
    for entry in std::fs::read_dir(data()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "prim")
            && let Document::Primitive(p) = Document::parse(&std::fs::read_to_string(&path).unwrap()).unwrap()
        {
            want.push(p.primitive);
        }
    }
    want.sort();
    let got: Vec<String> = available().iter().map(|p| p.key().to_string()).collect();
    assert_eq!(got, want);
    assert!(primlib_prim::primitives::get("pin").is_some());
}
