//! Primitives declared in Rust (primlib's `core.Primitive`): parameters,
//! fixed and derived values, checks, and a build through
//! [`Builder`](crate::record::Builder). Every size is an expression over the
//! primitive's own names, kept as text, so the helpers here work on text as
//! the Python's do, character for character: a primitive writes the same
//! `.prim` file from either.

use crate::record::{Builder, Node};
use crate::{Check, Error, Named, Param};

/// One part whose sizes are expressions over its parameters.
pub trait Primitive: Sync {
    /// The library's key (`pin`), its file name.
    fn key(&self) -> &'static str;
    fn title(&self) -> &'static str;
    fn params(&self) -> Vec<Param>;
    /// Read-only parameters: the part's fixed profile.
    fn fixed(&self) -> Vec<Named> {
        vec![]
    }
    /// Values worked out from the parameters, each over the names before it.
    fn derived(&self) -> Vec<Named> {
        vec![]
    }
    /// Expressions that must be over 0.
    fn checks(&self) -> Vec<Check> {
        vec![]
    }
    /// The operations, through `b`; returns the result.
    fn build(&self, b: &mut Builder) -> Result<Node, Error>;
    /// Its definition's version, which a version 3 file names: raised when
    /// what it builds at the same values changes.
    fn version(&self) -> i64 {
        1
    }
    /// The source file it's declared in (`include_str!`): its `//!` doc is
    /// its page's introduction.
    fn source(&self) -> &'static str {
        ""
    }
    /// Its page shows the derived values.
    fn derived_on_page(&self) -> bool {
        true
    }
    /// Its page shows the plan view and section ("Shape"); false for a part
    /// simple enough that the views show it all.
    fn shape_on_page(&self) -> bool {
        true
    }
    /// What its page draws beyond the tables.
    fn page(&self) -> Page {
        Page::default()
    }
}

impl std::fmt::Debug for dyn Primitive {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Primitive({})", self.key())
    }
}

/// A parameter with no group.
pub fn param(name: &str, default: &str, note: &str) -> Param {
    Param { name: name.into(), default: default.into(), note: note.into(), group: None, first_order: false }
}

/// A fixed or derived value.
pub fn named(name: &str, expr: &str, note: &str) -> Named {
    Named { name: name.into(), expr: expr.into(), note: note.into() }
}

pub fn check(expr: &str, message: &str) -> Check {
    Check { expr: expr.into(), message: message.into() }
}

/// Params from (heading, params) sections: merged by name, each under the
/// heading of the first section that lists it (`core.grouped`).
pub fn grouped(sections: &[(&str, &[Param])]) -> Vec<Param> {
    let mut out: Vec<Param> = vec![];
    for (heading, ps) in sections {
        for p in *ps {
            if !out.iter().any(|q| q.name == p.name) {
                out.push(Param { group: Some(heading.to_string()), ..p.clone() });
            }
        }
    }
    out
}

/// `params` with those named in `first` marked first order (as a
/// primitive's `first_order` declares them in the Python).
pub fn with_first_order(params: Vec<Param>, first: &[&str]) -> Vec<Param> {
    params.into_iter().map(|p| Param { first_order: first.contains(&p.name.as_str()), ..p }).collect()
}

/// `params`, each named in `groups` under that heading, as a recipe
/// declares its groups apart from its params.
pub fn with_groups(params: Vec<Param>, groups: &[(&str, &[&str])]) -> Vec<Param> {
    params
        .into_iter()
        .map(|p| {
            let group = groups.iter().find(|(_, ns)| ns.contains(&p.name.as_str())).map(|(h, _)| h.to_string());
            Param { group, ..p }
        })
        .collect()
}

/// An enlarged isometric: the values it's drawn at, the side it's seen from,
/// and its dimensions.
pub type DetailIso = (Vec<(&'static str, &'static str)>, &'static str, Vec<IsoDim>);

/// A detail view: the values it's drawn at (name, value), and its dimensions.
pub type DetailView = (Vec<(&'static str, &'static str)>, Vec<ViewDim>);

/// A dimension on a page's third angle views (`make_docs.views_svg`): in
/// `view` ("front", "top", "side"), from `p1` to `p2` (model points, each
/// an expression), `at` rows beyond the view, labelled with the parameter
/// it shows.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewDim {
    pub view: &'static str,
    /// "u" or "v": along that view axis; "a": straight from p1 to p2;
    /// "angle": at p1 between the lines to `p2[0]` and `p2[1]`; "mark": a
    /// centre mark at p1; "line": a construction line, p1 to p2; "part": an
    /// adjacent part's outline, from p1 through the points in p2.
    pub kind: &'static str,
    pub p1: [&'static str; 3],
    pub p2: Vec<[&'static str; 3]>,
    pub at: f64,
    pub label: &'static str,
}

/// A dimension (`dim(view, kind, p1, p2, at, label)`).
pub fn dim(
    view: &'static str,
    kind: &'static str,
    p1: [&'static str; 3],
    p2: &[[&'static str; 3]],
    at: f64,
    label: &'static str,
) -> ViewDim {
    ViewDim { view, kind, p1, p2: p2.to_vec(), at, label }
}

/// A dimension on a page's isometric view (`make_docs.iso_svg`): from
/// `p1` to `p2` (model points, each an expression), the dimension line
/// `at` rows off towards `side` ("+x", "-y", ...), labelled with the first
/// order parameter it shows.
#[derive(Debug, Clone, PartialEq)]
pub struct IsoDim {
    pub p1: [&'static str; 3],
    pub p2: [&'static str; 3],
    pub side: &'static str,
    pub at: f64,
    pub label: &'static str,
    /// Measured along this axis only ("+y", ...), each extension line from
    /// its own point; "" for straight from p1 to p2.
    pub along: &'static str,
}

/// An isometric dimension (`iso_dim(p1, p2, side, at, label)`).
pub fn iso_dim(
    p1: [&'static str; 3],
    p2: [&'static str; 3],
    side: &'static str,
    at: f64,
    label: &'static str,
) -> IsoDim {
    IsoDim { p1, p2, side, at, label, along: "" }
}

/// An isometric dimension measured along one axis only (`(p1, p2, side,
/// at, label, along)`).
pub fn iso_dim_along(
    p1: [&'static str; 3],
    p2: [&'static str; 3],
    side: &'static str,
    at: f64,
    label: &'static str,
    along: &'static str,
) -> IsoDim {
    IsoDim { p1, p2, side, at, label, along }
}

/// A revolved primitive's mate on its page: `key` at values bound to this
/// one's names, drawn with it in section and the clearance measured.
#[derive(Debug, Clone, PartialEq)]
pub struct Mate {
    pub key: &'static str,
    pub bind: Vec<(&'static str, &'static str)>,
    pub note: &'static str,
    /// (the mate's vertex, what it is): a detail drawn at each.
    pub details: Vec<(usize, &'static str)>,
    /// This part is an envelope around the mate (else the mate sits in it).
    pub inside: bool,
}

/// What a primitive's page draws: the third angle `views` and the
/// isometric view's dimensions (`iso`); the primitives
/// it slides into or over (`fits`: key, note); a revolved one's `mates` and
/// `variants` (label, values); the sections' planes (`section_y`), else
/// one through the middle.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Page {
    pub views: Vec<ViewDim>,
    /// The isometric view's dimensions: the first order parameters.
    pub iso: Vec<IsoDim>,
    pub fits: Vec<(&'static str, &'static str)>,
    pub mates: Vec<Mate>,
    pub variants: Vec<(&'static str, Vec<(&'static str, &'static str)>)>,
    /// A drawing for each of these `variants`, at its values, in place of
    /// the one at the defaults (`views`).
    pub variant_views: Vec<(&'static str, Vec<ViewDim>)>,
    pub section_y: Vec<&'static str>,
    /// Without the plan view (`shape_on_page` false), still show the section(s).
    pub section_on_page: bool,
    /// Under the section(s), an isometric view, enlarged, with the front
    /// right quarter (beyond this x, in front of this y) cut away.
    pub section_cutaway: Option<[&'static str; 2]>,
    /// Its solids' names, in order: on that drawing each part is toned in
    /// its own colour, named in the caption; solids of the same name are one
    /// part (up to six parts).
    pub section_cutaway_parts: Vec<&'static str>,
    /// Notes from review, each a paragraph (`name` as code), under "Notes"
    /// just above the sign-off.
    pub review_notes: Vec<&'static str>,
    /// Not ready for sign-off: the page's Sign-off and the index say so,
    /// and `tools/signoff.py` won't sign it off.
    pub in_development: bool,
    /// A sector drawn from above at these values, `start_angle` and
    /// `stop_angle` dimensioned out to this radius (an expression).
    pub sector_example: Option<(Vec<(&'static str, &'static str)>, &'static str)>,
    /// The top view on its own, enlarged, at these values, with these
    /// dimensions (view "top"; kind "part" outlines an adjacent part).
    pub detail_view: Option<DetailView>,
    /// A piece of the part in isometric, enlarged, at these values, seen
    /// from this side ("+x-y", the usual; "+x+y": from +x, +y and above),
    /// with these dimensions.
    pub detail_iso: Option<DetailIso>,
    /// Where the isometric view is seen from, a key of the docs' `ISO_VIEWS`
    /// ("" or "+x-y", the usual; "+x-y below" and "-x-y below" for a part
    /// whose features face -z).
    pub iso_side: &'static str,
    /// After the isometric view, one more for each: (title, part names,
    /// dimensions, side as `iso_side`): only the solids named so in
    /// `section_cutaway_parts`, at the defaults.
    pub part_isos: Vec<(&'static str, Vec<&'static str>, Vec<IsoDim>, &'static str)>,
    /// Outlines on that drawing in phantom lines (the surfaces a part meets,
    /// say): each a list of points (expressions).
    pub detail_iso_parts: Vec<Vec<[&'static str; 3]>>,
    /// Areas on that drawing (convex point lists), cross hatched.
    pub detail_iso_hatch: Vec<Vec<[&'static str; 3]>>,
    /// A note in a box on that drawing (where the origin is, say); "" for none.
    pub detail_iso_note: &'static str,
    /// Why that drawing is seen as it is, in its caption.
    pub detail_iso_why: &'static str,
    /// Where the page shows the origin, ahead of the code: for a variant
    /// (`None`: at the defaults), a point (expressions in the code's frame).
    pub page_origin: Vec<(Option<&'static str>, [&'static str; 3])>,
    /// Names as the page shows them, ahead of the code: (the code's, the page's).
    pub page_names: Vec<(&'static str, &'static str)>,
    /// Notes the page shows for parameters or derived values, ahead of the code.
    pub page_notes: Vec<(&'static str, &'static str)>,
    /// Derived values left off the page's table (construction only).
    pub page_hidden: Vec<&'static str>,
    /// A revolved primitive's page without its profile and variants' sections.
    pub profile_hidden: bool,
}

/// The paragraphs of a source file's `//!` doc, each on one line.
pub fn module_doc(source: &str) -> Vec<String> {
    let lines: Vec<&str> = source.lines().map_while(|l| l.strip_prefix("//!")).map(str::trim).collect();
    lines.split(|l| l.is_empty()).filter(|p| !p.is_empty()).map(|p| p.join(" ")).collect()
}

/// Params merged by name, the first of each kept (`core.merge`).
pub fn merge_params(decls: &[&[Param]]) -> Vec<Param> {
    let mut out: Vec<Param> = vec![];
    for p in decls.iter().flat_map(|d| d.iter()) {
        if !out.iter().any(|q| q.name == p.name) {
            out.push(p.clone());
        }
    }
    out
}

/// Fixed or derived values merged by name, the first of each kept; two of
/// the same name must agree, or composing them would change one part.
pub fn merge_named(decls: &[&[Named]]) -> Result<Vec<Named>, Error> {
    let mut out: Vec<Named> = vec![];
    for d in decls.iter().flat_map(|d| d.iter()) {
        match out.iter().find(|q| q.name == d.name) {
            Some(q) if q.expr != d.expr => {
                return Err(Error(format!("derived {:?} differs: {:?} / {:?}", d.name, q.expr, d.expr)));
            }
            Some(_) => {}
            None => out.push(d.clone()),
        }
    }
    Ok(out)
}

/// Names and the expressions they stand for, in order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Names(pub Vec<(String, String)>);

impl Names {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.iter().rev().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    /// Sets `name`, in its place if it is there already.
    pub fn set(&mut self, name: &str, expr: String) {
        match self.0.iter_mut().find(|(k, _)| k == name) {
            Some((_, v)) => *v = expr,
            None => self.0.push((name.into(), expr)),
        }
    }

    /// `(expr)` for `name`, as a Revolved primitive's walls see it. A name
    /// that isn't there is a mistake in the primitive.
    pub fn n(&self, name: &str) -> String {
        match self.get(name) {
            Some(e) => format!("({e})"),
            None => panic!("no name {name:?}"),
        }
    }
}

fn is_word(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

/// Every name of `env` in `expr` replaced by its expression, in brackets
/// (`core.expand`). A conditional gets a unary plus as well, `+(c ? a : b)`:
/// FreeCAD drops the brackets round one in a comparison when it saves.
///
/// A name is a word starting with a letter or `_`, not after a word
/// character or `.`, and not followed by one, by `.` or by `(` (a function).
pub fn expand(expr: &str, env: &Names) -> String {
    let chars: Vec<char> = expr.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let after_word = i > 0 && (is_word(chars[i - 1]) || chars[i - 1] == '.');
        if !(c.is_alphabetic() || c == '_') || after_word {
            out.push(c);
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && is_word(chars[i]) {
            i += 1;
        }
        let word: String = chars[start..i].iter().collect();
        let mut j = i;
        while j < chars.len() && chars[j].is_whitespace() {
            j += 1;
        }
        let call = chars.get(j) == Some(&'(');
        let dot = chars.get(i) == Some(&'.');
        match env.get(&word) {
            Some(e) if !call && !dot => {
                if e.contains('?') {
                    out.push_str(&format!("+({e})"));
                } else {
                    out.push_str(&format!("({e})"));
                }
            }
            _ => out.push_str(&word),
        }
    }
    out
}

/// A Revolved primitive's closed (r, z) profile from its walls, shared end
/// points merged (`core.wall_profile`): with no inner wall, closed down to
/// the axis at both ends.
pub fn wall_profile(outer: Vec<Vec<String>>, inner: Option<Vec<Vec<String>>>) -> Vec<Vec<String>> {
    let pts: Vec<Vec<String>> = match inner {
        None => {
            let first = vec!["0".to_string(), outer[0][1].clone()];
            let last = vec!["0".to_string(), outer[outer.len() - 1][1].clone()];
            std::iter::once(first).chain(outer).chain(std::iter::once(last)).collect()
        }
        Some(inner) => outer.into_iter().chain(inner.into_iter().rev()).collect(),
    };
    let mut merged: Vec<Vec<String>> = vec![];
    for p in pts {
        if merged.last() != Some(&p) {
            merged.push(p);
        }
    }
    if merged.len() > 1 && merged.first() == merged.last() {
        merged.pop();
    }
    merged
}

/// A name, or a number such as `-2` or `1.5`, optionally negated.
fn plain(s: &str) -> bool {
    let s = s.strip_prefix('-').unwrap_or(s);
    let mut cs = s.chars();
    match cs.next() {
        Some(c) if c.is_alphabetic() || c == '_' => cs.all(is_word),
        Some(c) if c.is_ascii_digit() => {
            let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
            whole.chars().all(|c| c.is_ascii_digit()) && frac.chars().all(|c| c.is_ascii_digit())
        }
        _ => false,
    }
}

/// `expr` bracketed unless it is a name or a number, or (`additive`, added
/// or taken away whole) has no ` + ` or ` - ` of its own (`core.term`).
pub fn term(expr: &str, additive: bool) -> String {
    let e = expr.trim();
    let signed = e
        .as_bytes()
        .windows(3)
        .any(|w| (w[1] == b'+' || w[1] == b'-') && w[0].is_ascii_whitespace() && w[2].is_ascii_whitespace());
    if plain(e) || (additive && !signed) { e.to_string() } else { format!("({e})") }
}

/// The x of `-x` (a name, number or whole bracket), else None.
fn negated(e: &str) -> Option<&str> {
    let rest = e.strip_prefix('-')?;
    if !rest.starts_with('-') && plain(rest) {
        return Some(rest);
    }
    if rest.starts_with('(') && e.ends_with(')') {
        let mut depth = 0i32;
        for (i, ch) in e.char_indices().skip(1) {
            depth += match ch {
                '(' => 1,
                ')' => -1,
                _ => 0,
            };
            if depth == 0 {
                return (i == e.len() - 1).then(|| &e[2..e.len() - 1]);
            }
        }
    }
    None
}

/// `base` plus each (sign, expr, divisor) of `terms` whose expr isn't `0`,
/// written out (`core.total`): `total("tip_hw", &[("+", "g", Some("tan(angle
/// / 2)"))])` is `tip_hw + g / tan(angle / 2)`. A term written `-x` turns
/// its sign.
pub fn total(base: &str, terms: &[(&str, &str, Option<&str>)]) -> String {
    let mut out = base.to_string();
    for &(sign, expr, over) in terms {
        let mut e = expr.trim();
        if e == "0" {
            continue;
        }
        let mut sign = sign;
        if let Some(inner) = negated(e) {
            sign = if sign == "+" { "-" } else { "+" };
            e = inner;
        }
        out += &format!(" {sign} {}", term(e, over.is_none()));
        if let Some(over) = over {
            out += &format!(" / {over}");
        }
    }
    out
}

/// This primitive's param, fixed and derived names as expressions over the
/// outer primitive's, its params bound through `bind` (`Primitive.nested`).
pub fn nested(p: &dyn Primitive, bind: &Names) -> Result<Names, Error> {
    let mut env = Names::default();
    for q in p.params() {
        let e = bind.get(&q.name).ok_or_else(|| Error(format!("{}: {} is not bound", p.key(), q.name)))?;
        env.set(&q.name, e.to_string());
    }
    for d in p.fixed().into_iter().chain(p.derived()) {
        let e = expand(&d.expr, &env);
        env.set(&d.name, e);
    }
    Ok(env)
}

/// This primitive's checks over the outer names, for the outer's checks;
/// with a `guard`, only when it is true (`Primitive.nested_checks`).
pub fn nested_checks(p: &dyn Primitive, bind: &Names, guard: Option<&str>) -> Result<Vec<Check>, Error> {
    let env = nested(p, bind)?;
    Ok(p.checks()
        .into_iter()
        .map(|c| {
            let mut e = expand(&c.expr, &env);
            if let Some(g) = guard {
                e = format!("{g} ? ({e}) : 1");
            }
            check(&e, &format!("{}: {}", p.title().to_lowercase(), c.message))
        })
        .collect())
}

/// A named outline in a primitive's plane that more than one primitive
/// draws, declared once (`core.Path`): the names it brings, and options
/// that add more when a primitive turns them on.
#[derive(Debug, Clone, Default)]
pub struct Path {
    pub key: &'static str,
    /// The file it's declared in (`include_str!`): its `//!` doc is its
    /// page's introduction.
    pub source: &'static str,
    pub title: &'static str,
    pub params: Vec<Param>,
    pub derived: Vec<Named>,
    pub checks: Vec<Check>,
    pub options: Vec<PathOption>,
}

/// A path's optional feature: the names it adds when it is turned on.
#[derive(Debug, Clone, Default)]
pub struct PathOption {
    pub name: &'static str,
    pub adds: Declared,
}

/// What a primitive takes from a path.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Declared {
    pub params: Vec<Param>,
    pub derived: Vec<Named>,
    pub checks: Vec<Check>,
}

impl Path {
    /// The names a primitive takes from this path, with the options in `on`
    /// turned on (`Path.declare`).
    pub fn declare(&self, on: &[&str]) -> Result<Declared, Error> {
        let mut unknown: Vec<_> = on.iter().filter(|o| !self.options.iter().any(|opt| opt.name == **o)).collect();
        if !unknown.is_empty() {
            unknown.sort();
            let unknown: Vec<_> = unknown.iter().map(|s| s.to_string()).collect();
            return Err(Error(format!("{}: no option {}", self.key, unknown.join(", "))));
        }
        let mut d =
            Declared { params: self.params.clone(), derived: self.derived.clone(), checks: self.checks.clone() };
        for opt in &self.options {
            if on.contains(&opt.name) {
                d.params.extend(opt.adds.params.iter().cloned());
                d.derived.extend(opt.adds.derived.iter().cloned());
                d.checks.extend(opt.adds.checks.iter().cloned());
            }
        }
        Ok(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> Names {
        Names(pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect())
    }

    #[test]
    fn expand_as_python() {
        // primlib.core.expand on the same.
        let e = env(&[("a", "x + 1"), ("b", "c ? 1 : 2"), ("tan", "9"), ("s", "s")]);
        assert_eq!(expand("a * b", &e), "(x + 1) * +(c ? 1 : 2)");
        assert_eq!(
            expand("tan(a) + tan (a) + a.b + 2a + _a + s", &e),
            "tan((x + 1)) + tan ((x + 1)) + a.b + 2a + _a + (s)"
        );
        assert_eq!(expand("aa + a1 + a", &e), "aa + a1 + (x + 1)");
        assert_eq!(expand("'a'", &e), "'(x + 1)'");
    }

    #[test]
    fn term_and_total_as_python() {
        assert_eq!(term("x", false), "x");
        assert_eq!(term("-1.5", false), "-1.5");
        assert_eq!(term("a * b", false), "(a * b)");
        assert_eq!(term("a * b", true), "a * b");
        assert_eq!(term("a - b", true), "(a - b)");
        assert_eq!(
            total("tip_hw", &[("+", "g", Some("tan(angle / 2)")), ("+", "0", None)]),
            "tip_hw + g / tan(angle / 2)"
        );
        assert_eq!(
            total("b", &[("+", "-g", None), ("-", "-(a + b)", None), ("-", "c - d", None)]),
            "b - g + (a + b) - (c - d)"
        );
        assert_eq!(total("b", &[("+", "-(a) + (b)", None)]), "b + (-(a) + (b))");
    }

    #[test]
    fn wall_profile_closes_to_the_axis() {
        let p = |a: &str, b: &str| vec![a.to_string(), b.to_string()];
        assert_eq!(
            wall_profile(vec![p("r", "0"), p("r", "h")], None),
            vec![p("0", "0"), p("r", "0"), p("r", "h"), p("0", "h")]
        );
        assert_eq!(
            wall_profile(vec![p("a", "0"), p("a", "h")], Some(vec![p("a", "0"), p("b", "h")])),
            vec![p("a", "0"), p("a", "h"), p("b", "h")]
        );
    }

    #[test]
    fn grouped_keeps_the_first() {
        let a = [param("x", "1", ""), param("y", "2", "")];
        let b = [param("y", "3", ""), param("z", "4", "")];
        let g = grouped(&[("A", &a), ("B", &b)]);
        let got: Vec<_> = g.iter().map(|p| (p.name.as_str(), p.default.as_str(), p.group.as_deref())).collect();
        assert_eq!(got, [("x", "1", Some("A")), ("y", "2", Some("A")), ("z", "4", Some("B"))]);
        assert!(merge_named(&[&[named("d", "1", "")], &[named("d", "2", "")]]).is_err());
    }
}
