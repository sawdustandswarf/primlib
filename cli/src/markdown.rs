//! The generated pages as Markdown, for GitHub to show: each `.html` page
//! (`index.html`, `primlib/primitives/*.html`, `primlib/paths/*.html`) gets a
//! `.md` beside it, and each of its drawings an `.svg` file in `figures/`
//! beside that (`figures/<page>-<n>.svg`). The Markdown is made from the
//! page itself, whichever generator wrote it, so the two always say the
//! same.
//!
//!     primlib markdown [DIR]           write them
//!     primlib markdown [DIR] --check   say which are out of date, write nothing
//!
//! A page's drawings take their colours from its style sheet; each `.svg`
//! carries that palette (light, and dark where the viewer prefers it), and
//! a style repeated on many shapes becomes one class, which keeps the
//! shaded views to about half their size.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use primlib_prim::Error;

/// A page as Markdown: the text, and its drawings as `(file name, svg)`.
#[derive(Debug, PartialEq)]
pub struct Page {
    pub md: String,
    pub figures: Vec<(String, String)>,
}

/// The pages to convert under `root`, relative to it, in order.
pub fn pages(root: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    if root.join("index.html").is_file() {
        out.push(PathBuf::from("index.html"));
    }
    for dir in ["primlib/primitives", "primlib/paths"] {
        let Ok(entries) = std::fs::read_dir(root.join(dir)) else { continue };
        let mut found: Vec<PathBuf> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "html"))
            .map(|p| Path::new(dir).join(p.file_name().unwrap()))
            .collect();
        found.sort();
        out.extend(found);
    }
    out
}

/// What `write_all` would write: each page's `.md` and figures, by path
/// relative to `root`, and the figures now there that no page draws.
fn plan(root: &Path) -> Result<(BTreeMap<PathBuf, String>, Vec<PathBuf>), Error> {
    let io = |p: &Path, e: std::io::Error| Error(format!("{}: {e}", p.display()));
    let list = pages(root);
    let known: BTreeSet<PathBuf> = list.iter().cloned().collect();
    let mut files = BTreeMap::new();
    for rel in &list {
        let path = root.join(rel);
        let html = std::fs::read_to_string(&path).map_err(|e| io(&path, e))?;
        let stem = rel.file_stem().unwrap().to_string_lossy().to_string();
        let dir = rel.parent().unwrap_or(Path::new(""));
        let has_md = |href: &str| known.contains(&normalize(&dir.join(href)));
        let page = convert(&html, &stem, &has_md);
        files.insert(rel.with_extension("md"), page.md);
        for (name, svg) in page.figures {
            files.insert(dir.join("figures").join(name), svg);
        }
    }
    // Figures left from an earlier conversion (a page that lost a drawing).
    let mut stale = vec![];
    let dirs: BTreeSet<PathBuf> = list.iter().map(|p| p.parent().unwrap_or(Path::new("")).join("figures")).collect();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(root.join(&dir)) else { continue };
        for e in entries.filter_map(|e| e.ok()) {
            let rel = dir.join(e.file_name());
            if rel.extension().is_some_and(|x| x == "svg") && !files.contains_key(&rel) {
                stale.push(rel);
            }
        }
    }
    stale.sort();
    Ok((files, stale))
}

/// Write every page's Markdown and figures under `root`, and remove figures
/// no page draws any more. Returns the paths written.
pub fn write_all(root: &Path) -> Result<Vec<PathBuf>, Error> {
    let io = |p: &Path, e: std::io::Error| Error(format!("{}: {e}", p.display()));
    let (files, stale) = plan(root)?;
    let mut wrote = vec![];
    for (rel, text) in files {
        let path = root.join(&rel);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| io(dir, e))?;
        }
        if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            std::fs::write(&path, text).map_err(|e| io(&path, e))?;
            wrote.push(path);
        }
    }
    for rel in stale {
        let path = root.join(&rel);
        std::fs::remove_file(&path).map_err(|e| io(&path, e))?;
    }
    Ok(wrote)
}

/// The Markdown files and figures under `root` that differ from their pages
/// (missing, changed, or a figure no page draws).
pub fn out_of_date(root: &Path) -> Result<Vec<PathBuf>, Error> {
    let (files, stale) = plan(root)?;
    let mut out: Vec<PathBuf> = files
        .into_iter()
        .filter(|(rel, text)| std::fs::read_to_string(root.join(rel)).ok().as_deref() != Some(text.as_str()))
        .map(|(rel, _)| rel)
        .collect();
    out.extend(stale);
    Ok(out)
}

/// `a/b/../c.html` as `a/c.html`.
fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            c => out.push(c),
        }
    }
    out
}

// --- Reading the page -------------------------------------------------------

#[derive(Debug, Clone)]
enum Node {
    Text(String),
    /// A drawing, as written.
    Svg(String),
    El {
        tag: String,
        attrs: Vec<(String, String)>,
        kids: Vec<Node>,
    },
}

impl Node {
    fn attr(&self, name: &str) -> Option<&str> {
        match self {
            Node::El { attrs, .. } => attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str()),
            _ => None,
        }
    }
}

/// An element open while reading: its tag, attributes and children so far.
type Open = (String, Vec<(String, String)>, Vec<Node>);

const VOID: [&str; 6] = ["meta", "br", "img", "hr", "link", "input"];

/// The page as a tree. The pages are generated, so well formed: this reads
/// what they use, not every HTML.
fn parse(html: &str) -> Vec<Node> {
    let mut stack: Vec<Open> = vec![(String::new(), vec![], vec![])];
    let mut rest = html;
    while !rest.is_empty() {
        let Some(i) = rest.find('<') else {
            stack.last_mut().unwrap().2.push(Node::Text(unescape(rest)));
            break;
        };
        if i > 0 {
            stack.last_mut().unwrap().2.push(Node::Text(unescape(&rest[..i])));
        }
        rest = &rest[i..];
        if let Some(r) = rest.strip_prefix("<!--") {
            rest = r.find("-->").map_or("", |j| &r[j + 3..]);
            continue;
        }
        if rest.starts_with("<!") {
            rest = rest.find('>').map_or("", |j| &rest[j + 1..]);
            continue;
        }
        let end = rest.find('>').map_or(rest.len(), |j| j + 1);
        let tag_text = &rest[..end];
        if let Some(name) = tag_text.strip_prefix("</") {
            let name = name.trim_end_matches('>').trim().to_ascii_lowercase();
            rest = &rest[end..];
            // Close up to the matching element.
            if stack.iter().skip(1).any(|(t, _, _)| *t == name) {
                while stack.len() > 1 {
                    let (t, attrs, kids) = stack.pop().unwrap();
                    let done = t == name;
                    stack.last_mut().unwrap().2.push(Node::El { tag: t, attrs, kids });
                    if done {
                        break;
                    }
                }
            }
            continue;
        }
        let (name, attrs) = tag_parts(tag_text);
        if name == "svg" {
            let close = rest.find("</svg>").map_or(rest.len(), |j| j + "</svg>".len());
            stack.last_mut().unwrap().2.push(Node::Svg(rest[..close].to_string()));
            rest = &rest[close..];
            continue;
        }
        if name == "style" || name == "script" {
            let close = format!("</{name}>");
            rest = rest.find(&close).map_or("", |j| &rest[j + close.len()..]);
            continue;
        }
        rest = &rest[end..];
        if VOID.contains(&name.as_str()) || tag_text.ends_with("/>") {
            stack.last_mut().unwrap().2.push(Node::El { tag: name, attrs, kids: vec![] });
        } else {
            stack.push((name, attrs, vec![]));
        }
    }
    while stack.len() > 1 {
        let (t, attrs, kids) = stack.pop().unwrap();
        stack.last_mut().unwrap().2.push(Node::El { tag: t, attrs, kids });
    }
    stack.pop().unwrap().2
}

/// A start tag's name and attributes.
fn tag_parts(tag: &str) -> (String, Vec<(String, String)>) {
    let inner = tag.trim_start_matches('<').trim_end_matches('>').trim_end_matches('/');
    let name_end = inner.find(|c: char| c.is_whitespace()).unwrap_or(inner.len());
    let name = inner[..name_end].to_ascii_lowercase();
    let mut attrs = vec![];
    let mut s = inner[name_end..].trim_start();
    while !s.is_empty() {
        let k_end = s.find(|c: char| c == '=' || c.is_whitespace()).unwrap_or(s.len());
        let key = s[..k_end].to_ascii_lowercase();
        s = s[k_end..].trim_start();
        let mut value = String::new();
        if let Some(r) = s.strip_prefix('=') {
            let r = r.trim_start();
            if let Some(q) = r.chars().next().filter(|c| *c == '"' || *c == '\'') {
                let body = &r[1..];
                let j = body.find(q).unwrap_or(body.len());
                value = unescape(&body[..j]);
                s = body.get(j + 1..).unwrap_or("");
            } else {
                let j = r.find(char::is_whitespace).unwrap_or(r.len());
                value = unescape(&r[..j]);
                s = &r[j..];
            }
        }
        if !key.is_empty() {
            attrs.push((key, value));
        }
        s = s.trim_start();
    }
    (name, attrs)
}

/// Character references as their characters.
fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        // `;` within a reference's length; bytes, so never inside a character.
        let semi = rest.as_bytes()[..rest.len().min(12)].iter().position(|b| *b == b';');
        let named = semi.and_then(|j| {
            let name = &rest[1..j];
            let c = match name {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some('\u{a0}'),
                _ => name
                    .strip_prefix("#x")
                    .or_else(|| name.strip_prefix("#X"))
                    .and_then(|h| u32::from_str_radix(h, 16).ok())
                    .or_else(|| name.strip_prefix('#').and_then(|d| d.parse().ok()))
                    .and_then(char::from_u32),
            };
            c.map(|c| (c, j))
        });
        match named {
            Some((c, j)) => {
                out.push(c);
                rest = &rest[j + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

// --- Writing Markdown -------------------------------------------------------

struct Ctx<'a> {
    stem: &'a str,
    has_md: &'a dyn Fn(&str) -> bool,
    /// The page's palette and dark palette, for its figures.
    palette: String,
    figures: Vec<(String, String)>,
}

/// One page as Markdown. `stem` names its figures; `has_md` says whether a
/// relative link's target page is converted too (the link then goes to its
/// `.md`).
pub fn convert(html: &str, stem: &str, has_md: &dyn Fn(&str) -> bool) -> Page {
    let mut ctx = Ctx { stem, has_md, palette: palette(html), figures: vec![] };
    let tree = parse(html);
    let body = blocks(&tree, &mut ctx);
    let source = format!("{stem}.html");
    let md = format!(
        "<!-- Generated from {source} by `primlib markdown`: edit the generator, not this file. -->\n\n{}\n",
        body.trim()
    );
    Page { md, figures: ctx.figures }
}

/// Block content, separated by blank lines.
fn blocks(nodes: &[Node], ctx: &mut Ctx) -> String {
    let mut out: Vec<String> = vec![];
    let mut loose: Vec<Node> = vec![];
    let flush = |loose: &mut Vec<Node>, out: &mut Vec<String>, ctx: &mut Ctx| {
        let text = inline(loose, ctx, false).trim().to_string();
        if !text.is_empty() {
            out.push(text);
        }
        loose.clear();
    };
    for n in nodes {
        match n {
            Node::El { tag, kids, .. } if is_block(tag) => {
                flush(&mut loose, &mut out, ctx);
                let b = block(tag, n, kids, ctx);
                if !b.trim().is_empty() {
                    out.push(b);
                }
            }
            Node::Svg(svg) => {
                flush(&mut loose, &mut out, ctx);
                out.push(image(svg, ctx));
            }
            _ => loose.push(n.clone()),
        }
    }
    flush(&mut loose, &mut out, ctx);
    out.join("\n\n")
}

fn is_block(tag: &str) -> bool {
    matches!(
        tag,
        "html"
            | "head"
            | "title"
            | "body"
            | "main"
            | "section"
            | "div"
            | "p"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "table"
            | "figure"
            | "pre"
            | "details"
            | "ul"
            | "ol"
            | "meta"
            | "hr"
    )
}

fn block(tag: &str, node: &Node, kids: &[Node], ctx: &mut Ctx) -> String {
    match tag {
        "head" | "title" | "meta" => String::new(),
        "hr" => "---".into(),
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
            let level = tag[1..].parse::<usize>().unwrap_or(2);
            format!("{} {}", "#".repeat(level), inline(kids, ctx, false).trim())
        }
        "p" => {
            let text = inline(kids, ctx, false).trim().to_string();
            if text.is_empty() {
                return text;
            }
            // The index's warning, a bordered box on the page.
            if node.attr("style").is_some_and(|s| s.contains("border")) {
                return format!("> [!CAUTION]\n> {}", text.replace('\n', "\n> "));
            }
            guard_start(&text)
        }
        "pre" => {
            let text = text_of(kids);
            let text = text.trim_end_matches('\n');
            let mut fence = "```".to_string();
            while text.contains(&fence) {
                fence.push('`');
            }
            let t = text.trim_start();
            let lang = if t.starts_with('{') || t.starts_with('[') {
                "json"
            } else if t.starts_with("import ") || t.starts_with("from ") {
                "python"
            } else {
                ""
            };
            format!("{fence}{lang}\n{text}\n{fence}")
        }
        "table" => table(kids, ctx),
        "figure" => figure(kids, ctx),
        "details" => {
            let summary = kids.iter().find(|k| matches!(k, Node::El { tag, .. } if tag == "summary"));
            let rest: Vec<Node> =
                kids.iter().filter(|k| !matches!(k, Node::El { tag, .. } if tag == "summary")).cloned().collect();
            let open = if node.attr("open").is_some() { " open" } else { "" };
            let head = match summary {
                Some(Node::El { kids, .. }) => format!("<summary>{}</summary>", html_inline(kids).trim()),
                _ => String::new(),
            };
            format!("<details{open}>{head}\n\n{}\n\n</details>", blocks(&rest, ctx))
        }
        "ul" | "ol" => {
            let mut lines = vec![];
            for (i, k) in kids.iter().enumerate() {
                if let Node::El { tag, kids, .. } = k
                    && tag == "li"
                {
                    let mark = if node_tag(node) == "ol" { format!("{}.", i + 1) } else { "-".into() };
                    lines.push(format!("{mark} {}", blocks(kids, ctx).replace('\n', "\n  ")));
                }
            }
            lines.join("\n")
        }
        _ => blocks(kids, ctx),
    }
}

fn node_tag(n: &Node) -> &str {
    match n {
        Node::El { tag, .. } => tag,
        _ => "",
    }
}

/// A paragraph that would read as other Markdown at its start (a heading,
/// a quote, a list) made plain.
fn guard_start(text: &str) -> String {
    let first = text.chars().next().unwrap_or(' ');
    let numbered = text.split_once(". ").is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    if matches!(first, '#' | '>' | '-' | '+' | '=') || numbered { format!("\\{text}") } else { text.to_string() }
}

/// Inline content as Markdown. In a table cell line breaks are `<br>` and
/// `|` is escaped.
fn inline(nodes: &[Node], ctx: &mut Ctx, cell: bool) -> String {
    let mut out = String::new();
    for n in nodes {
        match n {
            Node::Text(t) => out.push_str(&escape(&collapse(t))),
            Node::Svg(svg) => out.push_str(&image(svg, ctx)),
            Node::El { tag, kids, .. } => match tag.as_str() {
                "code" => {
                    let raw = collapse(&text_of(kids));
                    let raw = raw.trim();
                    if raw.is_empty() {
                        continue;
                    }
                    let ticks = if raw.contains('`') { "``" } else { "`" };
                    let pad = if raw.starts_with('`') || raw.ends_with('`') { " " } else { "" };
                    out.push_str(&format!("{ticks}{pad}{raw}{pad}{ticks}"));
                }
                "b" | "strong" => out.push_str(&wrap(&inline(kids, ctx, cell), "**")),
                "i" | "em" => out.push_str(&wrap(&inline(kids, ctx, cell), "*")),
                "a" => {
                    let text = inline(kids, ctx, cell);
                    match n.attr("href") {
                        Some(href) => out.push_str(&format!("[{}]({})", text.trim(), link(href, ctx))),
                        None => out.push_str(&text),
                    }
                }
                "br" => out.push_str("<br>"),
                // A fold in a table cell (a long check's expression): kept as
                // HTML, which GitHub reads there too.
                "details" => {
                    let summary = kids.iter().find(|k| node_tag(k) == "summary");
                    let rest: Vec<Node> = kids.iter().filter(|k| node_tag(k) != "summary").cloned().collect();
                    let head = match summary {
                        Some(Node::El { kids, .. }) => html_inline(kids),
                        _ => String::new(),
                    };
                    out.push_str(&format!(
                        "<details><summary>{}</summary>{}</details>",
                        head.trim(),
                        html_inline(&rest).trim()
                    ));
                }
                "sub" | "sup" => {
                    out.push_str(&format!("<{tag}>{}</{tag}>", html_inline(kids)));
                }
                _ => out.push_str(&inline(kids, ctx, cell)),
            },
        }
    }
    if cell { out.replace('|', "\\|") } else { out }
}

/// Inline content as HTML (for `<summary>`, where Markdown isn't read).
fn html_inline(nodes: &[Node]) -> String {
    let mut out = String::new();
    for n in nodes {
        match n {
            Node::Text(t) => out.push_str(&html_escape(&collapse(t))),
            Node::Svg(_) => {}
            Node::El { tag, kids, .. } => match tag.as_str() {
                "code" | "b" | "strong" | "i" | "em" | "sub" | "sup" => {
                    out.push_str(&format!("<{tag}>{}</{tag}>", html_inline(kids)));
                }
                "br" => out.push_str("<br>"),
                _ => out.push_str(&html_inline(kids)),
            },
        }
    }
    out
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// `**text**` with the text's outer spaces kept outside the marks.
fn wrap(text: &str, mark: &str) -> String {
    let inner = text.trim();
    if inner.is_empty() {
        return text.to_string();
    }
    let lead = &text[..text.len() - text.trim_start().len()];
    let trail = &text[text.trim_end().len()..];
    format!("{lead}{mark}{inner}{mark}{trail}")
}

/// Runs of white space as one space, as a browser shows them.
fn collapse(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut space = false;
    for c in s.chars() {
        if c.is_whitespace() && c != '\u{a0}' {
            if !space {
                out.push(' ');
            }
            space = true;
        } else {
            out.push(c);
            space = false;
        }
    }
    out
}

/// Text that Markdown would otherwise read as marks. Back quotes are left,
/// and what they enclose: the index's descriptions mark names with them, as
/// Markdown does.
fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(c) = rest.chars().next() {
        if c == '`' {
            let run = rest.len() - rest.trim_start_matches('`').len();
            let ticks = &rest[..run];
            // The closing run of the same length, if there is one.
            let after = &rest[run..];
            let close = after
                .match_indices(ticks)
                .find(|(j, _)| !after[..*j].ends_with('`') && !after[j + run..].starts_with('`'));
            match close {
                Some((j, _)) => {
                    out.push_str(&rest[..run + j + run]);
                    rest = &rest[run + j + run..];
                }
                None => {
                    out.push_str(ticks);
                    rest = after;
                }
            }
            continue;
        }
        rest = &rest[c.len_utf8()..];
        match c {
            '\\' | '*' | '_' | '[' | ']' => {
                out.push('\\');
                out.push(c);
            }
            '<' => out.push_str("&lt;"),
            '&' => out.push_str("&amp;"),
            _ => out.push(c),
        }
    }
    out
}

/// All the text under `nodes`, as written (for code and preformatted text).
fn text_of(nodes: &[Node]) -> String {
    let mut out = String::new();
    for n in nodes {
        match n {
            Node::Text(t) => out.push_str(t),
            Node::El { tag, kids, .. } if tag == "br" && kids.is_empty() => out.push('\n'),
            Node::El { kids, .. } => out.push_str(&text_of(kids)),
            Node::Svg(_) => {}
        }
    }
    out
}

/// A link to a page that is converted too goes to its `.md`.
fn link(href: &str, ctx: &Ctx) -> String {
    let (path, anchor) = href.split_once('#').map_or((href, ""), |(p, a)| (p, a));
    let local = !path.contains("://") && !path.starts_with("mailto:") && path.ends_with(".html");
    let path = if local && (ctx.has_md)(path) { format!("{}.md", &path[..path.len() - 5]) } else { path.to_string() };
    let target = if anchor.is_empty() { path } else { format!("{path}#{anchor}") };
    target.replace(' ', "%20").replace('(', "%28").replace(')', "%29")
}

fn table(kids: &[Node], ctx: &mut Ctx) -> String {
    // Rows, inside a tbody or thead or not.
    let mut rows: Vec<&Node> = vec![];
    fn collect<'a>(nodes: &'a [Node], rows: &mut Vec<&'a Node>) {
        for n in nodes {
            if let Node::El { tag, kids, .. } = n {
                match tag.as_str() {
                    "tr" => rows.push(n),
                    "thead" | "tbody" | "tfoot" => collect(kids, rows),
                    _ => {}
                }
            }
        }
    }
    collect(kids, &mut rows);
    // Each row's cells: (text, header?, number?).
    let mut grid: Vec<Vec<(String, bool, bool)>> = vec![];
    for r in rows {
        let Node::El { kids, .. } = r else { continue };
        let mut cells = vec![];
        for c in kids {
            if let Node::El { tag, kids, .. } = c
                && (tag == "td" || tag == "th")
            {
                let text = inline(kids, ctx, true).trim().to_string();
                let num = c.attr("class").is_some_and(|k| k.split_whitespace().any(|w| w == "num"));
                cells.push((text, tag == "th", num));
            }
        }
        grid.push(cells);
    }
    if grid.is_empty() {
        return String::new();
    }
    let cols = grid.iter().map(Vec::len).max().unwrap_or(0).max(1);
    let header_row = grid[0].iter().all(|c| c.1);
    let (head, body) = if header_row { (grid[0].clone(), &grid[1..]) } else { (vec![], &grid[..]) };
    // A column of numbers lines up on the right.
    let right: Vec<bool> = (0..cols)
        .map(|i| {
            let mut any = false;
            let all = body.iter().all(|r| match r.get(i) {
                Some(c) if c.2 => {
                    any = true;
                    true
                }
                Some(c) => c.0.is_empty(),
                None => true,
            });
            all && any
        })
        .collect();
    let line = |cells: Vec<String>| format!("| {} |", cells.join(" | "));
    let mut out = vec![];
    out.push(line((0..cols).map(|i| head.get(i).map_or(String::new(), |c| c.0.clone())).collect()));
    out.push(line((0..cols).map(|i| if right[i] { "---:".into() } else { "---".into() }).collect()));
    for r in body {
        out.push(line((0..cols).map(|i| r.get(i).map_or(String::new(), |c| c.0.clone())).collect()));
    }
    out.join("\n")
}

fn figure(kids: &[Node], ctx: &mut Ctx) -> String {
    let mut images = vec![];
    let mut caption = String::new();
    let mut rest = vec![];
    for k in kids {
        match k {
            Node::Svg(svg) => images.push(image(svg, ctx)),
            Node::El { tag, kids, .. } if tag == "figcaption" => caption = inline(kids, ctx, false).trim().to_string(),
            _ => rest.push(k.clone()),
        }
    }
    let mut out = vec![];
    if !images.is_empty() {
        out.push(images.join(" "));
    }
    let other = blocks(&rest, ctx);
    if !other.trim().is_empty() {
        out.push(other);
    }
    if !caption.is_empty() {
        out.push(wrap(&caption, "*"));
    }
    out.join("\n\n")
}

/// A drawing as a figure file, and the Markdown that shows it.
fn image(svg: &str, ctx: &mut Ctx) -> String {
    let n = ctx.figures.len() + 1;
    let name = format!("{}-{n}.svg", ctx.stem);
    let label = tag_parts(&svg[..svg.find('>').map_or(svg.len(), |j| j + 1)])
        .1
        .into_iter()
        .find(|(k, _)| k == "aria-label")
        .map_or_else(|| "drawing".to_string(), |(_, v)| v);
    ctx.figures.push((name.clone(), standalone(svg, &ctx.palette)));
    format!("![{}](figures/{name})", escape(&label))
}

// --- Figures ----------------------------------------------------------------

/// The page's palette: its `:root` rule and its dark `@media` rule, from
/// its style sheet.
fn palette(html: &str) -> String {
    let Some(i) = html.find("<style>") else { return String::new() };
    let css = &html[i + 7..html[i..].find("</style>").map_or(html.len(), |j| i + j)];
    let mut out = vec![];
    for start in [":root", "@media (prefers-color-scheme: dark)"] {
        if let Some(j) = css.find(start)
            && let Some(rule) = braced(&css[j..])
        {
            out.push(rule);
        }
    }
    out.join("\n")
}

/// `s` up to the brace that closes its first `{`.
fn braced(s: &str) -> Option<String> {
    let open = s.find('{')?;
    let mut depth = 0;
    for (k, c) in s.char_indices().skip(open) {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(collapse(&s[..=k]));
                }
            }
            _ => {}
        }
    }
    None
}

/// A drawing from a page as an SVG file of its own: the SVG namespace, the
/// page's palette, the figure's background and font, and each style that
/// repeats as a class.
fn standalone(svg: &str, palette: &str) -> String {
    let open_end = svg.find('>').map_or(svg.len(), |j| j + 1);
    let mut open = svg[..open_end].to_string();
    if !open.contains("xmlns=") {
        open = open.replacen("<svg", "<svg xmlns=\"http://www.w3.org/2000/svg\"", 1);
    }
    let body = first_attributes(&svg[open_end..]);
    let body = body.as_str();
    // Styles used three times or more, in order of first use.
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut order: Vec<&str> = vec![];
    for (style, _) in styles(body) {
        let c = counts.entry(style).or_insert(0);
        if *c == 0 {
            order.push(style);
        }
        *c += 1;
    }
    let classes: BTreeMap<&str, usize> =
        order.iter().filter(|s| counts[*s] >= 3).enumerate().map(|(i, s)| (*s, i)).collect();
    let mut out = String::with_capacity(body.len());
    let mut last = 0;
    for (style, at) in styles(body) {
        if let Some(i) = classes.get(style) {
            // `at` is where ` style="..."` starts; skip a tag that has a class.
            let tag_start = body[..at].rfind('<').unwrap_or(0);
            let tag_end = body[at..].find('>').map_or(body.len(), |j| at + j);
            if body[tag_start..tag_end].contains(" class=") {
                continue;
            }
            out.push_str(&body[last..at]);
            out.push_str(&format!(" class=\"s{i}\""));
            last = at + " style=\"".len() + style.len() + 1;
        }
    }
    out.push_str(&body[last..]);
    let mut css = String::new();
    css.push_str(palette);
    css.push_str("\nsvg { background:var(--panel); color:var(--fg); font-family:system-ui, sans-serif; }\n");
    let mut by_index: Vec<(&usize, &&str)> = classes.iter().map(|(s, i)| (i, s)).collect();
    by_index.sort();
    for (i, s) in by_index {
        css.push_str(&format!(".s{i}{{{s}}}\n"));
    }
    format!("{open}<style>\n{css}</style>{out}\n")
}

/// Each tag in `svg` with an attribute it repeats given once, its first
/// value kept, as a browser reads HTML. An SVG file is XML, where a repeat
/// is an error and the file shows nothing.
fn first_attributes(svg: &str) -> String {
    let mut out = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some(i) = rest.find('<') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let end = rest.find('>').map_or(rest.len(), |j| j + 1);
        let tag = &rest[..end];
        out.push_str(&dedupe(tag));
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// One tag with its repeated attributes dropped (only `name="value"` ones,
/// which is all the generators write).
fn dedupe(tag: &str) -> std::borrow::Cow<'_, str> {
    let mut seen: Vec<&str> = vec![];
    let mut cuts: Vec<(usize, usize)> = vec![];
    let b = tag.as_bytes();
    let mut k = 0;
    while let Some(j) = tag[k..].find("=\"") {
        let eq = k + j;
        let mut start = eq;
        while start > 0 && !b[start - 1].is_ascii_whitespace() {
            start -= 1;
        }
        let name = &tag[start..eq];
        let Some(close) = tag[eq + 2..].find('"') else { break };
        let end = eq + 2 + close + 1;
        if seen.contains(&name) {
            // The space before it goes too.
            cuts.push((start.saturating_sub(1), end));
        } else {
            seen.push(name);
        }
        k = end;
    }
    if cuts.is_empty() {
        return std::borrow::Cow::Borrowed(tag);
    }
    let mut out = String::with_capacity(tag.len());
    let mut last = 0;
    for (a, z) in cuts {
        out.push_str(&tag[last..a]);
        last = z;
    }
    out.push_str(&tag[last..]);
    std::borrow::Cow::Owned(out)
}

/// Each ` style="..."` attribute in `body`: its value and where it starts.
fn styles(body: &str) -> Vec<(&str, usize)> {
    let key = " style=\"";
    let mut out = vec![];
    let mut from = 0;
    while let Some(j) = body[from..].find(key) {
        let at = from + j;
        let v = at + key.len();
        let Some(end) = body[v..].find('"') else { break };
        out.push((&body[v..v + end], at));
        from = v + end + 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn md(html: &str) -> Page {
        convert(html, "t", &|h| h.ends_with("other.html"))
    }

    #[test]
    fn headings_paragraphs_and_inline() {
        let p = md(
            "<main><h1>Hinge</h1><p><strong>Frame:</strong> the axis along <code>length</code>, side_a &amp; *b*.</p>\
                    <h2>Notes</h2><p>a <a href=\"other.html#x\">page</a>, <a href=\"https://x.org/a.html\">site</a>, <i>it</i></p></main>",
        );
        let body = p.md.split_once("\n\n").unwrap().1;
        assert_eq!(
            body,
            "# Hinge\n\n**Frame:** the axis along `length`, side\\_a &amp; \\*b\\*.\n\n## Notes\n\n\
             a [page](other.md#x), [site](https://x.org/a.html), *it*\n"
        );
    }

    #[test]
    fn names_in_back_quotes_are_left_as_they_are() {
        assert_eq!(escape("from `start_angle` to *b*, a ` alone"), "from `start_angle` to \\*b\\*, a ` alone");
    }

    #[test]
    fn a_fold_in_a_cell_stays_html() {
        let p = md(
            "<table><tr><th>must be &gt; 0</th></tr><tr><td><details><summary>expression</summary><code>a | b &lt; c</code></details></td></tr></table>",
        );
        assert!(
            p.md.contains("| <details><summary>expression</summary><code>a \\| b &lt; c</code></details> |"),
            "{}",
            p.md
        );
    }

    #[test]
    fn tables() {
        let p = md("<div class=\"wrap\"><table><tr><th>name</th><th>value</th></tr>\
                    <tr><td><code>a|b</code> (K)</td><td class=\"num\"> 3.5</td></tr>\
                    <tr><td><b>Main</b></td><td></td></tr></table></div>");
        assert!(
            p.md.contains("| name | value |\n| --- | ---: |\n| `a\\|b` (K) | 3.5 |\n| **Main** |  |\n"),
            "{}",
            p.md
        );
    }

    #[test]
    fn code_blocks_and_details() {
        let p = md(
            "<pre><code>{\n  &quot;a&quot;: 1\n}</code></pre><details><summary>More <code>x</code></summary><p>in</p></details>",
        );
        assert!(p.md.contains("```json\n{\n  \"a\": 1\n}\n```"), "{}", p.md);
        assert!(p.md.contains("<details><summary>More <code>x</code></summary>\n\nin\n\n</details>"), "{}", p.md);
    }

    #[test]
    fn figures_become_files_with_the_palette() {
        let html = "<head><style>:root { --fg:#111; }\n@media (prefers-color-scheme: dark) { :root { --fg:#eee; } }\nbody{}</style></head>\
                    <figure><svg viewBox=\"0 0 1 1\" aria-label=\"isometric view\"><path style=\"fill:red\"/><path style=\"fill:red\"/>\
                    <path style=\"fill:red\"/><g class=\"k\" style=\"fill:red\"/><path style=\"fill:blue\"/></svg>\
                    <figcaption>At the <code>defaults</code>.</figcaption></figure>";
        let p = md(html);
        assert!(p.md.contains("![isometric view](figures/t-1.svg)\n\n*At the `defaults`.*"), "{}", p.md);
        let (name, svg) = &p.figures[0];
        assert_eq!(name, "t-1.svg");
        assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox"));
        assert!(
            svg.contains(":root { --fg:#111; }")
                && svg.contains("@media (prefers-color-scheme: dark) { :root { --fg:#eee; } }")
        );
        assert!(svg.contains(".s0{fill:red}"));
        // Three become the class; the one with a class of its own and the
        // one used once keep their style.
        assert_eq!(svg.matches("class=\"s0\"").count(), 3);
        assert!(svg.contains("<g class=\"k\" style=\"fill:red\"/>") && svg.contains("style=\"fill:blue\""));
    }

    #[test]
    fn a_repeated_attribute_keeps_its_first_value() {
        assert_eq!(
            first_attributes("<circle r=\"8\" stroke-width=\"0.6\" stroke-width=\"1\"/><g a=\"x=y\">t</g>"),
            "<circle r=\"8\" stroke-width=\"0.6\"/><g a=\"x=y\">t</g>"
        );
    }

    #[test]
    fn the_warning_is_a_caution() {
        let p = md("<p style=\"border:2px solid red\"><strong>Careful.</strong> Read it.</p>");
        assert!(p.md.contains("> [!CAUTION]\n> **Careful.** Read it."), "{}", p.md);
    }

    #[test]
    fn markdown_at_a_paragraph_start_is_plain() {
        assert_eq!(guard_start("# not a heading"), "\\# not a heading");
        assert_eq!(guard_start("1. not a list"), "\\1. not a list");
        assert_eq!(guard_start("plain"), "plain");
    }
}
