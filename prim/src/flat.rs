//! A recipe or assembly made from primitives only: each part that is itself a
//! recipe or assembly brought into it (docs/FORMAT.md, "A recipe file").
//!
//! A part `p` of a recipe or assembly becomes, in the one that uses it:
//! - its parameters, names of the user's: `p_length`, each what `p` binds it to
//!   or else its own default;
//! - its own names, `p_reach`, and its parts, `p_corner`, every expression
//!   read with those names (a part's name read through it, `p.F.face`,
//!   becomes `p_F.face`);
//! - its placements, at each place `p` is placed, under a `move` that turns
//!   and moves them as the instance did, named `{placement}/{its name}` as
//!   `Recipe::layout` names them.
//!
//! A part placed so keeps its own colour and is printed if either it or `p`
//! is, as `Recipe::leaves` has it. Checks are left out: the primitives' own
//! still hold, from the library. The result lays out the same pieces, with
//! the same values, at the same places (tests/flat.rs).

use crate::Error;
use crate::json::Value as Json;

/// A definition (versions 1 and 2) without its recipe and assembly parts:
/// their names, parts and placements are its own. Its `uses` are
/// primitives only; `fixed` and `checks` are empty, its names all `derived`.
pub fn flatten(doc: &Json) -> Result<Json, Error> {
    let key = doc.get("primitive").and_then(Json::as_str).unwrap_or("?");
    let f = Flat::of(doc).map_err(|e| Error(format!("{key}: {e}")))?;
    let fields = doc.as_object().ok_or_else(|| Error("a definition is an object".into()))?;
    let kind =
        if f.place.iter().any(|op| matches!(op.get("op").and_then(Json::as_str), Some("row" | "series" | "choose"))) {
            "recipe"
        } else {
            doc.get("kind").and_then(Json::as_str).unwrap_or("recipe")
        };
    let mut out = vec![];
    for (k, v) in fields {
        let v = match k.as_str() {
            "kind" => Json::String(kind.into()),
            "fixed" | "checks" => Json::Array(vec![]),
            "derived" => Json::Array(
                f.names.iter().map(|(n, e)| obj(vec![("name", s(n)), ("expr", s(e)), ("note", Json::Null)])).collect(),
            ),
            "slots" => Json::Int(f.slots as i64),
            "result" => Json::Int(f.root as i64),
            "parts" => Json::Array(f.parts.clone()),
            "place" => Json::Array(f.place.clone()),
            "uses" => Json::Object(f.uses.clone()),
            _ => v.clone(),
        };
        out.push((k.clone(), v));
    }
    Ok(Json::Object(out))
}

/// A definition brought to primitives.
struct Flat {
    /// Every name after the parameters, in order: name, expression.
    names: Vec<(String, String)>,
    /// Each part, a primitive.
    parts: Vec<Json>,
    /// The placements, numbered from 0; `root` the one placed.
    place: Vec<Json>,
    root: usize,
    /// Each primitive used: its key and definition.
    uses: Vec<(String, Json)>,
    slots: usize,
}

impl Flat {
    fn of(doc: &Json) -> Result<Flat, Error> {
        let list = |k: &str| doc.get(k).and_then(Json::as_array).unwrap_or_default();
        let named = |v: &Json| -> Result<(String, String), Error> {
            let n = v.get("name").and_then(Json::as_str).ok_or_else(|| Error("a name without \"name\"".into()))?;
            let e = v.get("expr").and_then(Json::as_str).ok_or_else(|| Error(format!("{n}: no \"expr\"")))?;
            Ok((n.to_string(), e.to_string()))
        };
        let uses = doc.get("uses").and_then(Json::as_object).unwrap_or_default();
        let used = |key: &str| {
            uses.iter().find(|(k, _)| k == key).map(|(_, v)| v).ok_or_else(|| Error(format!("{key} isn't in uses")))
        };
        let is_composite = |d: &Json| matches!(d.get("kind").and_then(Json::as_str), Some("recipe" | "assembly"));

        // The parts that are recipes or assemblies, brought to primitives first.
        let mut subs: Vec<(String, Flat, &Json)> = vec![];
        for p in list("parts") {
            let name = p.get("name").and_then(Json::as_str).unwrap_or_default();
            let d = used(p.get("primitive").and_then(Json::as_str).unwrap_or_default())?;
            if is_composite(d) {
                if !list_of(d, "motion").is_empty() {
                    return Err(Error(format!("part {name}: its motion isn't brought in")));
                }
                let f = Flat::of(d).map_err(|e| Error(format!("part {name}: {e}")))?;
                subs.push((name.to_string(), f, d));
            }
        }
        let sub = |name: &str| subs.iter().find(|(n, ..)| n == name);
        // This definition's own expressions: `p.F.face` through a nested part.
        let own = |e: &str| -> String {
            rename(e, &|t: &str| {
                let (head, rest) = t.split_once('.')?;
                let (_, f, _) = sub(head)?;
                Some(format!("{head}_{}", through(rest, &f.parts)?))
            })
        };

        let mut out = Flat { names: vec![], parts: vec![], place: vec![], root: 0, uses: vec![], slots: 0 };
        out.slots = doc.get("slots").and_then(Json::as_index).unwrap_or(0);
        for v in list("fixed").iter().chain(list("derived")) {
            let (n, e) = named(v)?;
            out.names.push((n, own(&e)));
        }
        for p in list("parts") {
            let name = p.get("name").and_then(Json::as_str).unwrap_or_default();
            let key = p.get("primitive").and_then(Json::as_str).unwrap_or_default();
            let Some((_, f, d)) = sub(name) else {
                let mut p = p.clone();
                map_bind(&mut p, &own);
                out.parts.push(p);
                out.add_use(key, used(key)?);
                continue;
            };
            let prefix = format!("{name}_");
            let mine = scope(d, f);
            let inner = |e: &str| -> String { inside(e, &prefix, &mine) };
            let bind = p.get("bind").and_then(Json::as_object).unwrap_or_default();
            for q in list_of(d, "params") {
                let n = q.get("name").and_then(Json::as_str).unwrap_or_default();
                let e = match bind.iter().find(|(k, _)| k == n).and_then(|(_, v)| v.as_str()) {
                    Some(b) => own(b),
                    None => inner(&default_expr(q.get("default").and_then(Json::as_str).unwrap_or_default())),
                };
                out.names.push((format!("{prefix}{n}"), e));
            }
            for (n, e) in &f.names {
                out.names.push((format!("{prefix}{n}"), inner(e)));
            }
            let printed = matches!(p.get("print"), Some(Json::Bool(true)));
            for q in &f.parts {
                let mut q = q.clone();
                map_bind(&mut q, &inner);
                if let Json::Object(fields) = &mut q {
                    for (k, v) in fields.iter_mut() {
                        match k.as_str() {
                            "name" => *v = s(&format!("{prefix}{}", v.as_str().unwrap_or_default())),
                            "print" if printed => *v = Json::Bool(true),
                            _ => {}
                        }
                    }
                }
                out.parts.push(q);
            }
            for (k, d) in &f.uses {
                out.add_use(k, d);
            }
            out.slots = out.slots.max(f.slots);
        }

        // Placements, in order; an instance of a nested part becomes its
        // placements under a move.
        let mut ids: Vec<usize> = vec![];
        for op in list("place") {
            let kind = op.get("op").and_then(Json::as_str).unwrap_or_default();
            let part = op.get("part").and_then(Json::as_str);
            let Some((pname, f, d)) = part.filter(|_| kind == "instance").and_then(sub) else {
                if kind == "row"
                    && let Some(pieces) = op.get("pieces").and_then(Json::as_object)
                    && let Some(p) = pieces
                        .iter()
                        .filter_map(|(_, v)| v.get("part").and_then(Json::as_str))
                        .find(|p| sub(p).is_some())
                {
                    return Err(Error(format!("a row of {p}, a recipe or assembly: not brought in")));
                }
                let new = out.push_op(op, &ids, "", &own, &|p: &str| p.to_string())?;
                ids.push(new);
                continue;
            };
            let prefix = format!("{pname}_");
            let mine = scope(d, f);
            let inner = |e: &str| -> String { inside(e, &prefix, &mine) };
            let placed = op.get("name").and_then(Json::as_str).unwrap_or(pname);
            let base = out.place.len();
            let mut sub_ids = vec![];
            for q in &f.place {
                let renamed = |p: &str| format!("{prefix}{p}");
                let new = out.push_op(q, &sub_ids, &format!("{placed}/"), &inner, &renamed)?;
                sub_ids.push(new);
            }
            let id = out.place.len();
            let mut by = op.get("at").cloned().unwrap_or(Json::Null);
            map_strings(&mut by, &own);
            let mut turn = op.get("turn").cloned().unwrap_or(Json::Array(vec![]));
            map_strings(&mut turn, &own);
            out.place.push(obj(vec![
                ("id", Json::Int(id as i64)),
                ("op", s("move")),
                ("name", s(placed)),
                ("base", Json::Int((base + f.root) as i64)),
                ("by", by),
                ("turn", turn),
            ]));
            ids.push(id);
        }
        let result = doc.get("result").and_then(Json::as_index).ok_or_else(|| Error("no \"result\"".into()))?;
        out.root = *ids.get(result).ok_or_else(|| Error(format!("result {result}: no such placement")))?;
        Ok(out)
    }

    fn add_use(&mut self, key: &str, d: &Json) {
        if !self.uses.iter().any(|(k, _)| k == key) {
            self.uses.push((key.to_string(), d.clone()));
        }
    }

    /// `op` numbered after those already placed, its references through
    /// `ids` (old id → new), its name under `under`, its expressions through
    /// `expr` and its parts through `part`. Returns its id.
    fn push_op(
        &mut self,
        op: &Json,
        ids: &[usize],
        under: &str,
        expr: &dyn Fn(&str) -> String,
        part: &dyn Fn(&str) -> String,
    ) -> Result<usize, Error> {
        let id = self.place.len();
        let fields = op.as_object().ok_or_else(|| Error("a placement is an object".into()))?;
        let to = |v: &Json| -> Result<Json, Error> {
            match v {
                Json::Null => Ok(Json::Null),
                _ => v.as_index().and_then(|i| ids.get(i)).map(|&n| Json::Int(n as i64)).ok_or_else(|| {
                    Error(format!("placement {id}: {} is not a placement before it", crate::json::to_string(v)))
                }),
            }
        };
        let mut out = vec![];
        for (k, v) in fields {
            let v = match k.as_str() {
                "id" => Json::Int(id as i64),
                "op" | "axis" | "along" | "index" => v.clone(),
                "name" => match v.as_str() {
                    Some(n) if !under.is_empty() => s(&format!("{under}{n}")),
                    _ => v.clone(),
                },
                "part" => s(&part(v.as_str().unwrap_or_default())),
                "base" | "then" | "otherwise" | "item" => to(v)?,
                "of" => Json::Array(v.as_array().unwrap_or_default().iter().map(to).collect::<Result<_, _>>()?),
                "pieces" => Json::Object(
                    v.as_object()
                        .unwrap_or_default()
                        .iter()
                        .map(|(letter, piece)| {
                            let mut piece = piece.clone();
                            if let Json::Object(f) = &mut piece {
                                for (k, v) in f.iter_mut() {
                                    match (k.as_str(), v.as_str()) {
                                        ("part", Some(p)) => *v = s(&part(p)),
                                        (_, Some(e)) => *v = s(&expr(e)),
                                        _ => {}
                                    }
                                }
                            }
                            (letter.clone(), piece)
                        })
                        .collect(),
                ),
                _ => {
                    let mut v = v.clone();
                    map_strings(&mut v, expr);
                    v
                }
            };
            out.push((k.clone(), v));
        }
        self.place.push(Json::Object(out));
        Ok(id)
    }
}

/// The names a nested definition's expressions read that are its own: its
/// parameters, its names and its parts (each read as `part.name`).
struct Scope {
    names: Vec<String>,
    parts: Vec<String>,
}

fn scope(d: &Json, f: &Flat) -> Scope {
    let mut names: Vec<String> =
        list_of(d, "params").iter().filter_map(|q| q.get("name").and_then(Json::as_str).map(String::from)).collect();
    names.extend(f.names.iter().map(|(n, _)| n.clone()));
    let parts = f.parts.iter().filter_map(|p| p.get("name").and_then(Json::as_str).map(String::from)).collect();
    Scope { names, parts }
}

/// `e`, a nested definition's expression, with its own names prefixed.
fn inside(e: &str, prefix: &str, scope: &Scope) -> String {
    rename(e, &|t: &str| match t.split_once('.') {
        Some((head, rest)) => scope.parts.iter().any(|p| p == head).then(|| format!("{prefix}{head}.{rest}")),
        None => scope.names.iter().any(|n| n == t).then(|| format!("{prefix}{t}")),
    })
}

/// `F.face` through a nested definition's parts, already brought to
/// primitives: the part's name and what is read of it (`F.face`). A part
/// several levels in is named by its path joined with `_`.
fn through(rest: &str, parts: &[Json]) -> Option<String> {
    let segs: Vec<&str> = rest.split('.').collect();
    (1..segs.len()).rev().find_map(|k| {
        let name = segs[..k].join("_");
        parts
            .iter()
            .any(|p| p.get("name").and_then(Json::as_str) == Some(&name))
            .then(|| format!("{name}.{}", segs[k..].join(".")))
    })
}

/// A parameter's default as an expression: `=length / 3` as `length / 3`, a
/// number with its unit (`90 deg`) as the number.
fn default_expr(d: &str) -> String {
    if let Some(f) = d.strip_prefix('=') {
        return f.trim().to_string();
    }
    let mut words = d.split_whitespace();
    match (words.next(), words.next(), words.next()) {
        (Some(n), Some(u), None) if n.parse::<f64>().is_ok() && u.chars().all(|c| c.is_ascii_alphabetic()) => n.into(),
        _ => d.to_string(),
    }
}

/// A flattened definition (`flatten`) made shorter to read, laying out the
/// same: a name that is only another name, or the same expression as an
/// earlier one, is replaced by that name; a name nothing
/// reads is dropped, and a part's bind of a parameter to the definition's
/// parameter of its name is left out (a reader binds it again: `take_params`).
/// A part's parameter the definition also has but the part left at its own
/// default is bound to that default, so it stays so.
pub fn tidy(doc: &mut Json) {
    let params: Vec<String> =
        list_of(doc, "params").iter().filter_map(|p| p.get("name").and_then(Json::as_str).map(String::from)).collect();
    let Json::Object(fields) = doc else { return };
    let take = |fields: &mut Vec<(String, Json)>, k: &str| {
        fields.iter_mut().find(|(n, _)| n == k).map(|(_, v)| std::mem::replace(v, Json::Null)).unwrap_or(Json::Null)
    };
    let mut names: Vec<(String, String)> = match take(fields, "derived") {
        Json::Array(a) => a
            .iter()
            .filter_map(|n| Some((n.get("name")?.as_str()?.to_string(), n.get("expr")?.as_str()?.to_string())))
            .collect(),
        _ => vec![],
    };
    let mut parts = match take(fields, "parts") {
        Json::Array(a) => a,
        _ => vec![],
    };
    let mut place = match take(fields, "place") {
        Json::Array(a) => a,
        _ => vec![],
    };
    let uses = fields.iter().find(|(k, _)| k == "uses").map(|(_, v)| v.clone()).unwrap_or(Json::Null);

    // Each expression, through `f`.
    fn each(names: &mut [(String, String)], parts: &mut [Json], place: &mut [Json], f: &dyn Fn(&str) -> String) {
        for (_, e) in names.iter_mut() {
            *e = f(e);
        }
        for p in parts.iter_mut() {
            map_bind(p, f);
        }
        for op in place.iter_mut() {
            if let Json::Object(o) = op {
                for (k, v) in o.iter_mut() {
                    match k.as_str() {
                        "id" | "op" | "name" | "part" | "axis" | "along" | "index" | "base" | "then" | "otherwise"
                        | "item" | "of" => {}
                        "pieces" => {
                            if let Json::Object(ps) = v {
                                for (_, piece) in ps.iter_mut() {
                                    if let Json::Object(pf) = piece {
                                        for (pk, pv) in pf.iter_mut() {
                                            if pk != "part"
                                                && let Some(e) = pv.as_str()
                                            {
                                                *pv = s(&f(e));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        _ => map_strings(v, f),
                    }
                }
            }
        }
    }
    let is_name = |e: &str| {
        let e = e.trim();
        !e.is_empty() && e.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && !e.as_bytes()[0].is_ascii_digit()
    };
    // A name that is only another, or worked out as an earlier one is:
    // that one, everywhere.
    loop {
        let same = names.iter().enumerate().find_map(|(i, (_, e))| {
            if is_name(e) {
                return Some((i, e.trim().to_string()));
            }
            names[..i].iter().find(|(_, f)| f == e).map(|(m, _)| (i, m.clone()))
        });
        let Some((i, e)) = same else { break };
        let (n, _) = names.remove(i);
        each(&mut names, &mut parts, &mut place, &|x| rename(x, &|t| (t == n).then(|| e.clone())));
    }
    // A name nothing reads.
    loop {
        let read = std::cell::RefCell::new(std::collections::HashSet::<String>::new());
        each(&mut names, &mut parts, &mut place, &|x| {
            rename(x, &|t| {
                read.borrow_mut().insert(t.to_string());
                None
            });
            x.to_string()
        });
        let read = read.into_inner();
        let before = names.len();
        names.retain(|(n, _)| read.contains(n));
        if names.len() == before {
            break;
        }
    }
    // Binds the reader makes again; and own defaults kept.
    for p in parts.iter_mut() {
        let key = p.get("primitive").and_then(Json::as_str).unwrap_or_default().to_string();
        let theirs: Vec<(String, String)> = uses
            .get(&key)
            .map(|d| list_of(d, "params"))
            .unwrap_or_default()
            .iter()
            .filter_map(|q| Some((q.get("name")?.as_str()?.to_string(), q.get("default")?.as_str()?.to_string())))
            .collect();
        if let Json::Object(f) = p
            && let Some((_, Json::Object(bind))) = f.iter_mut().find(|(k, _)| k == "bind")
        {
            for (n, d) in &theirs {
                if params.contains(n) && !bind.iter().any(|(k, _)| k == n) {
                    bind.push((n.clone(), s(&default_expr(d))));
                }
            }
            bind.retain(|(k, v)| !(params.contains(k) && v.as_str().map(str::trim) == Some(k.as_str())));
        }
    }
    let derived =
        names.into_iter().map(|(n, e)| obj(vec![("name", s(&n)), ("expr", s(&e)), ("note", Json::Null)])).collect();
    let mut derived = Some(derived);
    for (k, v) in fields.iter_mut() {
        match k.as_str() {
            "derived" => *v = Json::Array(derived.take().unwrap_or_default()),
            "parts" => *v = Json::Array(std::mem::take(&mut parts)),
            "place" => *v = Json::Array(std::mem::take(&mut place)),
            _ => {}
        }
    }
}

/// A part's unbound parameter that its recipe has as a parameter of the same
/// name, bound to it (the reader's side of `tidy`): `params` the recipe's,
/// `theirs` the part's definition's.
pub fn take_params(bind: &mut Vec<(String, Json)>, params: &[String], theirs: &[String]) {
    for n in theirs {
        if params.contains(n) && !bind.iter().any(|(k, _)| k == n) {
            bind.push((n.clone(), s(n)));
        }
    }
}

/// Every name in expression `e` (dotted, `part.name`) that `f` renames.
/// Text (`'abc`, `<<abc>>`), numbers and function names are left alone.
pub(crate) fn rename(e: &str, f: &dyn Fn(&str) -> Option<String>) -> String {
    if e.trim_start().starts_with('\'') {
        return e.to_string();
    }
    let b = e.as_bytes();
    let mut out = String::with_capacity(e.len());
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if e[i..].starts_with("<<") {
            let end = e[i + 2..].find(">>").map(|j| i + 2 + j + 2).unwrap_or(b.len());
            out.push_str(&e[i..end]);
            i = end;
        } else if c.is_ascii_digit() || (c == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit)) {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.') {
                i += 1;
            }
            out.push_str(&e[start..i]);
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'.') {
                i += 1;
            }
            let name = &e[start..i];
            let call = e[i..].trim_start().starts_with('(');
            match (!call).then(|| f(name)).flatten() {
                Some(r) => out.push_str(&r),
                None => out.push_str(name),
            }
        } else {
            out.push(c as char);
            i += 1;
        }
    }
    out
}

fn map_bind(part: &mut Json, f: &dyn Fn(&str) -> String) {
    if let Json::Object(fields) = part
        && let Some((_, Json::Object(bind))) = fields.iter_mut().find(|(k, _)| k == "bind")
    {
        for (_, v) in bind.iter_mut() {
            if let Some(e) = v.as_str() {
                *v = s(&f(e));
            }
        }
    }
}

/// Every expression in `v` (strings, through lists and objects but for an
/// `axis`), through `f`.
fn map_strings(v: &mut Json, f: &dyn Fn(&str) -> String) {
    match v {
        Json::String(e) => *e = f(e),
        Json::Array(a) => a.iter_mut().for_each(|v| map_strings(v, f)),
        Json::Object(o) => o.iter_mut().filter(|(k, _)| k != "axis").for_each(|(_, v)| map_strings(v, f)),
        _ => {}
    }
}

fn list_of<'a>(d: &'a Json, k: &str) -> &'a [Json] {
    d.get(k).and_then(Json::as_array).unwrap_or_default()
}

fn s(v: &str) -> Json {
    Json::String(v.to_string())
}

fn obj(fields: Vec<(&str, Json)>) -> Json {
    Json::Object(fields.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_renamed_not_text_numbers_or_functions() {
        let f = |t: &str| (t == "a" || t.starts_with("p.")).then(|| format!("x_{t}"));
        assert_eq!(rename("a + max(a; 1.5e3) * p.F.face", &f), "x_a + max(x_a; 1.5e3) * x_p.F.face");
        assert_eq!(rename("a + <<a>>[0:1]", &f), "x_a + <<a>>[0:1]");
        assert_eq!(rename("'a", &f), "'a");
        assert_eq!(rename("ab - a", &f), "ab - x_a");
        assert_eq!(default_expr("=length / 3"), "length / 3");
        assert_eq!(default_expr("90 deg"), "90");
        assert_eq!(default_expr("'F"), "'F");
    }

    #[test]
    fn a_name_read_through_parts() {
        let parts = vec![obj(vec![("name", s("F"))]), obj(vec![("name", s("a_b"))])];
        assert_eq!(through("F.face", &parts).as_deref(), Some("F.face"));
        assert_eq!(through("a.b.plate", &parts).as_deref(), Some("a_b.plate"));
        assert_eq!(through("G.face", &parts), None);
    }
}
