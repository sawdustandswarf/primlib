//! A recipe reads its parts' own names (`rail_end.depth`): their profile,
//! from what the part doesn't bind. The hybrid case's seven come out as the
//! numbers it once copied; a name that isn't there, or that depends on one
//! the part binds, is refused. The rail's four are in the case's bottom
//! half (C6).

use primlib_prim::composite::record_composite;
use primlib_prim::expr::Value;
use primlib_prim::{Document, assemblies, dumps, expr, recipes};

fn case() -> primlib_prim::recipe::Recipe {
    composite("hybrid_case")
}

fn bottom() -> primlib_prim::recipe::Recipe {
    composite("hybrid_case_bottom")
}

fn composite(key: &str) -> primlib_prim::recipe::Recipe {
    let doc = record_composite(assemblies::get(key).or_else(|| recipes::get(key)).unwrap()).unwrap();
    match Document::parse(&dumps(&doc).unwrap()).unwrap() {
        Document::Recipe(r) => r,
        _ => panic!(),
    }
}

#[test]
fn the_case_reads_its_parts_profiles() {
    let (env, rail) = (case().names(&[]).unwrap(), bottom().names(&[]).unwrap());
    let n = |env: &expr::Env, k: &str| match env.get(k) {
        Some(Value::Number(v)) => *v,
        v => panic!("{k}: {v:?}"),
    };
    assert_eq!(n(&env, "hinge_face"), 7.5);
    assert_eq!(n(&rail, "rail_w"), 61.6);
    assert_eq!(n(&rail, "rail_depth"), 6.35);
    assert_eq!(n(&env, "hinge_half"), 7.0);
    assert_eq!(n(&env, "latch_plate"), 84.0);
    assert_eq!(n(&env, "latch_joint"), 7.35);
    assert!((n(&rail, "rail_key_hw") - 28.278312163512968).abs() < 1e-12);
}

#[test]
fn what_is_refused() {
    let (r, b) = (case(), bottom());
    let err = |rf: &str| r.part_ref(rf).unwrap_err().0;
    let rail = |rf: &str| b.part_ref(rf).unwrap_err().0;
    assert_eq!(rail("rail_end.face"), "rail_end.face: it depends on base_depth, which part rail_end binds");
    assert_eq!(err("hinges.F.length"), "hinges.F.length: it depends on length, which part F binds");
    assert_eq!(err("nope.x"), "nope.x: hybrid_case has no part nope");
    assert_eq!(rail("rail_end.nope"), "rail_end.nope: rail_end has no nope");
    assert_eq!(rail("rail_end.depth.x"), "rail_end.depth.x: part rail_end is a primitive, rail_end");
}

#[test]
fn a_dotted_name_is_one_name() {
    let mut names = vec![];
    expr::parse("a.b / 2 + c.d.e - 1.5").unwrap().names(&mut names);
    assert_eq!(names, ["a.b", "c.d.e"]);
}
