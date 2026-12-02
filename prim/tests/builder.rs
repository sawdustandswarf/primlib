//! R3: the Builder writes what the Python's record target writes. The same
//! test-only primitive, using every operation, is declared here and in
//! `tools/rust_fixtures.py`, which wrote `tests/builder/everything.prim`.

use std::path::PathBuf;

use primlib_prim::primitive::{Names, Primitive, check, grouped, named, param};
use primlib_prim::record::{Builder, Node, record};
use primlib_prim::{Check, Error, Named, Param, dumps, pts};

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/builder")
}

fn bind(pairs: &[(&str, &str)]) -> Names {
    Names(pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect())
}

struct Collar;

impl Primitive for Collar {
    fn key(&self) -> &'static str {
        "collar"
    }
    fn title(&self) -> &'static str {
        "Collar"
    }
    fn params(&self) -> Vec<Param> {
        vec![param("bore", "4", "inside radius"), param("wall", "2", "wall"), param("tall", "5", "height")]
    }
    fn derived(&self) -> Vec<Named> {
        vec![named("outer", "bore + wall", "outside radius"), named("lip", "tall > 4 ? 1 : 0.5", "lip, a choice")]
    }
    fn checks(&self) -> Vec<Check> {
        vec![check("wall", "wall must be positive"), check("tall - lip", "too short for the lip")]
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let x = b.names();
        let (outer, tall, lip, bore) = (x.n("outer"), x.n("tall"), x.n("lip"), x.n("bore"));
        let walls = pts![(outer, "0"), (outer, format!("{tall} - {lip}")), (format!("{outer} - {lip}"), tall)];
        let inner = pts![(bore, "0"), (bore, tall)];
        Ok(b.revolved(walls, Some(inner)))
    }
}

struct Everything;

impl Primitive for Everything {
    fn key(&self) -> &'static str {
        "everything"
    }
    fn title(&self) -> &'static str {
        "Everything"
    }
    fn params(&self) -> Vec<Param> {
        grouped(&[
            ("Main", &[param("length", "40", "along x"), param("width", "=length / 2", "along y")]),
            (
                "More",
                &[
                    param("height", "10", "along z"),
                    param("n", "3", "how many"),
                    param("label", "'A", "text"),
                    param("wall", "2", "a wall"),
                ],
            ),
        ])
    }
    fn fixed(&self) -> Vec<Named> {
        vec![named("pitch", "8", "fixed pitch")]
    }
    fn derived(&self) -> Vec<Named> {
        vec![named("half", "length / 2", "half the length"), named("pick", "n > 2 ? half : width", "a choice")]
    }
    fn checks(&self) -> Vec<Check> {
        vec![check("length - wall", "too short")]
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let base = b.box_("base", ("0", "length"), ("-width / 2", "width / 2"), ("0", "height"));
        let cyl = b.cylinder("cyl", "z", ("half", "0"), "wall", ("0", "height + 1"));
        let cone = b.cone("cone", "x", ("0", "height / 2"), "wall", "0", ("-1", "length + 1"));
        let slot = b.slot("slot", "z", ("half", "0"), "wall / 2", "x", "pitch", ("0", "height"));
        let sector = b.sector("sector", "wall * 3", ("0", "height"), "-45", "90");
        let poly = b.polygon("poly", 6, "wall", ("0", "height"));
        let ball = b.sphere("ball", ("0", "0", "height"), "wall");
        let prism =
            b.prism("prism", &pts![("0", "0"), ("width", "0", "wall / 4"), ("0", "height")], "yz", ("0", "length"));
        let loft = b.loft(
            "loft",
            &[
                (pts![("0", "0"), ("wall", "0"), ("0", "wall")], "0".into()),
                (pts![("0", "0"), ("wall / 2", "0"), ("0", "wall / 2")], "height".into()),
            ],
            "xy",
        );
        let rev = b.revolve("rev", &pts![("0", "0"), ("wall", "0"), ("wall", "height")], ("0", "180"));
        let about = b.loft_about(
            "about",
            &[
                (pts![("1", "0"), ("2", "0"), ("1", "1")], "0".into()),
                (pts![("1", "0"), ("3", "0"), ("1", "2")], "90".into()),
            ],
        );
        let text = b.shapestring("text", "label", "'sans", "height / 2", ("0", "0"), "4");
        let ext = b.extrude("ext", text, "wall", Some("height"));
        let flat = b.extrude("flat", text, "wall", None);
        let row = b.array("row", cyl, "x", "n", "0", "pitch");
        let grid = b.grid("grid", poly, &[("x", "n", "0", "pitch"), ("y", "2", "-pitch / 2", "pitch")]);
        let ring = b.polar("ring", ball, "n + 1", "360");
        let chosen = b.choose(
            "n > 2",
            |b| Ok(b.box_("big", ("0", "1"), ("0", "1"), ("0", "pick"))),
            |b| Ok(b.sphere("small", ("0", "0", "0"), "pick")),
        )?;
        let studs = b.series(
            "stud",
            "n",
            |b, i| Ok(b.cylinder("stud", "z", (format!("{i} * pitch"), "0"), "1", ("0", "1"))),
            "fuse",
        )?;
        let moved = b.move_(chosen, [Some("half"), None, Some("-height")]);
        let turned = b.turn(moved, "z", "90");
        let (xmin, xmax) = b.extent(base, "x");
        let mark = b.box_("mark", (xmin, xmax), ("0", "1"), ("0", "1"));
        // As the Python works it out, 1 / sqrt(2): FRAC_1_SQRT_2 is a bit more.
        let s = 1.0 / 2f64.sqrt();
        let cut_plane = b.beyond("plane", [s, 0.0, -s], "(length - wall) * 0.7071067811", "1000");
        let cut_low = b.beyond("low", [0.0, 0.0, -1.0], "0", "500");
        let collar =
            b.part(&Collar, "collar", Some(&bind(&[("bore", "wall"), ("wall", "wall / 2"), ("tall", "height")])))?;
        let same = b.part(&Collar, "same", Some(&bind(&[("bore", "half"), ("wall", "wall"), ("tall", "pick")])))?;
        let either = b.fuse("", &[cone, slot]);
        let both = b.common("both", &[base, either]);
        let body = b.fuse(
            "body",
            &[both, sector, prism, loft, rev, about, ext, flat, row, grid, ring, studs, turned, mark, collar, same],
        );
        let cut = b.cut("cut", body, &[cut_plane, cut_low]);
        Ok(b.compound("", &[cut]))
    }
}

#[test]
fn every_operation_writes_as_the_python_does() {
    let want = std::fs::read_to_string(data().join("everything.prim")).unwrap();
    let got = dumps(&record(&Everything).unwrap()).unwrap();
    for (n, (g, w)) in got.lines().zip(want.lines()).enumerate() {
        assert_eq!(g, w, "line {}", n + 1);
    }
    assert_eq!(got, want);
}

#[test]
fn a_part_must_bind_every_param() {
    struct Bad;
    impl Primitive for Bad {
        fn key(&self) -> &'static str {
            "bad"
        }
        fn title(&self) -> &'static str {
            "Bad"
        }
        fn params(&self) -> Vec<Param> {
            vec![param("a", "1", "")]
        }
        fn build(&self, b: &mut Builder) -> Result<Node, Error> {
            b.part(&Collar, "c", Some(&bind(&[("bore", "a")])))
        }
    }
    assert_eq!(record(&Bad).unwrap_err().0, "collar: wall is not bound");
}

fn strings(v: &primlib_prim::json::Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect()
}

#[test]
fn the_dovetail_as_the_python_draws_it() {
    use primlib_prim::json;
    use primlib_prim::paths::dovetail;
    let cases = json::parse(&std::fs::read_to_string(data().join("dovetail.json")).unwrap()).unwrap();
    let path = dovetail::path();
    for (option, want) in cases.get("declare").unwrap().as_object().unwrap() {
        let on: Vec<&str> = if option.is_empty() { vec![] } else { vec![option.as_str()] };
        let d = path.declare(&on).unwrap();
        let rows =
            |k: &str| -> Vec<Vec<String>> { want.get(k).unwrap().as_array().unwrap().iter().map(strings).collect() };
        let params: Vec<_> = d.params.iter().map(|p| vec![p.name.clone(), p.default.clone(), p.note.clone()]).collect();
        let derived: Vec<_> = d.derived.iter().map(|n| vec![n.name.clone(), n.expr.clone(), n.note.clone()]).collect();
        let checks: Vec<_> = d.checks.iter().map(|c| vec![c.expr.clone(), c.message.clone()]).collect();
        assert_eq!(params, rows("params"), "{option:?}");
        assert_eq!(derived, rows("derived"), "{option:?}");
        assert_eq!(checks, rows("checks"), "{option:?}");
    }
    assert!(path.declare(&["tongue"]).is_err());
    for case in cases.get("points").unwrap().as_array().unwrap() {
        let [args, want] = case.as_array().unwrap() else { panic!() };
        let arg = |k: &str| args.get(k).and_then(|v| v.as_str());
        let groove = args.get("groove").is_some_and(|g| *g == json::Value::Bool(true));
        let got = dovetail::points(arg("grow").unwrap_or("0"), arg("face"), arg("widen").unwrap_or("0"), groove);
        let want: Vec<Vec<String>> = want.as_array().unwrap().iter().map(strings).collect();
        assert_eq!(got, want, "{args:?}");
    }
}
