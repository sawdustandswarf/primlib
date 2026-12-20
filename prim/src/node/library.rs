//! Where nodes come from: the library (by key: `hinge`, `hybrid_case`) and
//! files (by path, relative to the file that names them). Each is read once
//! and kept: the library's for the program's life, a file's until it changes
//! on disk ([`changed`]). Any older file is upgraded as it is read.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::SystemTime;

use super::{Node, Resolve, upgrade};
use crate::Error;
use crate::composite::{self, Document};
use crate::json;

/// A library entry, without building it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub key: &'static str,
    pub title: &'static str,
    /// Made of other nodes (else a shape).
    pub composite: bool,
}

/// Every key in the library: shapes, then composites.
pub fn entries() -> Vec<Entry> {
    let shapes =
        crate::primitives::available().into_iter().map(|p| Entry { key: p.key(), title: p.title(), composite: false });
    let composites = crate::recipes::available().into_iter().chain(crate::assemblies::available()).map(|c| Entry {
        key: c.key(),
        title: c.title(),
        composite: true,
    });
    shapes.chain(composites).collect()
}

/// Whether the library has `key`.
pub fn has(key: &str) -> bool {
    composite::document(key).is_some()
}

fn library() -> &'static Mutex<HashMap<String, Arc<Node>>> {
    static LIB: OnceLock<Mutex<HashMap<String, Arc<Node>>>> = OnceLock::new();
    LIB.get_or_init(Mutex::default)
}

/// The library's node `key`.
pub fn get(key: &str) -> Result<Arc<Node>, Error> {
    if let Some(n) = library().lock().unwrap_or_else(|e| e.into_inner()).get(key) {
        return Ok(n.clone());
    }
    let (doc, titles) = match composite::document(key) {
        Some(Document::Primitive(p)) => (crate::record::record(p)?, &[][..]),
        Some(Document::Composite(c)) => (composite::record_composite(c)?, c.titles()),
        None => return Err(Error(format!("the library has no {key:?}"))),
    };
    let (doc, _) = upgrade::upgrade(&doc)?;
    let mut node = Node::from_json(&doc, &Library).map_err(|e| Error(format!("{key}: {e}")))?;
    for p in &mut node.head.params {
        if let Some((_, t)) = titles.iter().find(|(n, _)| *n == p.name) {
            p.title = Some(t.to_string());
        }
    }
    if !titles.is_empty() {
        node.id = node.content_id();
    }
    let node = Arc::new(node);
    library().lock().unwrap_or_else(|e| e.into_inner()).insert(key.to_string(), node.clone());
    Ok(node)
}

/// Finds keys in the library only.
#[derive(Debug, Clone, Copy)]
pub struct Library;

impl Resolve for Library {
    fn resolve(&self, key: &str) -> Result<Arc<Node>, Error> {
        if is_file(key) {
            return Err(Error(format!("{key}: a file, where only library keys are read")));
        }
        get(key)
    }
}

/// Whether `key` names a file rather than a library entry.
pub fn is_file(key: &str) -> bool {
    key.contains('/') || [".prim", ".pcad", ".node"].iter().any(|e| key.ends_with(e))
}

/// Finds library keys, and files relative to `dir`.
#[derive(Debug, Clone)]
pub struct Files {
    pub dir: PathBuf,
}

impl Resolve for Files {
    fn resolve(&self, key: &str) -> Result<Arc<Node>, Error> {
        if is_file(key) { read(&self.dir.join(key)) } else { get(key) }
    }
}

type Loaded = HashMap<PathBuf, (SystemTime, Arc<Node>)>;

fn loaded() -> &'static Mutex<Loaded> {
    static FILES: OnceLock<Mutex<Loaded>> = OnceLock::new();
    FILES.get_or_init(Mutex::default)
}

thread_local! {
    /// The files being read, to refuse one that uses itself.
    static READING: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// The node in the file at `path` (any version: an older one upgraded),
/// read once until it changes.
pub fn read(path: &Path) -> Result<Arc<Node>, Error> {
    let at = |e: &dyn std::fmt::Display| Error(format!("{}: {e}", path.display()));
    let path = std::path::absolute(path).map_err(|e| at(&e))?;
    let time = modified(&path);
    if let Some((t, n)) = loaded().lock().unwrap_or_else(|e| e.into_inner()).get(&path)
        && Some(*t) == time
    {
        return Ok(n.clone());
    }
    if READING.with(|r| r.borrow().contains(&path)) {
        return Err(at(&"it uses itself"));
    }
    let text = std::fs::read_to_string(&path).map_err(|e| at(&e))?;
    READING.with(|r| r.borrow_mut().push(path.clone()));
    let node = parse(&text, path.parent().unwrap_or(Path::new(".")));
    READING.with(|r| r.borrow_mut().pop());
    let node = Arc::new(node.map_err(|e| at(&e))?);
    if let Some(t) = time {
        loaded().lock().unwrap_or_else(|e| e.into_inner()).insert(path, (t, node.clone()));
    }
    Ok(node)
}

/// A file's text as a node (any version), files it names relative to `dir`.
pub fn parse(text: &str, dir: &Path) -> Result<Node, Error> {
    let (doc, _) = upgrade::upgrade(&json::parse(text)?)?;
    Node::from_json(&doc, &Files { dir: dir.to_path_buf() })
}

/// Whether any file read has changed on disk since. If one has, every file
/// is read again when next asked for (a file's node holds those it uses).
pub fn changed() -> bool {
    let mut files = loaded().lock().unwrap_or_else(|e| e.into_inner());
    if files.iter().any(|(p, (t, _))| modified(p) != Some(*t)) {
        files.clear();
        return true;
    }
    false
}
