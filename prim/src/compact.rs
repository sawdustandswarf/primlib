//! Version 0.1: a `.prim` file is a part (docs/FORMAT.md). It names a
//! primitive, recipe or assembly of the library by its key, gives the part a
//! title, and gives every parameter its value: a number (mm or degrees) or
//! text. How the part is built is the library's definition, not the file's.
//!
//! A reader expands it to the library's definition (versions 1 and 2, as
//! `--embed` writes) at the file's values, and reads that; a writer compacts
//! one of those to the part.
//!
//! A recipe file (`"kind": "recipe"` or `"assembly"`, with `parts`) is a
//! recipe of its own: its values, its names, its parts (each a primitive of
//! the library, by key, bound by expressions) and its placements. A reader
//! takes each part's definition from the library; `recipe` writes one from a
//! definition, brought to primitives (`flat`).

use crate::Error;
use crate::composite::{self, record_composite};
use crate::json::{self, Value as Json};
use crate::record::record;

/// The version of a part file.
pub const PART_VERSION: &str = "0.1";

/// Whether `doc` is a part file (version 0.1).
pub fn is_part(doc: &Json) -> bool {
    doc.get("version").and_then(Json::as_str) == Some(PART_VERSION)
}

/// The library's definition `key`, recorded.
fn definition(key: &str) -> Result<Json, Error> {
    match composite::document(key) {
        Some(composite::Document::Primitive(p)) => record(p),
        Some(composite::Document::Composite(c)) => record_composite(c),
        None => Err(Error(format!("{key}: no primitive, recipe or assembly of that name in this library"))),
    }
}

/// A definition's parameters: each name and its default.
fn params(doc: &Json) -> Vec<(String, String)> {
    doc.get("params")
        .and_then(Json::as_array)
        .unwrap_or_default()
        .iter()
        .filter_map(|p| {
            let name = p.get("name").and_then(Json::as_str)?;
            Some((name.to_string(), p.get("default").and_then(Json::as_str).unwrap_or_default().to_string()))
        })
        .collect()
}

/// The unit a default is written with, if it is a number and a unit
/// (`90 deg`): the value goes back with it, as FreeCAD wants it there.
fn unit(default: &str) -> Option<&str> {
    let mut words = default.split_whitespace();
    let (number, unit, rest) = (words.next()?, words.next()?, words.next());
    let is_number = number.parse::<f64>().is_ok();
    (is_number && rest.is_none() && unit.chars().all(|c| c.is_ascii_alphabetic())).then_some(unit)
}

/// A part file (version 0.1) as the library's definition at its values; a
/// recipe file as its own definition, with its parts' from the library.
pub fn expand(doc: &Json) -> Result<Json, Error> {
    if doc.get("parts").is_some() {
        return expand_recipe(doc);
    }
    let key = doc.get("primitive").and_then(Json::as_str).ok_or_else(|| Error("no \"primitive\"".into()))?;
    let mut full = definition(key)?;
    let defined = params(&full);
    let given = match doc.get("params") {
        None | Some(Json::Null) => vec![],
        Some(v) => v.as_object().ok_or_else(|| Error(format!("{key}: \"params\" is not an object")))?.to_vec(),
    };
    let mut values = vec![];
    for (name, v) in given {
        let Some((_, default)) = defined.iter().find(|(n, _)| *n == name) else {
            return Err(Error(format!("{key} has no parameter {name}")));
        };
        let expr = match &v {
            Json::String(s) => format!("'{s}"),
            Json::Int(i) => i.to_string(),
            Json::Number(n) => format!("{n}"),
            _ => return Err(Error(format!("{key}: {name} is a number or text, not {}", crate::json::to_string(&v)))),
        };
        let expr = match (&v, unit(default)) {
            (Json::String(_), _) | (_, None) => expr,
            (_, Some(u)) => format!("{expr} {u}"),
        };
        values.push((name, Json::String(expr)));
    }
    if let Json::Object(out) = &mut full
        && !values.is_empty()
    {
        out.push(("values".into(), Json::Object(values)));
    }
    Ok(full)
}

/// A recipe file (version 0.1) as a definition (version 2): its values as
/// its parameters' defaults, its names as `derived`, and in `uses` each
/// part's definition from the library.
fn expand_recipe(doc: &Json) -> Result<Json, Error> {
    let key = doc.get("primitive").and_then(Json::as_str).ok_or_else(|| Error("no \"primitive\"".into()))?;
    let at = |e: String| Error(format!("{key}: {e}"));
    let kind = match doc.get("kind").and_then(Json::as_str) {
        Some(k @ ("recipe" | "assembly")) => k,
        k => return Err(at(format!("kind {k:?}: a recipe file is a \"recipe\" or an \"assembly\""))),
    };
    let s = |v: &str| Json::String(v.to_string());
    let obj = |f: Vec<(&str, Json)>| Json::Object(f.into_iter().map(|(k, v)| (k.to_string(), v)).collect());
    let mut params = vec![];
    for (name, v) in doc.get("params").and_then(Json::as_object).unwrap_or_default() {
        let default = match v {
            Json::String(t) => format!("'{t}"),
            Json::Int(i) => i.to_string(),
            Json::Number(n) => format!("{n}"),
            _ => return Err(at(format!("{name} is a number or text, not {}", json::to_string(v)))),
        };
        params.push(obj(vec![
            ("name", s(name)),
            ("default", s(&default)),
            ("note", Json::Null),
            ("group", Json::Null),
        ]));
    }
    let mut derived = vec![];
    for (name, e) in doc.get("names").and_then(Json::as_object).unwrap_or_default() {
        let e = e.as_str().ok_or_else(|| at(format!("name {name} is not an expression")))?;
        derived.push(obj(vec![("name", s(name)), ("expr", s(e)), ("note", Json::Null)]));
    }
    let names: Vec<String> =
        params.iter().filter_map(|p| p.get("name").and_then(Json::as_str)).map(String::from).collect();
    let mut parts = vec![];
    let mut uses: Vec<(String, Json)> = vec![];
    for p in doc.get("parts").and_then(Json::as_array).ok_or_else(|| at("\"parts\" is not a list".into()))? {
        let get = |k: &str| p.get(k).cloned().unwrap_or(Json::Null);
        let primitive =
            p.get("primitive").and_then(Json::as_str).ok_or_else(|| at("a part without \"primitive\"".into()))?;
        if !uses.iter().any(|(k, _)| k == primitive) {
            uses.push((primitive.to_string(), definition(primitive).map_err(|e| at(e.0))?));
        }
        let theirs: Vec<String> = params_of(&uses.iter().find(|(k, _)| k == primitive).expect("just added").1);
        let mut bind = p.get("bind").and_then(Json::as_object).unwrap_or_default().to_vec();
        // A part takes the recipe's parameter of its name, unless it binds it.
        crate::flat::take_params(&mut bind, &names, &theirs);
        parts.push(obj(vec![
            ("name", get("name")),
            ("primitive", s(primitive)),
            ("bind", Json::Object(bind)),
            ("mirror", get("mirror")),
            ("colour", get("colour")),
            ("pieces", get("pieces")),
            ("print", Json::Bool(matches!(p.get("print"), Some(Json::Bool(true))))),
        ]));
    }
    let place = doc.get("place").and_then(Json::as_array).ok_or_else(|| at("\"place\" is not a list".into()))?;
    let result = match doc.get("result") {
        Some(r) => r.clone(),
        None => Json::Int(place.len().checked_sub(1).ok_or_else(|| at("nothing placed".into()))? as i64),
    };
    let title = doc.get("title").cloned().unwrap_or_else(|| s(key));
    Ok(obj(vec![
        ("format", s(crate::FORMAT)),
        ("version", Json::Int(2)),
        ("kind", s(kind)),
        ("primitive", s(key)),
        ("title", title),
        ("params", Json::Array(params)),
        ("fixed", Json::Array(vec![])),
        ("derived", Json::Array(derived)),
        ("checks", Json::Array(vec![])),
        ("slots", doc.get("slots").cloned().unwrap_or(Json::Int(8))),
        ("result", result),
        ("motion", doc.get("motion").cloned().unwrap_or(Json::Array(vec![]))),
        ("parts", Json::Array(parts)),
        ("place", Json::Array(place.to_vec())),
        ("uses", Json::Object(uses)),
    ]))
}

fn params_of(d: &Json) -> Vec<String> {
    params(d).into_iter().map(|(n, _)| n).collect()
}

/// A recipe or assembly of the library (`full`, at its `values` if it has
/// them) as a recipe file: its values, and its names, parts and placements
/// brought to primitives (`flat::flatten`). Its checks are left out; each
/// primitive's still hold.
pub fn recipe(full: &Json) -> Result<Json, Error> {
    let part = compact(full)?;
    let mut flat = crate::flat::flatten(full)?;
    crate::flat::tidy(&mut flat);
    let get = |k: &str| flat.get(k).cloned().unwrap_or(Json::Null);
    let s = |v: &str| Json::String(v.to_string());
    let names = flat
        .get("derived")
        .and_then(Json::as_array)
        .unwrap_or_default()
        .iter()
        .filter_map(|n| Some((n.get("name")?.as_str()?.to_string(), n.get("expr")?.clone())))
        .collect();
    // Each part as short as it reads the same: no empty fields.
    let parts = flat
        .get("parts")
        .and_then(Json::as_array)
        .unwrap_or_default()
        .iter()
        .map(|p| {
            let fields = p.as_object().unwrap_or_default();
            Json::Object(
                fields
                    .iter()
                    .filter(|(k, v)| match (k.as_str(), v) {
                        (_, Json::Null) | ("print", Json::Bool(false)) => false,
                        ("bind", Json::Object(b)) => !b.is_empty(),
                        _ => true,
                    })
                    .cloned()
                    .collect(),
            )
        })
        .collect();
    let place = get("place");
    let last = place.as_array().map_or(0, |p| p.len().saturating_sub(1));
    let mut out = vec![
        ("format".to_string(), s(crate::FORMAT)),
        ("version".into(), s(PART_VERSION)),
        ("kind".into(), get("kind")),
        ("primitive".into(), part.get("primitive").cloned().unwrap_or(Json::Null)),
        ("title".into(), part.get("title").cloned().unwrap_or(Json::Null)),
        ("params".into(), part.get("params").cloned().unwrap_or(Json::Object(vec![]))),
        ("names".into(), Json::Object(names)),
        ("parts".into(), Json::Array(parts)),
        ("place".into(), place),
    ];
    if flat.get("result").and_then(Json::as_index) != Some(last) {
        out.push(("result".into(), get("result")));
    }
    if flat.get("slots").and_then(Json::as_index) != Some(8) {
        out.push(("slots".into(), get("slots")));
    }
    if flat.get("motion").and_then(Json::as_array).is_some_and(|m| !m.is_empty()) {
        out.push(("motion".into(), get("motion")));
    }
    Ok(Json::Object(out))
}

/// A number as a part file writes it: whole numbers without a point, the
/// rest to nine places.
fn plain(n: f64) -> Json {
    let n = (n * 1e9).round() / 1e9 + 0.0;
    if n.fract() == 0.0 && n.abs() < 1e15 { Json::Int(n as i64) } else { Json::Number(n) }
}

/// Part or recipe file `part` as text for `full`, its definition: as
/// `dumps`, but its values a line each, in the definition's order, a blank
/// line between the definition's groups, so it reads as the definition's
/// page does; a recipe file's names, parts and placements a line each.
pub fn dumps_part(part: &Json, full: &Json) -> Result<String, Error> {
    let groups: Vec<(String, Option<String>)> = full
        .get("params")
        .and_then(Json::as_array)
        .unwrap_or_default()
        .iter()
        .filter_map(|p| {
            let name = p.get("name").and_then(Json::as_str)?;
            Some((name.to_string(), p.get("group").and_then(Json::as_str).map(str::to_string)))
        })
        .collect();
    let fields = part.as_object().ok_or_else(|| Error("a part is an object".into()))?;
    let mut out = String::from("{");
    for (n, (k, v)) in fields.iter().enumerate() {
        let comma = if n + 1 < fields.len() { "," } else { "" };
        let key = json::quote(k, true);
        match (k.as_str(), v.as_object()) {
            ("params", Some(values)) if !values.is_empty() => {
                out.push_str(&format!("\n  {key}: {{"));
                let group = |name: &str| groups.iter().find(|(g, _)| g == name).and_then(|(_, g)| g.clone());
                for (j, (name, value)) in values.iter().enumerate() {
                    if j > 0 && group(name) != group(&values[j - 1].0) {
                        out.push('\n');
                    }
                    let c = if j + 1 < values.len() { "," } else { "" };
                    out.push_str(&format!("\n    {}: {}{c}", json::quote(name, true), json::to_string(value)));
                }
                out.push_str(&format!("\n  }}{comma}"));
            }
            ("names", Some(names)) if !names.is_empty() => {
                out.push_str(&format!("\n  {key}: {{"));
                for (j, (name, e)) in names.iter().enumerate() {
                    let c = if j + 1 < names.len() { "," } else { "" };
                    out.push_str(&format!("\n    {}: {}{c}", json::quote(name, true), json::to_string(e)));
                }
                out.push_str(&format!("\n  }}{comma}"));
            }
            ("parts" | "place", _) if v.as_array().is_some_and(|a| !a.is_empty()) => {
                let rows = v.as_array().unwrap_or_default();
                out.push_str(&format!("\n  {key}: ["));
                for (j, row) in rows.iter().enumerate() {
                    let c = if j + 1 < rows.len() { "," } else { "" };
                    out.push_str(&format!("\n    {}{c}", json::to_string(row)));
                }
                out.push_str(&format!("\n  ]{comma}"));
            }
            _ => out.push_str(&format!("\n  {key}: {}{comma}", json::to_string(v))),
        }
    }
    out.push_str("\n}\n");
    Ok(out)
}

/// A definition of the library's (versions 1 and 2), at its `values` if it
/// has them, as a part file: its key, title, and every parameter's value.
pub fn compact(doc: &Json) -> Result<Json, Error> {
    let key = doc.get("primitive").and_then(Json::as_str).ok_or_else(|| Error("no \"primitive\"".into()))?;
    let title = doc.get("title").and_then(Json::as_str).unwrap_or(key);
    let parsed = crate::Document::parse(&crate::dumps(doc)?)?;
    let env = parsed.names(&[])?;
    let mut values = vec![];
    for (name, _) in params(doc) {
        let v = match env.get(&name) {
            Some(crate::expr::Value::Number(n)) => plain(*n),
            Some(crate::expr::Value::Text(t)) => Json::String(t.clone()),
            None => return Err(Error(format!("{key}: no value for {name}"))),
        };
        values.push((name, v));
    }
    let s = |v: &str| Json::String(v.to_string());
    Ok(Json::Object(vec![
        ("format".into(), s(crate::FORMAT)),
        ("version".into(), s(PART_VERSION)),
        ("primitive".into(), s(key)),
        ("title".into(), s(title)),
        ("params".into(), Json::Object(values)),
    ]))
}
