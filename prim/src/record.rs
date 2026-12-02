//! The Builder: a primitive's operations kept as a tree of nodes, every
//! size an expression over the primitive's own names, written as `.prim`
//! (docs/FORMAT.md). The Python's record target (`primlib/targets/record.py`)
//! does the same, and the two must write the same file.
//!
//! Each operation is a node `{"id": n, "op": "box", "name": ..., ...}`; an
//! argument that is another operation is its id.

use std::fmt::Display;

use crate::json::Value as Json;
use crate::primitive::{Names, Primitive, expand, nested, wall_profile};
use crate::{Error, FORMAT};

/// The version of a primitive's file.
pub const PRIMITIVE_VERSION: i64 = 1;

/// An operation's result: its id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node(pub usize);

/// Points of a profile: (a, b) or (a, b, radius), each an expression.
pub type Points = Vec<Vec<String>>;

/// Points of expressions: `pts![(a, b), (c, d, r)]`, each anything that
/// displays as an expression.
#[macro_export]
macro_rules! pts {
    ($(($($e:expr),+ $(,)?)),* $(,)?) => {
        vec![$(vec![$($e.to_string()),+]),*]
    };
}

/// Several expressions: a span (from, to), a centre, a point.
pub trait Exprs {
    fn exprs(self) -> Vec<String>;
}

impl<A: Display, B: Display> Exprs for (A, B) {
    fn exprs(self) -> Vec<String> {
        vec![self.0.to_string(), self.1.to_string()]
    }
}

impl<A: Display, B: Display, C: Display> Exprs for (A, B, C) {
    fn exprs(self) -> Vec<String> {
        vec![self.0.to_string(), self.1.to_string(), self.2.to_string()]
    }
}

impl<T: Display> Exprs for Vec<T> {
    fn exprs(self) -> Vec<String> {
        self.into_iter().map(|e| e.to_string()).collect()
    }
}

fn s(v: impl Into<String>) -> Json {
    Json::String(v.into())
}

fn list(v: Vec<String>) -> Json {
    Json::Array(v.into_iter().map(Json::String).collect())
}

fn id(n: Node) -> Json {
    Json::Int(n.0 as i64)
}

fn ids(ns: &[Node]) -> Json {
    Json::Array(ns.iter().map(|&n| id(n)).collect())
}

fn obj(fields: Vec<(&str, Json)>) -> Json {
    Json::Object(fields.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// Where a primitive's build makes its operations.
#[derive(Debug)]
pub struct Builder<'a> {
    nodes: &'a mut Vec<Json>,
    /// The outermost primitive's name: node names are relative to it.
    root: &'a str,
    /// This primitive's name: `{root}_{suffix}` for a nested part.
    name: String,
    env: Names,
}

impl<'a> Builder<'a> {
    /// A builder for the primitive `root`, its names as themselves.
    pub fn new(nodes: &'a mut Vec<Json>, root: &'a str, env: Names) -> Builder<'a> {
        Builder { nodes, root, name: root.to_string(), env }
    }

    /// This primitive's names and what each stands for.
    pub fn names(&self) -> &Names {
        &self.env
    }

    /// A node named as FreeCAD would name its object, less the primitive's
    /// own name: a nested part's operations keep the part's name. An empty
    /// `suffix` is no name of its own. A choice, move or turn is `unnamed`
    /// (a file can't name one), nested or not.
    fn node(&mut self, op: &str, suffix: &str, unnamed: bool, args: Vec<(&str, Json)>) -> Node {
        let node = Node(self.nodes.len());
        let part = self.name[self.root.len()..].trim_start_matches('_');
        let name = [part, suffix].iter().filter(|n| !n.is_empty()).copied().collect::<Vec<_>>().join("_");
        let name = if unnamed || name.is_empty() { Json::Null } else { s(name) };
        let mut fields = vec![("id", id(node)), ("op", s(op)), ("name", name)];
        fields.extend(args);
        self.nodes.push(obj(fields));
        node
    }

    fn named(&mut self, op: &str, suffix: &str, args: Vec<(&str, Json)>) -> Node {
        self.node(op, suffix, false, args)
    }

    /// An expression as the file holds it. In a part nested in another, each
    /// of its names is the outer expression it is bound to: the file holds
    /// the outer primitive's names only.
    pub fn x(&self, expr: impl Display) -> String {
        let e = expr.to_string();
        if self.name == self.root {
            return e;
        }
        // A name bound to itself stays (a part's text may be in the outer names already).
        let rebound = Names(
            self.env.0.iter().filter(|(k, v)| v.trim_matches(|c| matches!(c, '(' | ')' | ' ')) != k).cloned().collect(),
        );
        expand(&e, &rebound)
    }

    fn xs(&self, e: impl Exprs) -> Json {
        list(e.exprs().iter().map(|e| self.x(e)).collect())
    }

    fn pts(&self, pts: &Points) -> Json {
        Json::Array(pts.iter().map(|p| list(p.iter().map(|e| self.x(e)).collect())).collect())
    }

    // -- solids ---------------------------------------------------------------

    /// A box spanning `x`, `y` and `z`.
    pub fn box_(&mut self, suffix: &str, x: impl Exprs, y: impl Exprs, z: impl Exprs) -> Node {
        let args = vec![("x", self.xs(x)), ("y", self.xs(y)), ("z", self.xs(z))];
        self.named("box", suffix, args)
    }

    /// Everything beyond the plane `normal · p = d`, as a cube `size` across.
    pub fn beyond(&mut self, suffix: &str, normal: [f64; 3], d: impl Display, size: impl Display) -> Node {
        let args = vec![
            ("normal", Json::Array(normal.iter().map(|&v| Json::Number(v)).collect())),
            ("d", s(self.x(d))),
            ("size", s(self.x(size))),
        ];
        self.named("beyond", suffix, args)
    }

    pub fn cylinder(
        &mut self,
        suffix: &str,
        axis: &str,
        centre: impl Exprs,
        r: impl Display,
        span: impl Exprs,
    ) -> Node {
        let args = vec![("axis", s(axis)), ("centre", self.xs(centre)), ("r", s(self.x(r))), ("span", self.xs(span))];
        self.named("cylinder", suffix, args)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn cone(
        &mut self,
        suffix: &str,
        axis: &str,
        centre: impl Exprs,
        r1: impl Display,
        r2: impl Display,
        span: impl Exprs,
    ) -> Node {
        let args = vec![
            ("axis", s(axis)),
            ("centre", self.xs(centre)),
            ("r1", s(self.x(r1))),
            ("r2", s(self.x(r2))),
            ("span", self.xs(span)),
        ];
        self.named("cone", suffix, args)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn slot(
        &mut self,
        suffix: &str,
        axis: &str,
        centre: impl Exprs,
        r: impl Display,
        along: &str,
        travel: impl Display,
        span: impl Exprs,
    ) -> Node {
        let args = vec![
            ("axis", s(axis)),
            ("centre", self.xs(centre)),
            ("r", s(self.x(r))),
            ("along", s(along)),
            ("travel", s(self.x(travel))),
            ("span", self.xs(span)),
        ];
        self.named("slot", suffix, args)
    }

    pub fn sector(
        &mut self,
        suffix: &str,
        r: impl Display,
        span: impl Exprs,
        start: impl Display,
        angle: impl Display,
    ) -> Node {
        let args = vec![
            ("r", s(self.x(r))),
            ("span", self.xs(span)),
            ("start", s(self.x(start))),
            ("angle", s(self.x(angle))),
        ];
        self.named("sector", suffix, args)
    }

    /// A cone's sector: as [`sector`](Self::sector), radius `r1` at span[0]
    /// and `r2` at span[1] (either 0).
    #[allow(clippy::too_many_arguments)]
    pub fn cone_sector(
        &mut self,
        suffix: &str,
        r1: impl Display,
        r2: impl Display,
        span: impl Exprs,
        start: impl Display,
        angle: impl Display,
    ) -> Node {
        let args = vec![
            ("r", s(self.x(r1))),
            ("span", self.xs(span)),
            ("start", s(self.x(start))),
            ("angle", s(self.x(angle))),
            ("r2", s(self.x(r2))),
        ];
        self.named("sector", suffix, args)
    }

    pub fn polygon(&mut self, suffix: &str, sides: i64, r: impl Display, span: impl Exprs) -> Node {
        let args = vec![("sides", Json::Int(sides)), ("r", s(self.x(r))), ("span", self.xs(span))];
        self.named("polygon", suffix, args)
    }

    pub fn sphere(&mut self, suffix: &str, centre: impl Exprs, r: impl Display) -> Node {
        let args = vec![("centre", self.xs(centre)), ("r", s(self.x(r)))];
        self.named("sphere", suffix, args)
    }

    // -- from profiles ------------------------------------------------------

    pub fn prism(&mut self, suffix: &str, pts: &Points, plane: &str, span: impl Exprs) -> Node {
        let args = vec![("points", self.pts(pts)), ("plane", s(plane)), ("span", self.xs(span))];
        self.named("prism", suffix, args)
    }

    /// A ruled loft through `sections`, each (points, at).
    pub fn loft(&mut self, suffix: &str, sections: &[(Points, String)], plane: &str) -> Node {
        let secs = sections.iter().map(|(p, at)| obj(vec![("points", self.pts(p)), ("at", s(self.x(at)))])).collect();
        let args = vec![("plane", s(plane)), ("ruled", Json::Bool(true)), ("sections", Json::Array(secs))];
        self.named("loft", suffix, args)
    }

    pub fn revolve(&mut self, suffix: &str, pts: &Points, span: impl Exprs) -> Node {
        let args = vec![("points", self.pts(pts)), ("span", self.xs(span))];
        self.named("revolve", suffix, args)
    }

    /// A Revolved primitive's result: its walls' profile, all the way round.
    pub fn revolved(&mut self, outer: Points, inner: Option<Points>) -> Node {
        let profile = wall_profile(outer, inner);
        self.revolve("", &profile, ("0", "360"))
    }

    /// A loft about z through `sections`, each (points, angle).
    pub fn loft_about(&mut self, suffix: &str, sections: &[(Points, String)]) -> Node {
        let secs = sections.iter().map(|(p, a)| obj(vec![("points", self.pts(p)), ("angle", s(self.x(a)))])).collect();
        self.named("loft_about", suffix, vec![("sections", Json::Array(secs))])
    }

    #[allow(clippy::too_many_arguments)]
    pub fn shapestring(
        &mut self,
        suffix: &str,
        string: impl Display,
        font: impl Display,
        size: impl Display,
        at: impl Exprs,
        justify: impl Display,
    ) -> Node {
        let args = vec![
            ("string", s(self.x(string))),
            ("font", s(self.x(font))),
            ("size", s(self.x(size))),
            ("at", self.xs(at)),
            ("justify", s(self.x(justify))),
        ];
        self.named("text", suffix, args)
    }

    pub fn extrude(&mut self, suffix: &str, base: Node, length: impl Display, z: Option<&str>) -> Node {
        let z = z.map_or(Json::Null, |z| s(self.x(z)));
        let args = vec![("base", id(base)), ("length", s(self.x(length))), ("z", z)];
        self.named("extrude", suffix, args)
    }

    // -- patterns -----------------------------------------------------------

    /// `count` copies of `base` along `axis`, from `start`, `step` apart.
    pub fn array(
        &mut self,
        suffix: &str,
        base: Node,
        axis: &str,
        count: impl Display,
        start: impl Display,
        step: impl Display,
    ) -> Node {
        let (c, a, d) = (count.to_string(), start.to_string(), step.to_string());
        self.grid(suffix, base, &[(axis, c.as_str(), a.as_str(), d.as_str())])
    }

    /// Copies of `base` along each axis: (axis, count, start, step).
    pub fn grid(&mut self, suffix: &str, base: Node, axes: &[(&str, &str, &str, &str)]) -> Node {
        let along = axes
            .iter()
            .map(|&(a, c, st, d)| {
                let v = obj(vec![("count", s(self.x(c))), ("start", s(self.x(st))), ("step", s(self.x(d)))]);
                (a.to_string(), v)
            })
            .collect();
        self.named("array", suffix, vec![("base", id(base)), ("along", Json::Object(along))])
    }

    /// `if_true`'s shape where `guard` is true, else `if_false`'s; both are
    /// made, the first first.
    pub fn choose(
        &mut self,
        guard: impl Display,
        if_true: impl FnOnce(&mut Self) -> Result<Node, Error>,
        if_false: impl FnOnce(&mut Self) -> Result<Node, Error>,
    ) -> Result<Node, Error> {
        let a = if_true(self)?;
        let b = if_false(self)?;
        let args = vec![("guard", s(self.x(guard))), ("then", id(a)), ("otherwise", id(b))];
        Ok(self.node("choose", "", true, args))
    }

    /// `count` items, `make` given the index's name, `i`; joined by `join`
    /// (`fuse` or `compound`).
    pub fn series(
        &mut self,
        suffix: &str,
        count: impl Display,
        make: impl FnOnce(&mut Self, &str) -> Result<Node, Error>,
        join: &str,
    ) -> Result<Node, Error> {
        let item = make(self, "i")?;
        let args = vec![("count", s(self.x(count))), ("index", s("i")), ("item", id(item)), ("join", s(join))];
        Ok(self.named("series", suffix, args))
    }

    /// `obj` moved by (x, y, z); `None` doesn't move along that axis.
    pub fn move_(&mut self, obj: Node, by: [Option<&str>; 3]) -> Node {
        let by = by.iter().map(|d| d.map_or(Json::Null, |d| s(self.x(d)))).collect();
        self.node("move", "", true, vec![("base", id(obj)), ("by", Json::Array(by))])
    }

    pub fn turn(&mut self, obj: Node, axis: &str, angle: impl Display) -> Node {
        let args = vec![("base", id(obj)), ("axis", s(axis)), ("angle", s(self.x(angle)))];
        self.node("turn", "", true, args)
    }

    /// The operation's extent along `axis`: `xmin(@3)`, `xmax(@3)`.
    pub fn extent(&self, obj: Node, axis: &str) -> (String, String) {
        (format!("{axis}min(@{})", obj.0), format!("{axis}max(@{})", obj.0))
    }

    pub fn polar(&mut self, suffix: &str, base: Node, count: impl Display, angle: impl Display) -> Node {
        let args = vec![("base", id(base)), ("count", s(self.x(count))), ("angle", s(self.x(angle)))];
        self.named("polar", suffix, args)
    }

    // -- booleans -----------------------------------------------------------

    pub fn fuse(&mut self, suffix: &str, objs: &[Node]) -> Node {
        self.named("fuse", suffix, vec![("of", ids(objs))])
    }

    pub fn common(&mut self, suffix: &str, objs: &[Node]) -> Node {
        self.named("common", suffix, vec![("of", ids(objs))])
    }

    pub fn cut(&mut self, suffix: &str, base: Node, tools: &[Node]) -> Node {
        self.named("cut", suffix, vec![("base", id(base)), ("tools", ids(tools))])
    }

    pub fn compound(&mut self, suffix: &str, objs: &[Node]) -> Node {
        self.named("compound", suffix, vec![("of", ids(objs))])
    }

    // -- nesting ------------------------------------------------------------

    /// Primitive `p` built here as `{name}_{suffix}`, each of its params bound
    /// through `bind` to an expression over this one's names (`None`: each
    /// to the name of the same name).
    pub fn part(&mut self, p: &dyn Primitive, suffix: &str, bind: Option<&Names>) -> Result<Node, Error> {
        let bind = match bind {
            Some(b) => b.clone(),
            None => Names(p.params().into_iter().map(|q| (q.name.clone(), q.name)).collect()),
        };
        let bind = Names(bind.0.into_iter().map(|(k, v)| (k, expand(&v, &self.env))).collect());
        let env = nested(p, &bind)?;
        let mut inner =
            Builder { nodes: &mut *self.nodes, root: self.root, name: format!("{}_{suffix}", self.name), env };
        p.build(&mut inner)
    }

    /// As `part`, but `make` builds with the nested builder in place of `p.build`:
    /// for a part's body and its tools apart (`Machined.body`).
    pub fn part_with<T>(
        &mut self,
        p: &dyn Primitive,
        suffix: &str,
        bind: &Names,
        make: impl FnOnce(&mut Builder) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let bind = Names(bind.0.iter().map(|(k, v)| (k.clone(), expand(v, &self.env))).collect());
        let env = nested(p, &bind)?;
        let mut inner =
            Builder { nodes: &mut *self.nodes, root: self.root, name: format!("{}_{suffix}", self.name), env };
        make(&mut inner)
    }
}

/// Every name a primitive's expressions use, as itself.
pub fn own_names(p: &dyn Primitive) -> Names {
    let params = p.params().into_iter().map(|q| q.name);
    let named = p.fixed().into_iter().chain(p.derived()).map(|d| d.name);
    Names(params.chain(named).map(|n| (n.clone(), n)).collect())
}

/// Primitive `p` as a document: its declarations and its operations, sizes
/// over its own names, in the order the Python writes them.
pub fn record(p: &dyn Primitive) -> Result<Json, Error> {
    let mut nodes = vec![];
    let key = p.key();
    let result = p.build(&mut Builder::new(&mut nodes, key, own_names(p)))?;
    let named = |ds: Vec<crate::Named>| {
        Json::Array(
            ds.into_iter().map(|d| obj(vec![("name", s(d.name)), ("expr", s(d.expr)), ("note", s(d.note))])).collect(),
        )
    };
    let params = p
        .params()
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
    let checks = p.checks().into_iter().map(|c| obj(vec![("expr", s(c.expr)), ("message", s(c.message))])).collect();
    Ok(obj(vec![
        ("format", s(FORMAT)),
        ("version", Json::Int(PRIMITIVE_VERSION)),
        ("primitive", s(key)),
        ("title", s(p.title())),
        ("params", Json::Array(params)),
        ("fixed", named(p.fixed())),
        ("derived", named(p.derived())),
        ("checks", Json::Array(checks)),
        ("ops", Json::Array(nodes)),
        ("result", id(result)),
        ("motion", Json::Array(vec![])),
    ]))
}
