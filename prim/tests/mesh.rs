//! R6: documents as placed meshes. Each piece is closed (every edge one
//! triangle's one way and another's the other, the CSG's T-junctions
//! welded), faces out, and keeps the solid's volume; a recipe's mirrored and
//! turned parts too.

use primlib_prim::composite::record_composite;
use primlib_prim::mesh::{Mesh, closed, model_xml, volume};
use primlib_prim::record::record;
use primlib_prim::{Document, assemblies, dumps, primitives};

fn doc(text: &str) -> Document {
    Document::parse(text).unwrap()
}

#[test]
fn primitives_mesh_closed_with_their_volume() {
    for key in ["pin", "box_edge", "hinge", "rotary_latch", "support_half"] {
        let p = primitives::get(key).unwrap();
        let d = doc(&dumps(&record(p).unwrap()).unwrap());
        let env = d.names(&[]).unwrap();
        let Document::Primitive(prim) = &d else { panic!() };
        let solids = prim.build(&env).unwrap();
        let meshes = d.meshes(&env, false).unwrap();
        assert_eq!(meshes.len(), solids.len(), "{key}");
        for (m, s) in meshes.iter().zip(&solids) {
            assert!(closed(m), "{key} {}: open", m.name);
            let (got, want) = (volume(m), s.solid.volume());
            assert!(want > 0.0 && (got - want).abs() < 1e-6 * want, "{key} {}: {got} {want}", m.name);
        }
    }
}

#[test]
fn recipes_place_their_parts_closed() {
    // support_pair: a mirrored half; hinged_lid: a recipe as a part, pieces of a compound, turns.
    for c in [assemblies::get("support_pair").unwrap(), assemblies::get("hinged_lid").unwrap()] {
        let d = doc(&dumps(&record_composite(c).unwrap()).unwrap());
        let env = d.names(&[]).unwrap();
        let meshes = d.meshes(&env, false).unwrap();
        assert!(!meshes.is_empty());
        for m in &meshes {
            assert!(closed(m), "{} {}: open", c.key(), m.name);
            assert!(volume(m) > 0.0, "{} {}: inside out", c.key(), m.name);
        }
        if c.key() == "support_pair" {
            let (a, b) = (&meshes[0], &meshes[1]);
            assert!((volume(a) - volume(b)).abs() < 1e-9, "a mirror keeps the volume");
            let ys = |m: &Mesh| m.triangles.iter().flatten().map(|v| v.y).fold(0.0f64, |s, y| s.max(y.abs()));
            assert!((ys(a) - ys(b)).abs() < 1e-9);
        }
        if c.key() == "hinged_lid" {
            let names: Vec<&str> = meshes.iter().map(|m| m.name.as_str()).collect();
            assert!(names.contains(&"hinge_lid:side_a"), "{names:?}");
            assert!(names.contains(&"hinge_base:pins"), "{names:?}");
            let printed = d.meshes(&env, true).unwrap();
            assert!(printed.iter().all(|m| m.name != "hinge_base:pins"));
            assert!(printed.len() < meshes.len());
            let xml = model_xml(&printed);
            assert!(xml.contains("<basematerials"));
        }
    }
}
