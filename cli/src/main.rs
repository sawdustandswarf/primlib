//! primlib on the command line: the library's nodes as files, their checks,
//! their meshes for a slicer, and older files upgraded to nodes (0.3).
//!
//!     primlib list
//!     primlib export KEY [--set NAME=VALUE ...] [--title TITLE] [--embed] [-o FILE.prim]
//!     primlib export KEY --legacy [--embed | --recipe] ...   (prim 0.1, 1 and 2, as the Python writes)
//!     primlib check KEY|FILE [--set NAME=VALUE ...]
//!     primlib mesh KEY|FILE [--set NAME=VALUE ...] [--print] -o FILE.stl|FILE.3mf
//!     primlib upgrade PATH ... [--write]
//!     primlib baseline [-o FILE.json] [--against FILE.json]
//!     primlib docs [DIR]
//!     primlib markdown [DIR] [--check]
//!     primlib fcstd KEY|FILE [--set NAME=VALUE ...] [--name NAME] -o FILE.FCStd
//!     primlib print-check KEY|FILE [--set NAME=VALUE ...]
//!         [--max-overhang 45] [--rate 15] [--density 1.27]
//!
//! A FILE is any `.prim` or `.pcad`: a node, or an older form read as one.
//! `export --legacy` writes what the Python's `python3 -m primlib export`
//! writes, byte for byte.

mod docs;
mod draw;
mod fcstd;
mod figures;
mod markdown;
mod path_page;
mod signoff;
mod spec;
mod spec_topeak;
mod zip;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use primlib_prim::composite::{Document as Declared, document, record_composite};
use primlib_prim::json::{self, Value as Json};
use primlib_prim::mesh::{bounds, closed, steepest_overhang, stl, three_mf, volume};
use primlib_prim::node::{self, Body, Node, library, upgrade};
use primlib_prim::record::record;
use primlib_prim::{Document, Error, assemblies, dumps, primitives, recipes};

const USAGE: &str = "usage: primlib list
       primlib export KEY [--set NAME=VALUE ...] [--title TITLE] [--embed] [-o FILE.prim]
       primlib export KEY --legacy [--embed | --recipe] [--set NAME=VALUE ...] [--title TITLE] [-o FILE.prim]
       primlib check KEY|FILE [--set NAME=VALUE ...]
       primlib mesh KEY|FILE [--set NAME=VALUE ...] [--print] -o FILE.stl|FILE.3mf
       primlib upgrade PATH ... [--write]
       primlib baseline [-o FILE.json] [--against FILE.json]
       primlib docs [DIR]
       primlib markdown [DIR] [--check]
       primlib fcstd KEY|FILE [--set NAME=VALUE ...] [--name NAME] -o FILE.FCStd
       primlib print-check KEY|FILE [--set NAME=VALUE ...] [--max-overhang 45] [--rate 15] [--density 1.27]";

/// A command's arguments: the one positional, `--set`s, `-o`, `--print`.
#[derive(Debug, Default)]
struct Args {
    target: Option<String>,
    /// `upgrade`'s paths after the first.
    more: Vec<String>,
    values: Vec<(String, String)>,
    output: Option<String>,
    print: bool,
    /// `export --embed`: the library's definition (versions 1 and 2), not the part (0.1).
    embed: bool,
    /// `export --recipe`: a recipe or assembly as a recipe file of
    /// primitives (0.1), its names, parts and placements written out.
    recipe: bool,
    /// `markdown --check`: say which Markdown pages are out of date, write nothing.
    check: bool,
    /// `export --legacy`: the Python's files (prim 0.1, 1 and 2).
    legacy: bool,
    /// `upgrade --write`: write each file upgraded (keeping the old as NAME.vVERSION).
    write: bool,
    /// `--against`, `--max-overhang`, `--rate`, `--density`, `--name`, `--title`.
    options: Vec<(String, String)>,
}

impl Args {
    fn option(&self, name: &str) -> Option<&str> {
        self.options.iter().rev().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    fn number(&self, name: &str, default: f64) -> Result<f64, Error> {
        self.option(name).map_or(Ok(default), |v| v.parse().map_err(|_| Error(format!("--{name} {v:?}: a number"))))
    }
}

fn parse(args: &[String]) -> Result<Args, Error> {
    let mut out = Args::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut next = |flag: &str| it.next().cloned().ok_or_else(|| Error(format!("{flag} needs a value")));
        match a.as_str() {
            "--set" => {
                let pair = next("--set")?;
                match pair.split_once('=') {
                    Some((k, v)) if !k.trim().is_empty() => out.values.push((k.trim().into(), v.trim().into())),
                    _ => return Err(Error(format!("--set takes NAME=VALUE, not {pair:?}"))),
                }
            }
            "-o" | "--output" => out.output = Some(next("-o")?),
            "--print" => out.print = true,
            "--embed" => out.embed = true,
            "--recipe" => out.recipe = true,
            "--check" => out.check = true,
            "--legacy" => out.legacy = true,
            "--write" => out.write = true,
            "--against" | "--max-overhang" | "--rate" | "--density" | "--name" | "--title" => {
                let v = next(a)?;
                out.options.push((a[2..].to_string(), v));
            }
            flag if flag.starts_with('-') && flag.len() > 1 => return Err(Error(format!("no option {flag}"))),
            _ if out.target.is_none() => out.target = Some(a.clone()),
            _ => out.more.push(a.clone()),
        }
    }
    Ok(out)
}

fn list() -> Result<(), Error> {
    for e in library::entries() {
        println!("{:22} {}{}", e.key, e.title, if e.composite { "  (composite)" } else { "" });
    }
    Ok(())
}

/// `key` at `values` as a node file: a `use` of the library's node (its
/// key, title and values), or with `embed` the node itself, its values in it.
fn export_node(key: &str, values: &[(String, String)], title: Option<&str>, embed: bool) -> Result<String, Error> {
    let node = library::get(key)?;
    let mut given: Vec<(String, String)> = vec![];
    for (k, v) in values {
        given.retain(|(n, _)| n != k);
        given.push((k.clone(), v.clone()));
    }
    let failed = node.expand(&given)?.failed;
    if !failed.is_empty() {
        return Err(Error(format!("{key}: {}", failed.join("; "))));
    }
    if embed {
        let mut n = (*node).clone();
        n.head.values = given;
        if let Some(t) = title {
            n.head.title = t.to_string();
        }
        return Ok(n.to_text());
    }
    let s = |t: &str| Json::String(t.to_string());
    let mut doc =
        vec![("format".to_string(), s(node::FORMAT)), ("version".into(), s(node::VERSION)), ("use".into(), s(key))];
    doc.push(("title".into(), s(title.unwrap_or(&node.head.title))));
    if !given.is_empty() {
        doc.push(("values".into(), Json::Object(given.into_iter().map(|(k, v)| (k, Json::String(v))).collect())));
    }
    Ok(node::dumps(&Json::Object(doc)))
}

/// `key` at `values` as a `.prim` file: a part (version 0.1: its key,
/// `title` or the definition's, and every parameter's value, `compact`),
/// or with `embed` the library's definition itself (versions 1 and 2, for a
/// reader without the library).
fn legacy_export(
    key: &str,
    values: &[(String, String)],
    title: Option<&str>,
    embed: bool,
    as_recipe: bool,
) -> Result<String, Error> {
    let mut doc = match document(key) {
        Some(Declared::Primitive(p)) => record(p)?,
        Some(Declared::Composite(c)) => record_composite(c).map_err(|e| Error(format!("{key}: {e}")))?,
        None => {
            let mut all: Vec<&str> = primitives::available().iter().map(|p| p.key()).collect();
            all.extend(recipes::available().iter().chain(&assemblies::available()).map(|c| c.key()));
            return Err(Error(format!("no primitive, recipe or assembly {key:?}; there are: {}", all.join(", "))));
        }
    };
    let params: Vec<&str> = doc
        .get("params")
        .and_then(Json::as_array)
        .unwrap_or_default()
        .iter()
        .filter_map(|p| p.get("name").and_then(Json::as_str))
        .collect();
    let mut unknown: Vec<&str> = values.iter().map(|(k, _)| k.as_str()).filter(|k| !params.contains(k)).collect();
    if !unknown.is_empty() {
        unknown.sort();
        unknown.dedup();
        return Err(Error(format!("{key} has no parameter {}", unknown.join(", "))));
    }
    let parsed = Document::parse(&dumps(&doc)?)?;
    let failed = parsed.failed_checks(&parsed.names(values)?)?;
    if !failed.is_empty() {
        return Err(Error(format!("{key}: {}", failed.join("; "))));
    }
    if !values.is_empty() {
        // Each name once, the last given, in the order first given (a dict's).
        let mut kept: Vec<(String, Json)> = vec![];
        for (k, v) in values {
            match kept.iter_mut().find(|(n, _)| n == k) {
                Some(slot) => slot.1 = Json::String(v.clone()),
                None => kept.push((k.clone(), Json::String(v.clone()))),
            }
        }
        if let Json::Object(fields) = &mut doc {
            fields.push(("values".into(), Json::Object(kept)));
        }
    }
    if embed {
        return dumps(&doc);
    }
    if as_recipe && doc.get("parts").is_none() {
        return Err(Error(format!("{key}: a primitive; --recipe is for a recipe or assembly")));
    }
    let mut part = if as_recipe { primlib_prim::compact::recipe(&doc)? } else { primlib_prim::compact::compact(&doc)? };
    if let (Some(title), Json::Object(fields)) = (title, &mut part) {
        fields.iter_mut().find(|(k, _)| k == "title").unwrap().1 = Json::String(title.to_string());
    }
    primlib_prim::compact::dumps_part(&part, &doc)
}

/// Every primitive at its defaults, one line each: closed (`valid`), its
/// pieces (`solids`), volume and box, rounded to 1e-6.
fn baseline() -> Result<Vec<(String, Json)>, Error> {
    let round = |v: f64| Json::Number((v * 1e6).round() / 1e6 + 0.0);
    let mut out = vec![];
    for p in primitives::available() {
        let measured = library::get(p.key()).and_then(|n| n.meshes(&[], false));
        let fields = match measured {
            Ok(meshes) => {
                let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
                for (a, b) in meshes.iter().filter_map(bounds) {
                    for i in 0..3 {
                        lo[i] = lo[i].min(a.at(i));
                        hi[i] = hi[i].max(b.at(i));
                    }
                }
                vec![
                    ("built", Json::Bool(true)),
                    ("valid", Json::Bool(meshes.iter().all(closed))),
                    ("solids", Json::Int(meshes.len() as i64)),
                    ("volume", round(meshes.iter().map(volume).sum())),
                    ("box", Json::Array(lo.into_iter().chain(hi).map(round).collect())),
                ]
            }
            Err(e) => vec![("built", Json::Bool(false)), ("error", Json::String(e.0))],
        };
        out.push((p.key().to_string(), Json::Object(fields.into_iter().map(|(k, v)| (k.into(), v)).collect())));
    }
    Ok(out)
}

fn baseline_text(rows: &[(String, Json)]) -> String {
    let lines: Vec<String> =
        rows.iter().map(|(k, v)| format!("  {}: {}", json::quote(k, false), json::to_string(v))).collect();
    format!("{{\n{}\n}}\n", lines.join(",\n"))
}

/// The keys whose rows differ between `before` and `now`, each with both.
fn baseline_diff(before: &Json, now: &[(String, Json)]) -> Vec<String> {
    let before = before.as_object().unwrap_or_default();
    let mut keys: Vec<&str> =
        before.iter().map(|(k, _)| k.as_str()).chain(now.iter().map(|(k, _)| k.as_str())).collect();
    keys.sort();
    keys.dedup();
    let row = |rows: &[(String, Json)], k: &str| rows.iter().find(|(n, _)| n == k).map(|(_, v)| json::to_string(v));
    keys.into_iter()
        .filter_map(|k| {
            let (a, b) = (row(before, k), row(now, k));
            let none = || "none".to_string();
            (a != b).then(|| format!("{k}:\n  before {}\n  now    {}", a.unwrap_or_else(none), b.unwrap_or_else(none)))
        })
        .collect()
}

/// Each printed part on the bed as modelled: the steepest overhang, size,
/// volume, mass and a rough time (volume / rate). False if one fails.
fn print_check(doc: &Node, a: &Args) -> Result<bool, Error> {
    let (limit, rate, density) = (a.number("max-overhang", 45.0)?, a.number("rate", 15.0)?, a.number("density", 1.27)?);
    let (mut failed, mut total) = (vec![], 0.0);
    for (m, count) in doc.printed(&a.values)? {
        let name = if m.name.is_empty() { doc.key().to_string() } else { m.name.clone() };
        let Some((lo, hi)) = bounds(&m) else {
            println!("{name}: no solid");
            failed.push(name);
            continue;
        };
        let (over, at) = steepest_overhang(&m);
        let cm3 = volume(&m) / 1000.0;
        total += cm3 * count as f64;
        let ok = closed(&m) && over <= limit + 1e-3;
        if !ok {
            failed.push(name.clone());
        }
        let times = if count > 1 { format!(" x{count}") } else { String::new() };
        println!(
            "{name}{times}: closed {}, {:.1} x {:.1} x {:.1}, overhang {over:.1} deg at {at:.1} up, {cm3:.2} cm3, {:.1} g, ~{:.0} min{}",
            closed(&m),
            hi.x - lo.x,
            hi.y - lo.y,
            hi.z - lo.z,
            cm3 * density,
            cm3 / rate * 60.0,
            if ok { "" } else { "  <-- FAIL" }
        );
    }
    println!("total {total:.2} cm3, {:.1} g, ~{:.0} min at {rate} cm3/h", total * density, total / rate * 60.0);
    if failed.is_empty() {
        println!("PASS");
    } else {
        println!("FAIL: {} (overhang over {limit} deg, or not closed)", failed.join(", "));
    }
    Ok(failed.is_empty())
}

/// A library key, or a file (any form, read as a node).
fn load(target: &str) -> Result<Arc<Node>, Error> {
    if library::has(target) && !Path::new(target).exists() {
        return library::get(target);
    }
    library::read(Path::new(target))
}

/// The `.prim` and `.pcad` files at `path`: itself, or those under it.
fn files_under(path: &Path, out: &mut Vec<PathBuf>) -> Result<(), Error> {
    if path.is_dir() {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(path)
            .map_err(|e| Error(format!("{}: {e}", path.display())))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        entries.sort();
        for p in entries {
            let hidden = p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with('.') || n == "target");
            if !hidden {
                files_under(&p, out)?;
            }
        }
    } else if path.extension().is_some_and(|e| e == "prim" || e == "pcad") {
        out.push(path.to_path_buf());
    }
    Ok(())
}

/// Where an older file is kept when it is upgraded: beside it, named by the
/// version it was (`lid.prim.v2`, `bikebox_1.prim.v0.1`, `kit.pcad.v1`).
fn kept_as(path: &Path, old: &Json) -> PathBuf {
    let version = match old.get("version") {
        Some(Json::String(v)) => v.clone(),
        Some(Json::Int(n)) => format!("{n}"),
        Some(Json::Number(n)) => format!("{n}"),
        _ => "0".into(),
    };
    PathBuf::from(format!("{}.v{version}", path.display()))
}

/// Each file at `paths` upgraded to a node: said, and with `write`
/// written in place, the old file kept beside it (`kept_as`). False if one won't.
fn upgrade_files(paths: &[String], write: bool) -> Result<bool, Error> {
    let mut files = vec![];
    for p in paths {
        files_under(Path::new(p), &mut files)?;
    }
    let (mut done, mut failed) = (0, 0);
    for path in &files {
        let outcome = std::fs::read_to_string(path)
            .map_err(|e| Error(e.to_string()))
            .and_then(|t| json::parse(&t))
            .and_then(|old| {
                let (doc, form) = upgrade::upgrade(&old)?;
                // Read back as a node: it must stand on its own before it is written.
                let dir = path.parent().unwrap_or(Path::new("."));
                Node::from_json(&doc, &library::Files { dir: dir.to_path_buf() })?;
                Ok((doc, form, kept_as(path, &old)))
            });
        match outcome {
            Ok((_, upgrade::Form::Node, _)) => println!("{}: node 0.3 already", path.display()),
            Ok((doc, form, kept)) => {
                if write {
                    // An earlier copy of the same version is the same file: keep the first.
                    if !kept.exists() {
                        std::fs::copy(path, &kept).map_err(|e| Error(format!("{}: {e}", kept.display())))?;
                    }
                    std::fs::write(path, node::dumps(&doc)).map_err(|e| Error(format!("{}: {e}", path.display())))?;
                }
                let note = if write { format!(", written; the old kept as {}", kept.display()) } else { String::new() };
                println!("{}: {} -> node 0.3{note}", path.display(), form.describe());
                done += 1;
            }
            Err(e) => {
                println!("{}: won't upgrade: {e}", path.display());
                failed += 1;
            }
        }
    }
    let verb = if write { "upgraded" } else { "to upgrade (--write to write them)" };
    println!("{} files: {done} {verb}, {failed} won't", files.len());
    Ok(failed == 0)
}

fn run(args: &[String]) -> Result<ExitCode, Error> {
    let (cmd, rest) = args.split_first().ok_or_else(|| Error(USAGE.into()))?;
    let a = parse(rest)?;
    if !a.more.is_empty() && cmd != "upgrade" {
        return Err(Error(format!("one target only, not {:?} too", a.more[0])));
    }
    let target = || a.target.clone().ok_or_else(|| Error(format!("{cmd} needs a target\n{USAGE}")));
    match cmd.as_str() {
        "list" => list()?,
        "export" => {
            let text = if a.legacy || a.recipe {
                legacy_export(&target()?, &a.values, a.option("title"), a.embed, a.recipe)?
            } else {
                export_node(&target()?, &a.values, a.option("title"), a.embed)?
            };
            match &a.output {
                Some(path) => std::fs::write(path, text).map_err(|e| Error(format!("{path}: {e}")))?,
                None => print!("{text}"),
            }
        }
        "check" => {
            let doc = load(&target()?)?;
            let failed = doc.expand(&a.values)?.failed;
            for message in &failed {
                println!("{}: {message}", doc.key());
            }
            if !failed.is_empty() {
                return Ok(ExitCode::FAILURE);
            }
        }
        "mesh" => {
            let doc = load(&target()?)?;
            let path = a.output.clone().ok_or_else(|| Error("mesh needs -o FILE.stl or FILE.3mf".into()))?;
            let meshes = doc.meshes(&a.values, a.print)?;
            let bytes = match path.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()) {
                Some(e) if e == "stl" => stl(&meshes),
                Some(e) if e == "3mf" => three_mf(&meshes),
                _ => return Err(Error(format!("{path}: .stl or .3mf"))),
            };
            std::fs::write(&path, bytes).map_err(|e| Error(format!("{path}: {e}")))?;
            let triangles: usize = meshes.iter().map(|m| m.triangles.len()).sum();
            eprintln!("{path}: {} pieces, {triangles} triangles", meshes.len());
        }
        "baseline" => {
            let rows = baseline()?;
            if let Some(path) = &a.output {
                std::fs::write(path, baseline_text(&rows)).map_err(|e| Error(format!("{path}: {e}")))?;
            }
            match a.option("against") {
                Some(path) => {
                    let text = std::fs::read_to_string(path).map_err(|e| Error(format!("{path}: {e}")))?;
                    let differ = baseline_diff(&json::parse(&text)?, &rows);
                    if !differ.is_empty() {
                        println!("{}", differ.join("\n"));
                        return Ok(ExitCode::FAILURE);
                    }
                    println!("same: {} primitives", rows.len());
                }
                None if a.output.is_none() => print!("{}", baseline_text(&rows)),
                None => {}
            }
        }
        "docs" => {
            let root = a.target.clone().unwrap_or_else(|| ".".into());
            for path in docs::write_all(std::path::Path::new(&root))? {
                println!("wrote {}", path.display());
            }
            for path in markdown::write_all(std::path::Path::new(&root))? {
                println!("wrote {}", path.display());
            }
        }
        "markdown" => {
            let root = a.target.clone().unwrap_or_else(|| ".".into());
            let root = std::path::Path::new(&root);
            if a.check {
                let stale = markdown::out_of_date(root)?;
                for path in &stale {
                    println!("out of date: {}", path.display());
                }
                if !stale.is_empty() {
                    println!("run: primlib markdown {}", root.display());
                    return Ok(ExitCode::FAILURE);
                }
                println!("up to date: {} pages", markdown::pages(root).len());
            } else {
                for path in markdown::write_all(root)? {
                    println!("wrote {}", path.display());
                }
            }
        }
        "upgrade" => {
            let mut paths = vec![target()?];
            paths.extend(a.more.iter().cloned());
            if !upgrade_files(&paths, a.write)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        "fcstd" => {
            let doc = load(&target()?)?;
            let Body::Shape = doc.body else {
                return Err(Error("fcstd: a shape (composites come later, R9d)".into()));
            };
            let prim = &doc.head;
            let path = a.output.clone().ok_or_else(|| Error("fcstd needs -o FILE.FCStd".into()))?;
            let name = a.option("name").map_or_else(|| fcstd::default_name(&prim.primitive), String::from);
            let bytes = fcstd::write(prim, &a.values, &name)?;
            std::fs::write(&path, bytes).map_err(|e| Error(format!("{path}: {e}")))?;
        }
        "print-check" => {
            if !print_check(&*load(&target()?)?, &a)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        "-h" | "--help" | "help" => println!("{USAGE}"),
        _ => return Err(Error(format!("no command {cmd:?}\n{USAGE}"))),
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run(&args).unwrap_or_else(|e| {
        eprintln!("primlib: {e}");
        ExitCode::FAILURE
    })
}
