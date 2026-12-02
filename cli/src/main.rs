//! primlib on the command line: the primitives, recipes and assemblies as
//! `.prim` files, their checks, and their meshes for a slicer.
//!
//!     primlib list
//!     primlib export KEY [--set NAME=VALUE ...] [--title TITLE] [--embed | --recipe] [-o FILE.prim]
//!     primlib check FILE.prim [--set NAME=VALUE ...]
//!     primlib mesh KEY|FILE.prim [--set NAME=VALUE ...] [--print] -o FILE.stl|FILE.3mf
//!     primlib baseline [-o FILE.json] [--against FILE.json]
//!     primlib docs [DIR]
//!     primlib markdown [DIR] [--check]
//!     primlib fcstd KEY|FILE.prim [--set NAME=VALUE ...] [--name NAME] -o FILE.FCStd
//!     primlib print-check KEY|FILE.prim [--set NAME=VALUE ...]
//!         [--max-overhang 45] [--rate 15] [--density 1.27]
//!
//! `list`, `export` and `check` are the Python's `python3 -m primlib`;
//! `export` writes the same file, byte for byte.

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

use std::process::ExitCode;

use primlib_prim::composite::{Document as Declared, document, record_composite};
use primlib_prim::json::{self, Value as Json};
use primlib_prim::mesh::{bounds, closed, steepest_overhang, stl, three_mf, volume};
use primlib_prim::record::record;
use primlib_prim::{Document, Error, assemblies, dumps, primitives, recipes};

const USAGE: &str = "usage: primlib list
       primlib export KEY [--set NAME=VALUE ...] [--title TITLE] [--embed | --recipe] [-o FILE.prim]
       primlib check FILE.prim [--set NAME=VALUE ...]
       primlib mesh KEY|FILE.prim [--set NAME=VALUE ...] [--print] -o FILE.stl|FILE.3mf
       primlib baseline [-o FILE.json] [--against FILE.json]
       primlib docs [DIR]
       primlib markdown [DIR] [--check]
       primlib fcstd KEY|FILE.prim [--set NAME=VALUE ...] [--name NAME] -o FILE.FCStd
       primlib print-check KEY|FILE.prim [--set NAME=VALUE ...] [--max-overhang 45] [--rate 15] [--density 1.27]";

/// A command's arguments: the one positional, `--set`s, `-o`, `--print`.
#[derive(Debug, Default)]
struct Args {
    target: Option<String>,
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
            "--against" | "--max-overhang" | "--rate" | "--density" | "--name" | "--title" => {
                let v = next(a)?;
                out.options.push((a[2..].to_string(), v));
            }
            flag if flag.starts_with('-') && flag.len() > 1 => return Err(Error(format!("no option {flag}"))),
            _ if out.target.is_none() => out.target = Some(a.clone()),
            _ => return Err(Error(format!("one {} only, not {a:?} too", "target"))),
        }
    }
    Ok(out)
}

fn list() -> Result<(), Error> {
    for p in primitives::available() {
        println!("{:22} {}", p.key(), p.title());
    }
    for (kind, all) in [("recipe", recipes::available()), ("assembly", assemblies::available())] {
        for c in all {
            println!("{:22} {}  ({kind})", c.key(), c.title());
        }
    }
    Ok(())
}

/// `key` recorded, checked at `values`, the values kept in it.
/// `key` at `values` as a `.prim` file: a part (version 0.1: its key,
/// `title` or the definition's, and every parameter's value, `compact`),
/// or with `embed` the library's definition itself (versions 1 and 2, for a
/// reader without the library).
fn export(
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
        let doc = Document::parse(&dumps(&record(p)?)?)?;
        let measured = doc.names(&[]).and_then(|env| doc.meshes(&env, false));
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
fn print_check(doc: &Document, a: &Args) -> Result<bool, Error> {
    let (limit, rate, density) = (a.number("max-overhang", 45.0)?, a.number("rate", 15.0)?, a.number("density", 1.27)?);
    let env = doc.names(&a.values)?;
    let failed_checks = doc.failed_checks(&env)?;
    if !failed_checks.is_empty() {
        return Err(Error(format!("{}: {}", doc.key(), failed_checks.join("; "))));
    }
    let (mut failed, mut total) = (vec![], 0.0);
    for (m, count) in doc.printed(&env)? {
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

/// A key, or a `.prim` file.
fn load(target: &str) -> Result<Document, Error> {
    if document(target).is_some() && !std::path::Path::new(target).exists() {
        return Document::parse(&export(target, &[], None, true, false)?);
    }
    let text = std::fs::read_to_string(target).map_err(|e| Error(format!("{target}: {e}")))?;
    Document::parse(&text).map_err(|e| Error(format!("{target}: {e}")))
}

fn run(args: &[String]) -> Result<ExitCode, Error> {
    let (cmd, rest) = args.split_first().ok_or_else(|| Error(USAGE.into()))?;
    let a = parse(rest)?;
    let target = || a.target.clone().ok_or_else(|| Error(format!("{cmd} needs a target\n{USAGE}")));
    match cmd.as_str() {
        "list" => list()?,
        "export" => {
            let text = export(&target()?, &a.values, a.option("title"), a.embed, a.recipe)?;
            match &a.output {
                Some(path) => std::fs::write(path, text).map_err(|e| Error(format!("{path}: {e}")))?,
                None => print!("{text}"),
            }
        }
        "check" => {
            let file = target()?;
            let text = std::fs::read_to_string(&file).map_err(|e| Error(format!("{file}: {e}")))?;
            let doc = Document::parse(&text)?;
            let failed = doc.failed_checks(&doc.names(&a.values)?)?;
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
            let env = doc.names(&a.values)?;
            let failed = doc.failed_checks(&env)?;
            if !failed.is_empty() {
                return Err(Error(format!("{}: {}", doc.key(), failed.join("; "))));
            }
            let meshes = doc.meshes(&env, a.print)?;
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
        "fcstd" => {
            let Document::Primitive(prim) = load(&target()?)? else {
                return Err(Error("fcstd: a primitive (recipes come later, R9d)".into()));
            };
            let path = a.output.clone().ok_or_else(|| Error("fcstd needs -o FILE.FCStd".into()))?;
            let name = a.option("name").map_or_else(|| fcstd::default_name(&prim.primitive), String::from);
            let bytes = fcstd::write(&prim, &a.values, &name)?;
            std::fs::write(&path, bytes).map_err(|e| Error(format!("{path}: {e}")))?;
        }
        "print-check" => {
            if !print_check(&load(&target()?)?, &a)? {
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
