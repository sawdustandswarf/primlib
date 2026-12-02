//! R6: the `primlib` binary. `export` writes what the Python's
//! `python3 -m primlib export` writes, at its defaults and at values
//! (`tools/rust_fixtures.py`); `check` reports as it does; `mesh` writes
//! closed STL and 3MF.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use primlib_prim::compact::{compact, dumps_part};
use primlib_prim::json;

fn prim() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../prim/tests")
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_primlib")).args(args).output().unwrap()
}

fn stdout(o: &Output) -> String {
    String::from_utf8(o.stdout.clone()).unwrap()
}

fn stderr(o: &Output) -> String {
    String::from_utf8(o.stderr.clone()).unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("primlib-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

#[test]
fn export_at_the_defaults_writes_the_python_files() {
    let listed = stdout(&run(&["list"]));
    let keys: Vec<&str> = listed.lines().map(|l| l.split_whitespace().next().unwrap()).collect();
    assert_eq!(keys.len(), 40, "{listed}");
    for key in keys {
        let want = std::fs::read_to_string(prim().join(format!("data/{key}.prim"))).unwrap();
        let o = run(&["export", key, "--embed"]);
        assert!(o.status.success(), "{key}: {}", stderr(&o));
        assert_eq!(stdout(&o), want, "{key}");
        // Without --embed: the part (version 0.1), its key, title and values.
        let o = run(&["export", key]);
        assert!(o.status.success(), "{key}: {}", stderr(&o));
        let named = stdout(&o);
        assert!(named.contains("\"version\": \"0.1\""), "{key}");
        // What it means is held to the full file in prim/tests/compact.rs.
        let full = json::parse(&want).unwrap();
        assert_eq!(named, dumps_part(&compact(&full).unwrap(), &full).unwrap(), "{key}");
    }
    let o = run(&["export", "pin", "--title", "Lid pin", "--set", "height=12"]);
    assert!(o.status.success(), "{}", stderr(&o));
    let part = stdout(&o);
    assert!(part.contains("\"title\": \"Lid pin\"") && part.contains("\"height\": 12,"), "{part}");
}

#[test]
fn export_at_values_writes_the_python_files() {
    let cases = json::parse(&std::fs::read_to_string(prim().join("builder/export.json")).unwrap()).unwrap();
    for case in cases.as_array().unwrap() {
        let [key, values, want] = case.as_array().unwrap() else { panic!() };
        let key = key.as_str().unwrap();
        let mut args = vec!["export".to_string(), key.to_string(), "--embed".to_string()];
        for pair in values.as_array().unwrap() {
            let [k, v] = pair.as_array().unwrap() else { panic!() };
            args.extend(["--set".into(), format!("{}={}", k.as_str().unwrap(), v.as_str().unwrap())]);
        }
        let out = scratch(&format!("{key}.prim"));
        args.extend(["-o".into(), out.display().to_string()]);
        let o = run(&args.iter().map(String::as_str).collect::<Vec<_>>());
        assert!(o.status.success(), "{key}: {}", stderr(&o));
        assert_eq!(std::fs::read_to_string(&out).unwrap(), want.as_str().unwrap(), "{key}");
    }
}

#[test]
fn export_refuses_as_the_python_does() {
    let o = run(&["export", "pin", "--set", "heigth=3"]);
    assert!(!o.status.success());
    assert_eq!(stderr(&o), "primlib: pin has no parameter heigth\n");
    let o = run(&["export", "pin", "--set", "height=-3"]);
    assert_eq!(stderr(&o), "primlib: pin: height is too small for the flares\n");
    let o = run(&["export", "pin", "--set", "height"]);
    assert_eq!(stderr(&o), "primlib: --set takes NAME=VALUE, not \"height\"\n");
    assert!(stderr(&run(&["export", "nope"])).starts_with("primlib: no primitive, recipe or assembly \"nope\""));
}

#[test]
fn check_reports_each_failed_check() {
    let file = scratch("hinge.prim");
    assert!(run(&["export", "hinge", "--set", "rings=3", "-o", file.to_str().unwrap()]).status.success());
    let f = file.to_str().unwrap();
    let o = run(&["check", f]);
    assert!(o.status.success());
    assert_eq!(stdout(&o), "");
    let o = run(&["check", f, "--set", "rings=1"]);
    assert!(!o.status.success());
    assert!(stdout(&o).starts_with("hinge: "), "{}", stdout(&o));
}

#[test]
fn mesh_writes_stl_and_3mf() {
    let stl = scratch("pin.stl");
    let o = run(&["mesh", "pin", "--set", "height=12", "-o", stl.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stderr(&o));
    let bytes = std::fs::read(&stl).unwrap();
    let n = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
    assert!(n > 100);
    assert_eq!(bytes.len(), 84 + 50 * n);

    let file = scratch("pair.3mf");
    let o = run(&["mesh", "support_pair", "-o", file.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stderr(&o));
    let bytes = std::fs::read(&file).unwrap();
    assert_eq!(&bytes[..4], b"PK\x03\x04");
    assert_eq!(&bytes[bytes.len() - 22..bytes.len() - 18], b"PK\x05\x06");
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("<object id=\"2\" type=\"model\" name=\"a\""), "{text:.400}");
    assert!(text.contains("name=\"b\""));

    let o = run(&["mesh", "pin", "-o", scratch("pin.obj").to_str().unwrap()]);
    assert!(!o.status.success());
}

#[test]
fn baseline_compares_with_itself() {
    let file = scratch("baseline.json");
    let o = run(&["baseline", "-o", file.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stderr(&o));
    let text = std::fs::read_to_string(&file).unwrap();
    assert_eq!(text.lines().count(), 31 + 2, "{text}");
    assert!(text.contains("\"pin\": {\"built\": true, \"valid\": true, \"solids\": 1"), "{text}");
    let o = run(&["baseline", "--against", file.to_str().unwrap()]);
    assert_eq!(stdout(&o), "same: 31 primitives\n");
    std::fs::write(&file, text.replace("\"solids\": 1,", "\"solids\": 7,")).unwrap();
    let o = run(&["baseline", "--against", file.to_str().unwrap()]);
    assert!(!o.status.success());
    assert!(stdout(&o).contains("before {\"built\": true, \"valid\": true, \"solids\": 7"), "{}", stdout(&o));
}

#[test]
fn print_check_passes_and_fails() {
    let o = run(&["print-check", "pin"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(stdout(&o).starts_with("pin: closed true, 10.0 x 10.0 x 10.0, overhang 45.0 deg"), "{}", stdout(&o));
    assert!(stdout(&o).ends_with("PASS\n"));
    let o = run(&["print-check", "pin", "--max-overhang", "40"]);
    assert!(!o.status.success());
    assert!(stdout(&o).ends_with("FAIL: pin (overhang over 40 deg, or not closed)\n"), "{}", stdout(&o));
    // No part on its print list: every part, each once with its count.
    let o = run(&["print-check", "support_pair", "--max-overhang", "90"]);
    let out = stdout(&o);
    assert!(out.starts_with("half: ") && out.contains("\nmirrored: "), "{out}");
}
