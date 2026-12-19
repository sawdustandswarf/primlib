//! Older files as nodes (version 0.3). Everything primlib and primcad wrote
//! before is read this way, and `primlib upgrade` writes the result:
//!
//! | From | To |
//! |---|---|
//! | `.prim` version 1 (a primitive) | a shape node: the same params, names, checks and operations |
//! | `.prim` version 2 (a recipe or assembly) | a composite: its parts, each by library key where the library has it; its placements as children |
//! | `.prim` 0.1 part file | a `use` node: the library's node at the file's values |
//! | `.prim` 0.1 recipe file | as version 2 |
//! | `.pcad` version 1 | a composite: each object a part and a child, groups nested |
//!
//! Placements become children: `instance` a part placed, `row` a row,
//! `series` a repeat, `choose` two children each present `when` its side is
//! chosen, `move` and `joint` a group moved or turned about a pivot, `group`
//! its contents. `slots` and `uses` aren't needed and go.

use super::library;
use crate::Error;
use crate::json::Value as Json;

/// What a file was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// Already a node (0.3).
    Node,
    Primitive,
    Recipe,
    Assembly,
    /// A 0.1 part file: a library key at values.
    Part,
    /// A primcad document, version 1.
    Document,
}

impl Form {
    pub fn describe(self) -> &'static str {
        match self {
            Form::Node => "node 0.3",
            Form::Primitive => "primitive (prim 1)",
            Form::Recipe => "recipe (prim 2)",
            Form::Assembly => "assembly (prim 2)",
            Form::Part => "part file (prim 0.1)",
            Form::Document => "primcad document 1",
        }
    }
}

fn s(t: &str) -> Json {
    Json::String(t.to_string())
}

fn get<'a>(doc: &'a Json, key: &str) -> Option<&'a Json> {
    doc.get(key).filter(|v| !v.is_null())
}

fn text<'a>(doc: &'a Json, key: &str) -> Option<&'a str> {
    doc.get(key).and_then(Json::as_str)
}

fn obj(fields: Vec<(&str, Json)>) -> Json {
    Json::Object(fields.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// `doc` as a node document, and what it was.
pub fn upgrade(doc: &Json) -> Result<(Json, Form), Error> {
    match text(doc, "format") {
        Some(super::FORMAT) => match text(doc, "version") {
            Some(super::VERSION) => Ok((doc.clone(), Form::Node)),
            v => Err(Error(format!("a node of version {v:?}: this reads {}", super::VERSION))),
        },
        Some(crate::FORMAT) => prim(doc),
        Some("primcad") => Ok((document(doc)?, Form::Document)),
        _ => Err(Error("neither a node, a primlib .prim nor a primcad document".into())),
    }
}

fn prim(doc: &Json) -> Result<(Json, Form), Error> {
    if crate::compact::is_part(doc) {
        if doc.get("parts").is_some() {
            return prim(&crate::compact::expand(doc)?);
        }
        let key = text(doc, "primitive").ok_or_else(|| Error("a part file: no \"primitive\"".into()))?;
        // Expanded, its values carry their units as the definition's do.
        let full = crate::compact::expand(doc)?;
        let mut out = vec![("format", s(super::FORMAT)), ("version", s(super::VERSION)), ("use", s(key))];
        if let Some(t) = text(doc, "title") {
            out.push(("title", s(t)));
        }
        if let Some(v) = get(&full, "values") {
            out.push(("values", v.clone()));
        }
        return Ok((obj(out), Form::Part));
    }
    match text(doc, "kind").unwrap_or("primitive") {
        "primitive" => Ok((shape(doc), Form::Primitive)),
        "recipe" => Ok((composite(doc)?, Form::Recipe)),
        "assembly" => Ok((composite(doc)?, Form::Assembly)),
        k => Err(Error(format!("kind {k:?}"))),
    }
}

/// The interface fields every node has, from a version 1 or 2 document.
fn head(doc: &Json) -> Vec<(&'static str, Json)> {
    let mut out = vec![("format", s(super::FORMAT)), ("version", s(super::VERSION))];
    if let Some(k) = text(doc, "primitive") {
        out.push(("key", s(k)));
    }
    for key in ["title", "params", "fixed", "derived", "checks", "values"] {
        if let Some(v) = get(doc, key)
            && v.as_array().is_none_or(|a| !a.is_empty())
        {
            out.push((key, v.clone()));
        }
    }
    out
}

fn shape(doc: &Json) -> Json {
    let mut out = head(doc);
    for key in ["colours", "result", "ops"] {
        if let Some(v) = get(doc, key) {
            out.push((key, v.clone()));
        }
    }
    obj(out)
}

fn composite(doc: &Json) -> Result<Json, Error> {
    let uses = doc.get("uses").and_then(Json::as_object).unwrap_or_default();
    let parts = doc
        .get("parts")
        .and_then(Json::as_array)
        .ok_or_else(|| Error("no \"parts\"".into()))?
        .iter()
        .map(|p| {
            let name = text(p, "name").ok_or_else(|| Error("a part: no name".into()))?;
            let key = text(p, "primitive").ok_or_else(|| Error(format!("part {name}: no primitive")))?;
            // The library's own where it has it: `uses` held it at its defaults.
            let node = if library::has(key) {
                s(key)
            } else {
                let used = uses.iter().find(|(k, _)| k == key).map(|(_, v)| v);
                let used =
                    used.ok_or_else(|| Error(format!("part {name}: {key} is neither in the library nor in uses")))?;
                upgrade(used)?.0
            };
            let mut out = vec![("name", s(name)), ("node", node)];
            if let Some(b) = get(p, "bind")
                && b.as_object().is_some_and(|o| !o.is_empty())
            {
                out.push(("values", b.clone()));
            }
            for key in ["mirror", "colour", "pieces", "prints"] {
                if let Some(v) = get(p, key) {
                    out.push((key, v.clone()));
                }
            }
            if p.get("print") == Some(&Json::Bool(true)) {
                out.push(("print", Json::Bool(true)));
            }
            Ok(obj(out))
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let place = doc.get("place").and_then(Json::as_array).ok_or_else(|| Error("no \"place\"".into()))?;
    let result = doc.get("result").and_then(Json::as_index).ok_or_else(|| Error("no \"result\"".into()))?;
    let mut out = head(doc);
    out.push(("parts", Json::Array(parts)));
    out.push(("children", Json::Array(children(place, result)?)));
    Ok(obj(out))
}

/// Placement `i` as children.
fn children(place: &[Json], i: usize) -> Result<Vec<Json>, Error> {
    let node = place.get(i).ok_or_else(|| Error(format!("no placement {i}")))?;
    let op = text(node, "op").unwrap_or_default();
    let what = format!("placement {i} ({op})");
    let name = text(node, "name");
    let refer = |key: &str| -> Result<usize, Error> {
        node.get(key)
            .and_then(Json::as_index)
            .filter(|&r| r < i)
            .ok_or_else(|| Error(format!("{what}: {key:?} is not a placement before it")))
    };
    let group = |name: &str, kids: Vec<Json>, extra: Vec<(&str, Json)>| {
        let mut out = vec![("name", s(name)), ("children", Json::Array(kids))];
        out.extend(extra);
        obj(out)
    };
    let turned = |out: &mut Vec<(&str, Json)>| {
        if let Some(t) = get(node, "turn").filter(|t| t.as_array().is_some_and(|a| !a.is_empty())) {
            out.push(("turn", t.clone()));
        }
    };
    Ok(match op {
        "instance" => {
            let part = text(node, "part").ok_or_else(|| Error(format!("{what}: no part")))?;
            let mut out = vec![("name", s(name.unwrap_or(part))), ("part", s(part))];
            if let Some(at) = get(node, "at") {
                out.push(("at", at.clone()));
            }
            turned(&mut out);
            vec![obj(out)]
        }
        "row" => {
            let mut row = vec![];
            for key in ["key", "along", "gap", "lead", "pieces"] {
                row.push((key, get(node, key).cloned().ok_or_else(|| Error(format!("{what}: no {key:?}")))?));
            }
            let mut out = vec![("name", s(name.unwrap_or("row"))), ("row", obj(row))];
            if let Some(at) = get(node, "at") {
                out.push(("at", at.clone()));
            }
            turned(&mut out);
            vec![obj(out)]
        }
        "series" => {
            let count = get(node, "count").cloned().ok_or_else(|| Error(format!("{what}: no count")))?;
            let index = get(node, "index").cloned().ok_or_else(|| Error(format!("{what}: no index")))?;
            let repeat = obj(vec![("count", count), ("index", index)]);
            vec![group(name.unwrap_or("series"), children(place, refer("item")?)?, vec![("repeat", repeat)])]
        }
        "choose" => {
            let guard = text(node, "guard").ok_or_else(|| Error(format!("{what}: no guard")))?;
            let mut out = vec![];
            for (key, when) in [("then", format!("({guard}) > 0")), ("otherwise", format!("({guard}) > 0 ? 0 : 1"))] {
                if get(node, key).is_some() {
                    let n = format!("{}_{key}", name.unwrap_or("choose"));
                    out.push(group(&n, children(place, refer(key)?)?, vec![("when", s(&when))]));
                }
            }
            out
        }
        "group" => {
            let of = node.get("of").and_then(Json::as_array).ok_or_else(|| Error(format!("{what}: no \"of\"")))?;
            let mut out = vec![];
            for r in of {
                let r = r
                    .as_index()
                    .filter(|&r| r < i)
                    .ok_or_else(|| Error(format!("{what}: {r:?} is not a placement before it")))?;
                out.extend(children(place, r)?);
            }
            // A group adds nothing to its contents' names or places.
            match name {
                Some(n) => vec![group(n, out, vec![])],
                None => out,
            }
        }
        "move" => {
            let mut extra = vec![];
            if let Some(by) = get(node, "by") {
                extra.push(("at", by.clone()));
            }
            turned(&mut extra);
            vec![group(name.unwrap_or("move"), children(place, refer("base")?)?, extra)]
        }
        "joint" => {
            let axis = get(node, "axis").cloned().ok_or_else(|| Error(format!("{what}: no axis")))?;
            let angle = get(node, "angle").cloned().ok_or_else(|| Error(format!("{what}: no angle")))?;
            let mut extra = vec![("turn", Json::Array(vec![obj(vec![("axis", axis), ("angle", angle)])]))];
            if let Some(at) = get(node, "at") {
                extra.push(("pivot", at.clone()));
            }
            vec![group(name.unwrap_or("joint"), children(place, refer("base")?)?, extra)]
        }
        _ => return Err(Error(format!("{what}: unknown placement"))),
    })
}

/// A number list `[x, y, z]` as expressions, or none if every one is `zero`.
fn triple(v: Option<&Json>, zero: f64) -> Option<Json> {
    let a = v?.as_array()?;
    if a.len() != 3 || a.iter().all(|x| x.as_f64() == Some(zero)) {
        return None;
    }
    Some(Json::Array(
        a.iter()
            .map(|x| match x {
                Json::String(t) => s(t),
                x => s(&super::number_text(x.as_f64().unwrap_or(zero))),
            })
            .collect(),
    ))
}

/// A primcad document (version 1): each object a part of its own, placed by
/// a child; a group a child holding those whose `parent` it is.
fn document(doc: &Json) -> Result<Json, Error> {
    let objects = doc.get("objects").and_then(Json::as_array).ok_or_else(|| Error("no \"objects\"".into()))?;
    let name_of = |o: &Json| text(o, "name").unwrap_or_default().to_string();
    let names: Vec<String> = objects.iter().map(name_of).collect();
    let is_group = |o: &Json| o.get("group") == Some(&Json::Bool(true));
    // An object's group, if it names one that is a group and doesn't hold it.
    let parent = |k: usize| -> Option<usize> {
        let p = text(&objects[k], "parent")?;
        let g = names.iter().position(|n| n == p).filter(|&g| is_group(&objects[g]))?;
        let mut at = g;
        for _ in 0..objects.len() {
            if at == k {
                return None;
            }
            match text(&objects[at], "parent").and_then(|p| names.iter().position(|n| n == p)) {
                Some(up) => at = up,
                None => return Some(g),
            }
        }
        None
    };
    let parents: Vec<Option<usize>> = (0..objects.len()).map(parent).collect();
    let mut parts = vec![];
    for o in objects.iter().filter(|o| !is_group(o)) {
        let key = text(o, "primitive").ok_or_else(|| Error(format!("object {}: no primitive", name_of(o))))?;
        let mut part = vec![("name", s(&name_of(o))), ("node", s(key))];
        if let Some(v) = get(o, "values").filter(|v| v.as_object().is_some_and(|o| !o.is_empty())) {
            part.push(("values", v.clone()));
        }
        parts.push(obj(part));
    }
    fn kids(objects: &[Json], parents: &[Option<usize>], of: Option<usize>) -> Vec<Json> {
        (0..objects.len())
            .filter(|&k| parents[k] == of)
            .map(|k| {
                let o = &objects[k];
                let name = text(o, "name").unwrap_or_default();
                let mut out = vec![("name", s(name))];
                if o.get("group") == Some(&Json::Bool(true)) {
                    out.push(("children", Json::Array(kids(objects, parents, Some(k)))));
                } else {
                    out.push(("part", s(name)));
                }
                if let Some(at) = triple(o.get("at"), 0.0) {
                    out.push(("at", at));
                }
                if let Some(Json::Array(r)) = triple(o.get("rotate"), 0.0) {
                    let turns = r
                        .into_iter()
                        .enumerate()
                        .filter(|(_, a)| a.as_str() != Some("0"))
                        .map(|(i, a)| obj(vec![("axis", s(super::AXES[i])), ("angle", a)]))
                        .collect();
                    out.push(("turn", Json::Array(turns)));
                }
                if let Some(sc) = triple(o.get("scale"), 1.0) {
                    out.push(("scale", sc));
                }
                if o.get("hidden") == Some(&Json::Bool(true)) {
                    out.push(("hidden", Json::Bool(true)));
                }
                obj(out)
            })
            .collect()
    }
    Ok(obj(vec![
        ("format", s(super::FORMAT)),
        ("version", s(super::VERSION)),
        ("parts", Json::Array(parts)),
        ("children", Json::Array(kids(objects, &parents, None))),
    ]))
}
