//! Nodes (version 0.3, docs/NODES.md): one structure for every part.
//!
//! A node has an interface, its params, names worked out from them and
//! checks, and a body:
//!
//! - a **shape**: operations that build one solid or a compound of named
//!   pieces (what a primitive was);
//! - **children**: other nodes, each used as a *part* at values bound to the
//!   node's names, and *placed*: moved, turned about a pivot, scaled,
//!   repeated, laid in a row by a key, or present only when a value says so
//!   (what recipes, assemblies, primcad documents and groups were).
//!
//! Every number in a placement is a formula over the node's names, so a
//! node's params can move, turn and size what it holds, and `motion` can
//! play them over time. Older files are read through [`upgrade`].

pub mod build;
pub mod expand;
pub mod library;
pub mod motion;
pub mod upgrade;
mod write;

use std::sync::Arc;

use crate::expr::{self, Env, Expr, Value};
use crate::json::Value as Json;
use crate::{Check, Error, Named, Param, Prim};

pub use expand::{Affine, Expanded, Instance};
pub use motion::{Ease, Repeat as TrackRepeat, Track};
pub use write::dumps;

/// The format and version of a node file.
pub const FORMAT: &str = "primlib.node";
pub const VERSION: &str = "0.3";

/// An expression, parsed once: a number, a formula over names (a param's
/// default may start with `=`), or a text (starting with `'`).
#[derive(Debug, Clone, PartialEq)]
pub struct Formula {
    text: String,
    expr: Expr,
}

impl Formula {
    pub fn new(text: &str) -> Result<Formula, Error> {
        let body = text.strip_prefix('=').unwrap_or(text);
        let expr = match body.strip_prefix('\'') {
            Some(t) => Expr::Text(t.to_string()),
            None => expr::parse(body).map_err(|e| Error(format!("{text:?}: {e}")))?,
        };
        Ok(Formula { text: text.to_string(), expr })
    }

    /// The number `n`, written as primcad and primlib write numbers.
    pub fn number(n: f64) -> Formula {
        Formula { text: number_text(n), expr: Expr::Num(n) }
    }

    /// As written.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Its value when it reads no names: a plain number.
    pub fn constant(&self) -> Option<f64> {
        match self.expr {
            Expr::Num(n) => Some(n),
            _ => None,
        }
    }

    pub fn eval(&self, env: &Env) -> Result<Value, Error> {
        self.expr.eval(env, None).map_err(|e| Error(format!("{:?}: {e}", self.text)))
    }

    pub fn num(&self, env: &Env) -> Result<f64, Error> {
        self.expr.number(env, None).map_err(|e| Error(format!("{:?}: {e}", self.text)))
    }

    /// The names it reads, added to `out` once each.
    pub fn names(&self, out: &mut Vec<String>) {
        self.expr.names(out);
    }
}

/// `n` as text: whole numbers without a point, others as short as they
/// read back exactly.
pub fn number_text(n: f64) -> String {
    if n == n.trunc() && n.abs() < 1e15 { format!("{}", n as i64) } else { format!("{n}") }
}

/// A value as a part's value is passed on: a number exactly, a text with `'`.
pub fn value_text(v: &Value) -> String {
    match v {
        Value::Number(n) => format!("{n:?}"),
        Value::Text(t) => format!("'{t}"),
    }
}

/// A node: its interface (`head`: key, title, params, fixed and derived
/// names, checks, its own values) and its body.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// The interface; for a shape also its operations, result and piece
    /// colours (a shape *is* a primitive).
    pub head: Prim,
    pub body: Body,
    pub motion: Vec<Track>,
    /// What it is, as a number: two nodes with the same id build the same
    /// at the same values (the build cache's key).
    pub id: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Body {
    /// `head.ops` built at its names.
    Shape,
    Composite(Composite),
}

/// The parts a composite uses and where it places them.
#[derive(Debug, Clone, PartialEq)]
pub struct Composite {
    pub parts: Vec<Part>,
    pub children: Vec<Child>,
    /// The part names its formulas read (`rail_end.depth`), with their values.
    pub refs: Vec<(String, Value)>,
}

/// Where a part's node comes from.
#[derive(Debug, Clone, PartialEq)]
pub enum Source {
    /// A library key (`hybrid_case`) or a file, relative to the node's own.
    Key(String),
    /// Written out in the part.
    Inline,
}

/// A node used at values: placed by any number of children.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub name: String,
    pub node: Arc<Node>,
    pub source: Source,
    /// Its params' values, formulas over the composite's names.
    pub values: Vec<(String, Formula)>,
    /// Mirrored across the plane through its origin normal to this axis.
    pub mirror: Option<usize>,
    pub colour: Option<[f64; 3]>,
    /// The compound's pieces it takes, or all.
    pub pieces: Option<Arc<[String]>>,
    pub print: bool,
    /// The pieces it prints as, if not those it takes.
    pub prints: Option<Arc<[String]>>,
}

/// Where a child goes: scaled, turned about `pivot`, then moved by `at`.
/// `p' = R (S p - pivot) + pivot + at`, R the turns in order.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub at: [Formula; 3],
    pub turn: Vec<(usize, Formula)>,
    pub pivot: [Formula; 3],
    pub scale: [Formula; 3],
}

impl Default for Place {
    fn default() -> Place {
        let zero = || Formula::number(0.0);
        let one = || Formula::number(1.0);
        Place {
            at: [zero(), zero(), zero()],
            turn: vec![],
            pivot: [zero(), zero(), zero()],
            scale: [one(), one(), one()],
        }
    }
}

/// `count` copies, each with `index` bound to 0, 1, ….
#[derive(Debug, Clone, PartialEq)]
pub struct Repeat {
    pub count: Formula,
    pub index: String,
}

/// One piece for each letter of `key`, end to end along an axis of the
/// parent's frame from where the child's place puts the first.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub key: Formula,
    /// The axis, and whether it runs towards minus.
    pub along: (usize, bool),
    pub gap: Formula,
    /// Before the first.
    pub lead: Formula,
    /// Letter → (part, its length along the row).
    pub pieces: Vec<(char, String, Formula)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum What {
    /// One of the composite's parts, by name.
    Part(String),
    /// Children placed together, reading the same names (a group: its name
    /// isn't added to theirs).
    Group(Vec<Child>),
    Row(Box<Row>),
}

/// A part, a group or a row, placed.
#[derive(Debug, Clone, PartialEq)]
pub struct Child {
    pub name: String,
    pub what: What,
    pub place: Place,
    pub repeat: Option<Repeat>,
    /// There only while this is over 0.
    pub when: Option<Formula>,
    /// Laid out and checked, but not drawn or exported.
    pub hidden: bool,
    /// How solid it is drawn, 0 (not seen) to 1 (solid, when none): for
    /// viewing only, multiplied down to what it holds; exports and prints
    /// ignore it.
    pub opacity: Option<Formula>,
}

impl Child {
    /// A child of `what` at the origin.
    pub fn new(name: &str, what: What) -> Child {
        Child {
            name: name.to_string(),
            what,
            place: Place::default(),
            repeat: None,
            when: None,
            hidden: false,
            opacity: None,
        }
    }
}

pub(crate) fn axis(name: &str) -> Option<usize> {
    ["x", "y", "z"].iter().position(|a| *a == name)
}

pub(crate) const AXES: [&str; 3] = ["x", "y", "z"];

// -- reading ------------------------------------------------------------------------

/// Finds a part's node by key: the library's, or a file's (relative to the
/// file being read).
pub trait Resolve {
    fn resolve(&self, key: &str) -> Result<Arc<Node>, Error>;
}

fn text<'a>(v: &'a Json, key: &str, what: &str) -> Result<&'a str, Error> {
    v.get(key).and_then(Json::as_str).ok_or_else(|| Error(format!("{what}: no {key:?} text")))
}

fn opt_text(v: &Json, key: &str) -> String {
    v.get(key).and_then(Json::as_str).unwrap_or_default().to_string()
}

fn opt_list<'a>(v: &'a Json, key: &str) -> Result<&'a [Json], Error> {
    match v.get(key) {
        None | Some(Json::Null) => Ok(&[]),
        Some(l) => l.as_array().ok_or_else(|| Error(format!("{key:?} is not a list"))),
    }
}

/// A JSON number or text as an expression's text.
fn expr_text(v: &Json, what: &str) -> Result<String, Error> {
    match v {
        Json::String(s) => Ok(s.clone()),
        Json::Int(i) => Ok(i.to_string()),
        Json::Number(n) => Ok(number_text(*n)),
        _ => Err(Error(format!("{what}: {v:?} is not an expression"))),
    }
}

fn formula(v: Option<&Json>, what: &str) -> Result<Formula, Error> {
    let v = v.ok_or_else(|| Error(format!("no {what}")))?;
    Formula::new(&expr_text(v, what)?).map_err(|e| Error(format!("{what}: {e}")))
}

fn point(v: Option<&Json>, default: f64, what: &str) -> Result<[Formula; 3], Error> {
    match v {
        None | Some(Json::Null) => Ok([0, 1, 2].map(|_| Formula::number(default))),
        Some(Json::Array(a)) if a.len() == 3 => {
            let f = |i: usize| formula(Some(&a[i]), &format!("{what} {}", AXES[i]));
            Ok([f(0)?, f(1)?, f(2)?])
        }
        Some(v) => Err(Error(format!("{what}: {v:?} is not [x, y, z]"))),
    }
}

fn names_list(v: Option<&Json>, what: &str) -> Result<Option<Arc<[String]>>, Error> {
    match v {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Array(a)) => a
            .iter()
            .map(|n| n.as_str().map(String::from).ok_or_else(|| Error(format!("{what}: {n:?} is not a name"))))
            .collect::<Result<Vec<_>, _>>()
            .map(|v| Some(v.into())),
        Some(v) => Err(Error(format!("{what}: {v:?} is not a list of names"))),
    }
}

fn colour(v: Option<&Json>, what: &str) -> Result<Option<[f64; 3]>, Error> {
    match v {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Array(a)) => match a.iter().map(Json::as_f64).collect::<Option<Vec<f64>>>().as_deref() {
            Some(&[r, g, b]) if [r, g, b].iter().all(|c| (0.0..=1.0).contains(c)) => Ok(Some([r, g, b])),
            _ => Err(Error(format!("{what}: colour is not [r, g, b], each 0 to 1"))),
        },
        Some(v) => Err(Error(format!("{what}: colour {v:?}"))),
    }
}

/// `{name: expression}` in order.
fn values(v: Option<&Json>, what: &str) -> Result<Vec<(String, String)>, Error> {
    match v {
        None | Some(Json::Null) => Ok(vec![]),
        Some(Json::Object(o)) => {
            o.iter().map(|(k, v)| Ok((k.clone(), expr_text(v, &format!("{what} {k}"))?))).collect()
        }
        Some(v) => Err(Error(format!("{what}: {v:?} is not {{name: value}}"))),
    }
}

/// The interface: params, fixed and derived names, checks, own values and
/// piece colours; for a shape, its operations.
fn head(doc: &Json, shape: bool) -> Result<Prim, Error> {
    let params = opt_list(doc, "params")?
        .iter()
        .map(|p| {
            let name = text(p, "name", "a param")?.to_string();
            let default = expr_text(p.get("default").ok_or_else(|| Error(format!("{name}: no default")))?, &name)?;
            Formula::new(&default).map_err(|e| Error(format!("param {name}: {e}")))?;
            Ok(Param {
                default,
                note: opt_text(p, "note"),
                group: p.get("group").and_then(Json::as_str).map(String::from),
                first_order: p.get("first_order") == Some(&Json::Bool(true)),
                title: p.get("title").and_then(Json::as_str).map(String::from),
                name,
            })
        })
        .collect::<Result<_, Error>>()?;
    let named = |key: &str| {
        opt_list(doc, key)?
            .iter()
            .map(|d| {
                let name = text(d, "name", key)?.to_string();
                Ok(Named {
                    expr: expr_text(d.get("expr").unwrap_or(&Json::Null), &name)?,
                    note: opt_text(d, "note"),
                    name,
                })
            })
            .collect::<Result<Vec<_>, Error>>()
    };
    let checks = opt_list(doc, "checks")?
        .iter()
        .map(|c| Ok(Check { expr: text(c, "expr", "a check")?.to_string(), message: opt_text(c, "message") }))
        .collect::<Result<_, Error>>()?;
    let (ops, result) = if shape {
        let ops = opt_list(doc, "ops")?.to_vec();
        for (i, op) in ops.iter().enumerate() {
            if op.get("id").and_then(Json::as_index) != Some(i) {
                return Err(Error(format!("operation {i} has id {:?}", op.get("id"))));
            }
        }
        let result = doc.get("result").and_then(Json::as_index).filter(|&r| r < ops.len());
        (ops, result.ok_or_else(|| Error("\"result\" is not an operation".into()))?)
    } else {
        (vec![], 0)
    };
    let colours = match doc.get("colours") {
        None | Some(Json::Null) => vec![],
        Some(Json::Object(o)) => o
            .iter()
            .map(|(k, v)| Ok((k.clone(), colour(Some(v), k)?.unwrap_or_default())))
            .collect::<Result<_, Error>>()?,
        Some(_) => return Err(Error("\"colours\" is not {piece: [r, g, b]}".into())),
    };
    Ok(Prim {
        primitive: opt_text(doc, "key"),
        title: opt_text(doc, "title"),
        params,
        fixed: named("fixed")?,
        derived: named("derived")?,
        checks,
        values: values(doc.get("values"), "values")?,
        ops,
        result,
        colours,
    })
}

fn part(p: &Json, resolve: &dyn Resolve) -> Result<Part, Error> {
    let name = text(p, "name", "a part")?.to_string();
    let what = format!("part {name}");
    let (node, source) = match p.get("node") {
        Some(Json::String(key)) => {
            (resolve.resolve(key).map_err(|e| Error(format!("{what}: {e}")))?, Source::Key(key.clone()))
        }
        Some(inline @ Json::Object(_)) => {
            (Arc::new(Node::from_json(inline, resolve).map_err(|e| Error(format!("{what}: {e}")))?), Source::Inline)
        }
        _ => return Err(Error(format!("{what}: no \"node\" (a key, a file or a node)"))),
    };
    let values = values(p.get("values"), &what)?
        .into_iter()
        .map(|(k, v)| {
            if !node.head.params.iter().any(|q| q.name == k) {
                return Err(Error(format!("{what}: {} has no param {k}", node.key())));
            }
            Ok((k.clone(), Formula::new(&v).map_err(|e| Error(format!("{what}: {k}: {e}")))?))
        })
        .collect::<Result<_, Error>>()?;
    let mirror = match p.get("mirror") {
        None | Some(Json::Null) => None,
        Some(m) => Some(m.as_str().and_then(axis).ok_or_else(|| Error(format!("{what}: mirror {m:?}")))?),
    };
    Ok(Part {
        node,
        source,
        values,
        mirror,
        colour: colour(p.get("colour"), &what)?,
        pieces: names_list(p.get("pieces"), &what)?,
        print: p.get("print") == Some(&Json::Bool(true)),
        prints: names_list(p.get("prints"), &what)?,
        name,
    })
}

fn child(c: &Json, parts: &[Part]) -> Result<Child, Error> {
    let name = text(c, "name", "a child")?.to_string();
    let what = format!("child {name}");
    let has_part = |p: &str| -> Result<String, Error> {
        if parts.iter().any(|q| q.name == p) { Ok(p.to_string()) } else { Err(Error(format!("{what}: no part {p:?}"))) }
    };
    let kind = match (c.get("part"), c.get("children"), c.get("row")) {
        (Some(p), None, None) => What::Part(has_part(p.as_str().unwrap_or_default())?),
        (None, Some(Json::Array(cs)), None) => What::Group(
            cs.iter().map(|c| child(c, parts)).collect::<Result<_, _>>().map_err(|e| Error(format!("{what}: {e}")))?,
        ),
        (None, None, Some(r)) => {
            let along = text(r, "along", &what)?;
            let (neg, ax) = match along.strip_prefix('-') {
                Some(a) => (true, axis(a)),
                None => (false, axis(along)),
            };
            let pieces = match r.get("pieces") {
                Some(Json::Object(o)) => o
                    .iter()
                    .map(|(letter, piece)| {
                        let mut cs = letter.chars();
                        let (Some(l), None) = (cs.next(), cs.next()) else {
                            return Err(Error(format!("{what}: piece {letter:?} is not one letter")));
                        };
                        Ok((
                            l,
                            has_part(text(piece, "part", &what)?)?,
                            formula(piece.get("length"), "a piece's length")?,
                        ))
                    })
                    .collect::<Result<_, Error>>()?,
                _ => return Err(Error(format!("{what}: a row's pieces are {{letter: {{part, length}}}}"))),
            };
            What::Row(Box::new(Row {
                key: formula(r.get("key"), "a row's key")?,
                along: (ax.ok_or_else(|| Error(format!("{what}: along {along:?}")))?, neg),
                gap: formula(r.get("gap"), "a row's gap")?,
                lead: formula(r.get("lead"), "a row's lead")?,
                pieces,
            }))
        }
        _ => return Err(Error(format!("{what}: one of \"part\", \"children\" or \"row\""))),
    };
    let turn = opt_list(c, "turn")?
        .iter()
        .map(|t| {
            let a = t.get("axis").and_then(Json::as_str).and_then(axis);
            Ok((
                a.ok_or_else(|| Error(format!("{what}: a turn about {:?}", t.get("axis"))))?,
                formula(t.get("angle"), "a turn's angle")?,
            ))
        })
        .collect::<Result<_, Error>>()?;
    let place = Place {
        at: point(c.get("at"), 0.0, &format!("{what}: at"))?,
        turn,
        pivot: point(c.get("pivot"), 0.0, &format!("{what}: pivot"))?,
        scale: point(c.get("scale"), 1.0, &format!("{what}: scale"))?,
    };
    let repeat = match c.get("repeat") {
        None | Some(Json::Null) => None,
        Some(r) => Some(Repeat {
            count: formula(r.get("count"), "a repeat's count")?,
            index: text(r, "index", &what)?.to_string(),
        }),
    };
    let when = match c.get("when") {
        None | Some(Json::Null) => None,
        w => Some(formula(w, "when")?),
    };
    let opacity = match c.get("opacity") {
        None | Some(Json::Null) => None,
        o => Some(formula(o, "opacity")?),
    };
    Ok(Child { name, what: kind, place, repeat, when, hidden: c.get("hidden") == Some(&Json::Bool(true)), opacity })
}

impl Node {
    /// Its key (`hinge`, `hybrid_case`), or its title, or "node".
    pub fn key(&self) -> &str {
        if !self.head.primitive.is_empty() {
            &self.head.primitive
        } else if !self.head.title.is_empty() {
            &self.head.title
        } else {
            "node"
        }
    }

    pub fn composite(&self) -> Option<&Composite> {
        match &self.body {
            Body::Composite(c) => Some(c),
            Body::Shape => None,
        }
    }

    /// A node document (version 0.3; a `use` document is the node it uses,
    /// at its values), parts' nodes found by `resolve`.
    pub fn from_json(doc: &Json, resolve: &dyn Resolve) -> Result<Node, Error> {
        if doc.as_object().is_none() {
            return Err(Error("a node is an object".into()));
        }
        if let Some(key) = doc.get("use").and_then(Json::as_str) {
            let used = resolve.resolve(key)?;
            let mut node = (*used).clone();
            let given = values(doc.get("values"), "values")?;
            for (k, _) in &given {
                if !node.head.params.iter().any(|p| p.name == *k) {
                    return Err(Error(format!("{key} has no param {k}")));
                }
            }
            node.head.values.retain(|(k, _)| !given.iter().any(|(g, _)| g == k));
            node.head.values.extend(given);
            if let Some(t) = doc.get("title").and_then(Json::as_str) {
                node.head.title = t.to_string();
            }
            return Ok(node);
        }
        let shape = doc.get("ops").is_some();
        if shape && (doc.get("parts").is_some() || doc.get("children").is_some()) {
            return Err(Error("a node has operations or children, not both".into()));
        }
        let head = head(doc, shape)?;
        let body = if shape {
            Body::Shape
        } else {
            let parts = opt_list(doc, "parts")?.iter().map(|p| part(p, resolve)).collect::<Result<Vec<_>, _>>()?;
            for (i, p) in parts.iter().enumerate() {
                if parts[..i].iter().any(|q| q.name == p.name) {
                    return Err(Error(format!("two parts named {}", p.name)));
                }
            }
            let children = opt_list(doc, "children")?.iter().map(|c| child(c, &parts)).collect::<Result<_, _>>()?;
            Body::Composite(Composite { parts, children, refs: vec![] })
        };
        let motion = opt_list(doc, "motion")?.iter().map(Track::from_json).collect::<Result<_, _>>()?;
        let mut node = Node { head, body, motion, id: 0 };
        node.refs()?;
        node.id = node.content_id();
        Ok(node)
    }

    /// Its text as a node document.
    pub fn to_text(&self) -> String {
        dumps(&self.to_json())
    }

    /// A number for what it builds: its text, hashed.
    fn content_id(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.to_text().hash(&mut h);
        h.finish()
    }

    /// Every name at `values` over its own, over the defaults (with the
    /// part names it reads).
    pub fn names(&self, values: &[(String, String)]) -> Result<Env, Error> {
        let mut env = Env::new();
        if let Body::Composite(c) = &self.body {
            for (n, v) in &c.refs {
                env.set_value(n, v.clone());
            }
        }
        self.head.names_from(values, env)
    }

    /// The part names its formulas read (`rail_end.depth`), from each part's
    /// definition at what the part doesn't bind.
    fn refs(&mut self) -> Result<(), Error> {
        let Body::Composite(c) = &self.body else { return Ok(()) };
        let mut read: Vec<String> = vec![];
        let mut add = |f: &Formula| {
            let mut ns = vec![];
            f.names(&mut ns);
            for n in ns {
                if n.contains('.') && !read.contains(&n) {
                    read.push(n);
                }
            }
        };
        for t in self
            .head
            .params
            .iter()
            .map(|p| &p.default)
            .chain(self.head.fixed.iter().chain(&self.head.derived).map(|d| &d.expr))
        {
            if let Ok(f) = Formula::new(t) {
                add(&f);
            }
        }
        for ch in &self.head.checks {
            if let Ok(f) = Formula::new(&ch.expr) {
                add(&f);
            }
        }
        for p in &c.parts {
            p.values.iter().for_each(|(_, f)| add(f));
        }
        fn walk(cs: &[Child], add: &mut dyn FnMut(&Formula)) {
            for c in cs {
                c.place.at.iter().chain(&c.place.pivot).chain(&c.place.scale).for_each(&mut *add);
                c.place.turn.iter().for_each(|(_, f)| add(f));
                if let Some(r) = &c.repeat {
                    add(&r.count);
                }
                if let Some(w) = &c.when {
                    add(w);
                }
                if let Some(o) = &c.opacity {
                    add(o);
                }
                match &c.what {
                    What::Group(cs) => walk(cs, add),
                    What::Row(r) => {
                        [&r.key, &r.gap, &r.lead].into_iter().for_each(&mut *add);
                        r.pieces.iter().for_each(|(_, _, l)| add(l));
                    }
                    What::Part(_) => {}
                }
            }
        }
        walk(&c.children, &mut add);
        let refs = read.iter().map(|n| c.part_ref(n).map(|v| (n.clone(), v))).collect::<Result<_, _>>()?;
        if let Body::Composite(c) = &mut self.body {
            c.refs = refs;
        }
        Ok(())
    }
}

impl Composite {
    pub fn part(&self, name: &str) -> Option<&Part> {
        self.parts.iter().find(|p| p.name == name)
    }

    /// `part.name`: the name as the part's node gives it at what the part
    /// doesn't bind; through a composite part, `part.its_part.name`. One that
    /// depends on a value the part binds is refused: it would differ from the
    /// part as built.
    pub fn part_ref(&self, rf: &str) -> Result<Value, Error> {
        let (head, rest) = rf.split_once('.').ok_or_else(|| Error(format!("{rf}: not a part's name")))?;
        let part = self.part(head).ok_or_else(|| Error(format!("{rf}: no part {head}")))?;
        if rest.contains('.') {
            let inner = part.node.composite().ok_or_else(|| Error(format!("{rf}: part {head} is a shape")))?;
            return inner.part_ref(rest).map_err(|e| Error(format!("{head}.{}", e.0)));
        }
        let h = &part.node.head;
        let declared = |n: &str| {
            h.params
                .iter()
                .find(|p| p.name == n)
                .map(|p| p.default.as_str())
                .or_else(|| h.fixed.iter().chain(&h.derived).find(|d| d.name == n).map(|d| d.expr.as_str()))
        };
        if declared(rest).is_none() {
            return Err(Error(format!("{rf}: {} has no {rest}", part.node.key())));
        }
        let (mut seen, mut todo) = (Vec::<String>::new(), vec![rest.to_string()]);
        while let Some(n) = todo.pop() {
            if seen.contains(&n) {
                continue;
            }
            if part.values.iter().any(|(k, _)| *k == n) {
                return Err(Error(format!("{rf}: it depends on {n}, which part {head} binds")));
            }
            if let Some(f) = declared(&n).and_then(|t| Formula::new(t).ok()) {
                f.names(&mut todo);
            }
            seen.push(n);
        }
        part.node.names(&[])?.get(rest).cloned().ok_or_else(|| Error(format!("{rf}: no value")))
    }
}

#[cfg(test)]
mod tests;
