//! A node as its document: only what differs from the defaults written,
//! one operation, part or child per line so a diff reads well.

use super::{AXES, Body, Child, Formula, Node, Part, Place, Source, What};
use crate::json::{self, Value as Json};

fn s(t: &str) -> Json {
    Json::String(t.to_string())
}

fn f(x: &Formula) -> Json {
    s(x.text())
}

fn point(p: &[Formula; 3]) -> Json {
    Json::Array(p.iter().map(f).collect())
}

fn is(p: &[Formula; 3], v: f64) -> bool {
    p.iter().all(|x| x.constant() == Some(v))
}

fn names(n: &[String]) -> Json {
    Json::Array(n.iter().map(|x| s(x)).collect())
}

fn place(p: &Place, out: &mut Vec<(String, Json)>) {
    if !is(&p.at, 0.0) {
        out.push(("at".into(), point(&p.at)));
    }
    if !p.turn.is_empty() {
        let turns = p
            .turn
            .iter()
            .map(|(a, angle)| Json::Object(vec![("axis".into(), s(AXES[*a])), ("angle".into(), f(angle))]))
            .collect();
        out.push(("turn".into(), Json::Array(turns)));
    }
    if !is(&p.pivot, 0.0) {
        out.push(("pivot".into(), point(&p.pivot)));
    }
    if !is(&p.scale, 1.0) {
        out.push(("scale".into(), point(&p.scale)));
    }
}

pub(crate) fn child(c: &Child) -> Json {
    let mut o = vec![("name".to_string(), s(&c.name))];
    match &c.what {
        What::Part(p) => o.push(("part".into(), s(p))),
        What::Group(cs) => o.push(("children".into(), Json::Array(cs.iter().map(child).collect()))),
        What::Row(r) => {
            let along = format!("{}{}", if r.along.1 { "-" } else { "" }, AXES[r.along.0]);
            let pieces = r
                .pieces
                .iter()
                .map(|(l, p, len)| {
                    (l.to_string(), Json::Object(vec![("part".into(), s(p)), ("length".into(), f(len))]))
                })
                .collect();
            o.push((
                "row".into(),
                Json::Object(vec![
                    ("key".into(), f(&r.key)),
                    ("along".into(), s(&along)),
                    ("gap".into(), f(&r.gap)),
                    ("lead".into(), f(&r.lead)),
                    ("pieces".into(), Json::Object(pieces)),
                ]),
            ));
        }
    }
    place(&c.place, &mut o);
    if let Some(r) = &c.repeat {
        o.push(("repeat".into(), Json::Object(vec![("count".into(), f(&r.count)), ("index".into(), s(&r.index))])));
    }
    if let Some(w) = &c.when {
        o.push(("when".into(), f(w)));
    }
    if c.hidden {
        o.push(("hidden".into(), Json::Bool(true)));
    }
    if let Some(op) = &c.opacity {
        o.push(("opacity".into(), f(op)));
    }
    Json::Object(o)
}

fn part(p: &Part) -> Json {
    let node = match &p.source {
        Source::Key(k) => s(k),
        Source::Inline => p.node.to_json(),
    };
    let mut o = vec![("name".to_string(), s(&p.name)), ("node".into(), node)];
    if !p.values.is_empty() {
        o.push(("values".into(), Json::Object(p.values.iter().map(|(k, v)| (k.clone(), f(v))).collect())));
    }
    if let Some(m) = p.mirror {
        o.push(("mirror".into(), s(AXES[m])));
    }
    if let Some(c) = p.colour {
        o.push(("colour".into(), Json::Array(c.iter().map(|&v| Json::Number(v)).collect())));
    }
    if let Some(n) = &p.pieces {
        o.push(("pieces".into(), names(n)));
    }
    if p.print {
        o.push(("print".into(), Json::Bool(true)));
    }
    if let Some(n) = &p.prints {
        o.push(("prints".into(), names(n)));
    }
    Json::Object(o)
}

impl Node {
    /// Its document (version 0.3).
    pub fn to_json(&self) -> Json {
        let h = &self.head;
        let mut o = vec![("format".to_string(), s(super::FORMAT)), ("version".into(), s(super::VERSION))];
        if !h.primitive.is_empty() {
            o.push(("key".into(), s(&h.primitive)));
        }
        if !h.title.is_empty() {
            o.push(("title".into(), s(&h.title)));
        }
        if !h.params.is_empty() {
            let params = h
                .params
                .iter()
                .map(|p| {
                    let mut q = vec![("name".to_string(), s(&p.name))];
                    if let Some(t) = &p.title {
                        q.push(("title".into(), s(t)));
                    }
                    q.push(("default".into(), s(&p.default)));
                    if !p.note.is_empty() {
                        q.push(("note".into(), s(&p.note)));
                    }
                    if let Some(g) = &p.group {
                        q.push(("group".into(), s(g)));
                    }
                    if p.first_order {
                        q.push(("first_order".into(), Json::Bool(true)));
                    }
                    Json::Object(q)
                })
                .collect();
            o.push(("params".into(), Json::Array(params)));
        }
        for (key, list) in [("fixed", &h.fixed), ("derived", &h.derived)] {
            if !list.is_empty() {
                let named = list
                    .iter()
                    .map(|d| {
                        let mut q = vec![("name".to_string(), s(&d.name)), ("expr".into(), s(&d.expr))];
                        if !d.note.is_empty() {
                            q.push(("note".into(), s(&d.note)));
                        }
                        Json::Object(q)
                    })
                    .collect();
                o.push((key.into(), Json::Array(named)));
            }
        }
        if !h.checks.is_empty() {
            let checks = h
                .checks
                .iter()
                .map(|c| Json::Object(vec![("expr".into(), s(&c.expr)), ("message".into(), s(&c.message))]))
                .collect();
            o.push(("checks".into(), Json::Array(checks)));
        }
        if !h.values.is_empty() {
            o.push(("values".into(), Json::Object(h.values.iter().map(|(k, v)| (k.clone(), s(v))).collect())));
        }
        if !self.motion.is_empty() {
            o.push(("motion".into(), Json::Array(self.motion.iter().map(|t| t.to_json()).collect())));
        }
        match &self.body {
            Body::Shape => {
                if !h.colours.is_empty() {
                    let colours = h
                        .colours
                        .iter()
                        .map(|(k, c)| (k.clone(), Json::Array(c.iter().map(|&v| Json::Number(v)).collect())));
                    o.push(("colours".into(), Json::Object(colours.collect())));
                }
                o.push(("result".into(), Json::Int(h.result as i64)));
                o.push(("ops".into(), Json::Array(h.ops.clone())));
            }
            Body::Composite(c) => {
                o.push(("parts".into(), Json::Array(c.parts.iter().map(part).collect())));
                o.push(("children".into(), Json::Array(c.children.iter().map(child).collect())));
            }
        }
        Json::Object(o)
    }
}

/// A document's text: one key per line, each operation, part, child and
/// track on a line of its own. Ends with a newline.
pub fn dumps(doc: &Json) -> String {
    const LISTS: [&str; 5] = ["ops", "parts", "children", "motion", "params"];
    let mut out = String::from("{");
    let fields = doc.as_object().unwrap_or_default();
    for (n, (k, v)) in fields.iter().enumerate() {
        let comma = if n + 1 < fields.len() { "," } else { "" };
        let key = json::quote(k, false);
        match v.as_array() {
            Some(rows) if LISTS.contains(&k.as_str()) && !rows.is_empty() => {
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
    out
}
