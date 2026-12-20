//! Recipes and assemblies declared in Rust (primlib's `primlib/recipe.py`):
//! reusable patterns of primitives (a row of pieces by key, a length filled,
//! a series, a mirrored pair), each with its own parameters and checks, like
//! a primitive's. An assembly is a recipe whose parts may be recipes or
//! assemblies, and which can turn what a joint holds (a lid on its hinges).
//!
//! A composite declares `parts` (a primitive at values bound to its names,
//! maybe mirrored) and places them through a [`Placer`]. [`record_composite`]
//! writes it as a `.prim` document of version 2, with the documents its parts
//! use inside it: the same file the Python writes. Reading and laying one out
//! is [`crate::recipe`]'s.

use crate::json::Value as Json;
use crate::primitive::Primitive;
use crate::record::{Exprs, record};
use crate::{Check, Error, FORMAT, Named, Param};

/// The version of a recipe's or an assembly's file.
pub const COMPOSITE_VERSION: i64 = 2;

const AXES: [&str; 3] = ["x", "y", "z"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Its parts are primitives.
    Recipe,
    /// Its parts may be recipes or assemblies too.
    Assembly,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Recipe => "recipe",
            Kind::Assembly => "assembly",
        }
    }
}

/// A primitive (or, in an assembly, a recipe or assembly) at values bound
/// to the composite's names (`recipe.Part`).
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub name: String,
    /// The key of what it is.
    pub primitive: String,
    /// param → expression; unbound params keep their defaults.
    pub bind: Vec<(String, String)>,
    /// "x", "y" or "z": mirrored across the plane through its origin normal
    /// to that axis.
    pub mirror: Option<String>,
    /// (r, g, b), 0 to 1.
    pub colour: Option<[f64; 3]>,
    /// The compound's pieces to take (a hinge's `side_a`), or all.
    pub pieces: Option<Vec<String>>,
    /// On the print list.
    pub to_print: bool,
    /// The compound's pieces it prints as, if not those it takes.
    pub prints: Option<Vec<String>>,
}

/// A part: `primitive` with `bind`. Chain `.mirror`, `.colour`, `.pieces`,
/// `.print` for the rest.
pub fn part(name: &str, primitive: &str, bind: &[(&str, &str)]) -> Part {
    Part {
        name: name.into(),
        primitive: primitive.into(),
        bind: bind.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        mirror: None,
        colour: None,
        pieces: None,
        to_print: false,
        prints: None,
    }
}

impl Part {
    pub fn mirror(self, axis: &str) -> Part {
        Part { mirror: Some(axis.into()), ..self }
    }
    pub fn colour(self, rgb: [f64; 3]) -> Part {
        Part { colour: Some(rgb), ..self }
    }
    pub fn pieces(self, names: &[&str]) -> Part {
        Part { pieces: Some(names.iter().map(|s| s.to_string()).collect()), ..self }
    }
    pub fn print(self) -> Part {
        Part { to_print: true, ..self }
    }
    /// On the print list as these pieces of its compound (a hinge placed in
    /// halves prints whole).
    pub fn prints(self, names: &[&str]) -> Part {
        Part { to_print: true, prints: Some(names.iter().map(|s| s.to_string()).collect()), ..self }
    }
}

/// The quarter and half turns `facing` tries, in its order.
const QUARTERS: [(&str, &str); 9] = [
    ("x", "90"),
    ("x", "-90"),
    ("x", "180"),
    ("y", "90"),
    ("y", "-90"),
    ("y", "180"),
    ("z", "90"),
    ("z", "-90"),
    ("z", "180"),
];

type Exact = [[i32; 3]; 3];

/// A quarter or half turn about `axis`, anticlockwise seen from its + end.
fn quarter(axis: &str, angle: &str) -> Exact {
    let (c, s) = match angle {
        "90" => (0, 1),
        "-90" => (0, -1),
        _ => (-1, 0),
    };
    match axis {
        "x" => [[1, 0, 0], [0, c, -s], [0, s, c]],
        "y" => [[c, 0, s], [0, 1, 0], [-s, 0, c]],
        _ => [[c, -s, 0], [s, c, 0], [0, 0, 1]],
    }
}

fn direction(d: &str) -> Option<[i32; 3]> {
    let k = match d.as_bytes().first() {
        Some(b'+') => 1,
        Some(b'-') => -1,
        _ => return None,
    };
    let i = ["x", "y", "z"].iter().position(|a| *a == &d[1..])?;
    let mut v = [0; 3];
    v[i] = k;
    Some(v)
}

/// The turns that point a part's own +z along `z` and its own +x along `x`,
/// each a direction of the box (`"+x"`, `"-y"`, ...): the first of no turn,
/// one, then two, each a quarter or half turn about x, y then z (the
/// Python's `facing` finds the same).
pub fn facing(z: &str, x: &str) -> Result<Vec<(&'static str, &'static str)>, Error> {
    let refused = || Error(format!("facing {z}, {x}: two directions across each other, as +x and -z"));
    let (want_z, want_x) = (direction(z).ok_or_else(refused)?, direction(x).ok_or_else(refused)?);
    if z[1..] == x[1..] {
        return Err(refused());
    }
    let mut tries: Vec<Vec<(&'static str, &'static str)>> = vec![vec![]];
    tries.extend(QUARTERS.iter().map(|q| vec![*q]));
    tries.extend(QUARTERS.iter().flat_map(|q| QUARTERS.iter().map(move |s| vec![*q, *s])));
    for seq in tries {
        let mut m: Exact = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
        for (axis, angle) in &seq {
            let t = quarter(axis, angle);
            m = [0, 1, 2].map(|i| [0, 1, 2].map(|j| (0..3).map(|k| t[i][k] * m[k][j]).sum()));
        }
        if [0, 1, 2].map(|i| m[i][2]) == want_z && [0, 1, 2].map(|i| m[i][0]) == want_x {
            return Ok(seq);
        }
    }
    unreachable!("every quarter-turn rotation is two turns or fewer")
}

/// A recipe or an assembly.
pub trait Composite: Sync {
    fn key(&self) -> &'static str;
    fn title(&self) -> &'static str;
    fn kind(&self) -> Kind {
        Kind::Recipe
    }
    fn params(&self) -> Vec<Param>;
    /// Titles for its params on screen (param, title). Given to its node
    /// only, not to the files the Python reads.
    fn titles(&self) -> &'static [(&'static str, &'static str)] {
        &[]
    }
    fn fixed(&self) -> Vec<Named> {
        vec![]
    }
    fn derived(&self) -> Vec<Named> {
        vec![]
    }
    fn checks(&self) -> Vec<Check> {
        vec![]
    }
    /// The longest key, and the most a series holds, in FreeCAD.
    fn slots(&self) -> i64 {
        8
    }
    fn parts(&self) -> Vec<Part>;
    /// Its definition's version, as a primitive's (`Primitive::version`).
    fn version(&self) -> i64 {
        1
    }
    /// Places the parts; returns the placement that is the result.
    fn place(&self, r: &mut Placer) -> Result<usize, Error>;
}

impl std::fmt::Debug for dyn Composite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Composite({})", self.key())
    }
}

/// Anything a part can be, by key.
#[derive(Debug, Clone, Copy)]
pub enum Document {
    Primitive(&'static dyn Primitive),
    Composite(&'static dyn Composite),
}

/// The primitive, recipe or assembly `key`.
pub fn document(key: &str) -> Option<Document> {
    if let Some(p) = crate::primitives::get(key) {
        return Some(Document::Primitive(p));
    }
    crate::recipes::get(key).or_else(|| crate::assemblies::get(key)).map(Document::Composite)
}

fn s(v: impl Into<String>) -> Json {
    Json::String(v.into())
}

fn obj(fields: Vec<(&str, Json)>) -> Json {
    Json::Object(fields.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn turns(turn: &[(&str, &str)]) -> Result<Json, Error> {
    let mut out = vec![];
    for &(axis, angle) in turn {
        if !AXES.contains(&axis) {
            return Err(Error(format!("a turn about {axis:?}: x, y or z")));
        }
        out.push(obj(vec![("axis", s(axis)), ("angle", s(angle))]));
    }
    Ok(Json::Array(out))
}

fn at(at: impl Exprs) -> Result<Json, Error> {
    let v = at.exprs();
    if v.len() != 3 {
        return Err(Error(format!("a place is (x, y, z), not {v:?}")));
    }
    Ok(Json::Array(v.into_iter().map(Json::String).collect()))
}

/// Records placements as a composite's `place` list; each returns its id.
#[derive(Debug)]
pub struct Placer {
    parts: Vec<String>,
    nodes: Vec<Json>,
}

impl Placer {
    fn node(&mut self, op: &str, name: Option<&str>, fields: Vec<(&str, Json)>) -> usize {
        let id = self.nodes.len();
        let mut all = vec![("id", Json::Int(id as i64)), ("op", s(op)), ("name", name.map_or(Json::Null, s))];
        all.extend(fields);
        self.nodes.push(obj(all));
        id
    }

    fn part(&self, part: &str) -> Result<Json, Error> {
        if !self.parts.iter().any(|p| p == part) {
            return Err(Error(format!("no part {part:?}")));
        }
        Ok(s(part))
    }

    /// `part` turned by `turn` ((axis, angle), ...: in order, about its own
    /// origin), then put at `at`.
    pub fn instance(&mut self, name: &str, part: &str, at_: impl Exprs, turn: &[(&str, &str)]) -> Result<usize, Error> {
        let fields = vec![("part", self.part(part)?), ("at", at(at_)?), ("turn", turns(turn)?)];
        Ok(self.node("instance", Some(name), fields))
    }

    /// Pieces end to end by `key`: each letter a piece of `pieces` (letter,
    /// part, length), along `along` ("x", "-y", ...) from `at`, `lead` before
    /// the first and `gap` between them, each piece turned by `turn`.
    #[allow(clippy::too_many_arguments)]
    pub fn row(
        &mut self,
        name: &str,
        key: &str,
        pieces: &[(&str, &str, &str)],
        at_: impl Exprs,
        along: &str,
        gap: &str,
        lead: &str,
        turn: &[(&str, &str)],
    ) -> Result<usize, Error> {
        if !AXES.contains(&along.trim_start_matches('-')) {
            return Err(Error(format!("along {along:?}: x, y or z, or -x, -y or -z")));
        }
        if pieces.iter().any(|(c, ..)| c.chars().count() != 1) {
            return Err(Error("a row's pieces are single letters".into()));
        }
        let mut ps = vec![];
        for &(c, p, n) in pieces {
            ps.push((c.to_string(), obj(vec![("part", self.part(p)?), ("length", s(n))])));
        }
        let fields = vec![
            ("key", s(key)),
            ("pieces", Json::Object(ps)),
            ("at", at(at_)?),
            ("along", s(along)),
            ("gap", s(gap)),
            ("lead", s(lead)),
            ("turn", turns(turn)?),
        ];
        Ok(self.node("row", Some(name), fields))
    }

    /// `item(i)` placed for i = 0 .. count - 1: it is called once with the
    /// name `i`, and its placements may use it.
    pub fn series(
        &mut self,
        name: &str,
        count: &str,
        item: impl FnOnce(&mut Self, &str) -> Result<usize, Error>,
    ) -> Result<usize, Error> {
        let item = item(self, "i")?;
        let fields = vec![("count", s(count)), ("index", s("i")), ("item", Json::Int(item as i64))];
        Ok(self.node("series", Some(name), fields))
    }

    /// `then` if `guard` is over 0, else `otherwise` (or nothing).
    pub fn choose(&mut self, guard: &str, then: usize, otherwise: Option<usize>) -> usize {
        let otherwise = otherwise.map_or(Json::Null, |o| Json::Int(o as i64));
        self.node("choose", None, vec![("guard", s(guard)), ("then", Json::Int(then as i64)), ("otherwise", otherwise)])
    }

    pub fn group(&mut self, name: &str, of: &[usize]) -> usize {
        let of = Json::Array(of.iter().map(|&i| Json::Int(i as i64)).collect());
        self.node("group", Some(name), vec![("of", of)])
    }

    /// `base`'s placements turned (about the origin) and moved.
    pub fn move_(&mut self, name: &str, base: usize, by: impl Exprs, turn: &[(&str, &str)]) -> Result<usize, Error> {
        let fields = vec![("base", Json::Int(base as i64)), ("by", at(by)?), ("turn", turns(turn)?)];
        Ok(self.node("move", Some(name), fields))
    }

    /// `base`'s placements turned by `angle` (a parameter that opens it)
    /// about the line through `at` along `axis`.
    pub fn joint(&mut self, name: &str, base: usize, at_: impl Exprs, axis: &str, angle: &str) -> Result<usize, Error> {
        if !AXES.contains(&axis) {
            return Err(Error(format!("a joint about {axis:?}: x, y or z")));
        }
        let fields = vec![("base", Json::Int(base as i64)), ("at", at(at_)?), ("axis", s(axis)), ("angle", s(angle))];
        Ok(self.node("joint", Some(name), fields))
    }
}

/// The names of a primitive document's compound pieces, or none if its
/// result isn't a compound. A choice between compounds has the pieces both
/// have, from the first, in order (a hinge's side_a, side_b and pins, single
/// or dual): those are at the same places whichever is built.
pub fn compound_pieces(doc: &Json) -> Vec<String> {
    let ops = doc.get("ops").and_then(Json::as_array).unwrap_or_default();
    pieces_of(ops, doc.get("result"))
}

/// The compound pieces of operation `at` (an id) in `ops`, as `compound_pieces`.
fn pieces_of(ops: &[Json], at: Option<&Json>) -> Vec<String> {
    let op = at.and_then(Json::as_index).and_then(|r| ops.get(r));
    match op.and_then(|o| o.get("op")).and_then(Json::as_str) {
        Some("choose") => {
            let o = op.unwrap();
            let a = pieces_of(ops, o.get("then"));
            let b = pieces_of(ops, o.get("otherwise"));
            a.into_iter().zip(b).take_while(|(x, y)| x == y).map(|(x, _)| x).collect()
        }
        Some("compound") => op
            .unwrap()
            .get("of")
            .and_then(Json::as_array)
            .unwrap_or_default()
            .iter()
            .filter_map(|i| i.as_index().and_then(|i| ops.get(i)))
            .filter_map(|o| o.get("name").and_then(Json::as_str).map(String::from))
            .collect(),
        _ => vec![],
    }
}

fn declared(
    params: Vec<Param>,
    fixed: Vec<Named>,
    derived: Vec<Named>,
    checks: Vec<Check>,
) -> [(&'static str, Json); 4] {
    let named = |ds: Vec<Named>| {
        Json::Array(
            ds.into_iter().map(|d| obj(vec![("name", s(d.name)), ("expr", s(d.expr)), ("note", s(d.note))])).collect(),
        )
    };
    let params = params
        .into_iter()
        .map(|q| {
            let group = q.group.map_or(Json::Null, s);
            let mut fields =
                vec![("name", s(q.name)), ("default", s(q.default)), ("note", s(q.note)), ("group", group)];
            if q.first_order {
                fields.push(("first_order", Json::Bool(true)));
            }
            obj(fields)
        })
        .collect();
    let checks = checks.into_iter().map(|c| obj(vec![("expr", s(c.expr)), ("message", s(c.message))])).collect();
    [
        ("params", Json::Array(params)),
        ("fixed", named(fixed)),
        ("derived", named(derived)),
        ("checks", Json::Array(checks)),
    ]
}

/// Recipe or assembly `c` as a `.prim` document of its kind, with the
/// documents its parts use (primitives at their defaults, recipes and
/// assemblies recorded in turn) inside it (`recipe.record_recipe`).
pub fn record_composite(c: &dyn Composite) -> Result<Json, Error> {
    let parts = c.parts();
    let mut uses: Vec<(String, Json)> = vec![];
    for p in &parts {
        let what = format!("part {}", p.name);
        let doc = document(&p.primitive)
            .ok_or_else(|| Error(format!("{what}: no primitive, recipe or assembly {:?}", p.primitive)))?;
        if !uses.iter().any(|(k, _)| *k == p.primitive) {
            let used = match doc {
                Document::Primitive(prim) => record(prim)?,
                Document::Composite(sub) => record_composite(sub)?,
            };
            uses.push((p.primitive.clone(), used));
        }
        let used = &uses.iter().find(|(k, _)| *k == p.primitive).expect("just added").1;
        let names: Vec<&str> = used
            .get("params")
            .and_then(Json::as_array)
            .unwrap_or_default()
            .iter()
            .filter_map(|q| q.get("name").and_then(Json::as_str))
            .collect();
        let mut unknown: Vec<&str> = p.bind.iter().map(|(k, _)| k.as_str()).filter(|k| !names.contains(k)).collect();
        if !unknown.is_empty() {
            unknown.sort();
            return Err(Error(format!("{what}: {} has no {}", p.primitive, unknown.join(", "))));
        }
        if let Some(m) = &p.mirror
            && !AXES.contains(&m.as_str())
        {
            return Err(Error(format!("{what}: mirror {m:?}")));
        }
        if matches!(doc, Document::Composite(_)) && (p.mirror.is_some() || p.pieces.is_some()) {
            return Err(Error(format!("{what}: only a primitive is mirrored or taken in pieces")));
        }
        if let Some(pieces) = &p.pieces {
            let have = compound_pieces(used);
            let mut missing: Vec<&str> =
                pieces.iter().map(String::as_str).filter(|n| !have.iter().any(|h| h == n)).collect();
            if !missing.is_empty() {
                missing.sort();
                return Err(Error(format!("{what}: {} has no piece {}", p.primitive, missing.join(", "))));
            }
        }
    }
    let mut r = Placer { parts: parts.iter().map(|p| p.name.clone()).collect(), nodes: vec![] };
    let result = c.place(&mut r)?;
    if c.kind() == Kind::Assembly {
        crate::recipe::rigid(&r.nodes)?;
    }
    let parts_json = parts
        .into_iter()
        .map(|p| {
            let bind = Json::Object(p.bind.into_iter().map(|(k, v)| (k, Json::String(v))).collect());
            let colour = p.colour.map_or(Json::Null, |rgb| Json::Array(rgb.iter().map(|&v| Json::Number(v)).collect()));
            let pieces = p.pieces.map_or(Json::Null, |ps| Json::Array(ps.into_iter().map(Json::String).collect()));
            let mut fields = vec![
                ("name", s(p.name)),
                ("primitive", s(p.primitive)),
                ("bind", bind),
                ("mirror", p.mirror.map_or(Json::Null, s)),
                ("colour", colour),
                ("pieces", pieces),
                ("print", Json::Bool(p.to_print)),
            ];
            if let Some(ps) = p.prints {
                fields.push(("prints", Json::Array(ps.into_iter().map(Json::String).collect())));
            }
            obj(fields)
        })
        .collect();
    let mut fields = vec![
        ("format", s(FORMAT)),
        ("version", Json::Int(COMPOSITE_VERSION)),
        ("kind", s(c.kind().name())),
        ("primitive", s(c.key())),
        ("title", s(c.title())),
    ];
    fields.extend(declared(c.params(), c.fixed(), c.derived(), c.checks()));
    fields.extend([
        ("slots", Json::Int(c.slots())),
        ("parts", Json::Array(parts_json)),
        ("place", Json::Array(r.nodes)),
        ("result", Json::Int(result as i64)),
        ("uses", Json::Object(uses)),
        ("motion", Json::Array(vec![])),
    ]);
    let doc = obj(fields);
    // Each part name it reads is there, and not bound (`Recipe::part_ref`).
    crate::recipe::Recipe::from_json(&doc, c.kind() == Kind::Assembly)?;
    Ok(doc)
}
