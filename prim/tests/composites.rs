//! R5: each Rust recipe and assembly writes the `.prim` file the Python
//! exports (`tests/data/<key>.prim`), byte for byte, the documents its parts
//! use inside it; and edge_fill lays out as `spacing` works it out.

use std::path::PathBuf;

use primlib_prim::composite::{Composite, record_composite};
use primlib_prim::recipes::edge_fill::spacing;
use primlib_prim::{Document, assemblies, dumps, recipes};

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data")
}

fn all() -> Vec<&'static dyn Composite> {
    recipes::available().into_iter().chain(assemblies::available()).collect()
}

#[test]
fn every_composite_writes_as_the_python_does() {
    for c in all() {
        let want = std::fs::read_to_string(data().join(format!("{}.prim", c.key()))).unwrap();
        let got = dumps(&record_composite(c).unwrap()).unwrap();
        for (n, (g, w)) in got.lines().zip(want.lines()).enumerate() {
            assert_eq!(g, w, "{} line {}", c.key(), n + 1);
        }
        assert_eq!(got, want, "{}", c.key());
    }
}

#[test]
fn every_composite_the_python_exports_is_here() {
    let mut want = vec![];
    for entry in std::fs::read_dir(data()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "prim")
            && let Document::Recipe(r) = Document::parse(&std::fs::read_to_string(&path).unwrap()).unwrap()
        {
            want.push(r.head.primitive);
        }
    }
    want.sort();
    let mut got: Vec<String> = all().iter().map(|c| c.key().to_string()).collect();
    got.sort();
    assert_eq!(got, want);
}

/// spacing() is edge_fill's reference: the same pieces, starts and lengths
/// (as the Python's tests/test_recipe.py).
#[test]
fn edge_fill_lays_out_as_spacing() {
    let text = dumps(&record_composite(&recipes::edge_fill::EdgeFill).unwrap()).unwrap();
    let Document::Recipe(r) = Document::parse(&text).unwrap() else { panic!() };
    let mut n = 0;
    for span in [200.0, 300.0, 517.5] {
        for bigs in 0..8 {
            for littles in [0, 2, 4] {
                for end_spacers in [0, 1] {
                    let values: Vec<(String, String)> = [
                        ("span", span.to_string()),
                        ("bigs", bigs.to_string()),
                        ("littles", littles.to_string()),
                        ("end_spacers", end_spacers.to_string()),
                        ("min_part", "-1000".into()),
                        ("max_part", "1000".into()),
                    ]
                    .into_iter()
                    .map(|(k, v)| (k.to_string(), v))
                    .collect();
                    let want = spacing(span, 50.0, 10.0, bigs, littles, 20.0, end_spacers);
                    let env = r.names(&values).unwrap();
                    if want.len() > 15 || !r.failed_checks(&env).unwrap().is_empty() {
                        continue;
                    }
                    let got = r.layout(&env).unwrap();
                    assert_eq!(got.len(), want.len(), "{values:?}");
                    for (p, (kind, start, _)) in got.iter().zip(&want) {
                        assert_eq!(p.part, *kind, "{values:?}");
                        assert!((p.at[2] - start).abs() < 1e-9, "{values:?}: {:?} {start}", p.at);
                    }
                    n += 1;
                }
            }
        }
    }
    assert!(n > 80, "{n}");
}
