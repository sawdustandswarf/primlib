//! R7b to R7d: `primlib docs` writes each primitive's page, the paths'
//! pages, the rails' specifications and `index.html`, as the Python's (`make_docs.py`, its pages in the
//! repository). Byte for byte: the introduction, the tables, the headings,
//! the captions and paragraphs, every label on the drawings, and the part
//! as a `.prim` file. Not the sign-off: each generator fingerprints its own
//! page's bytes, so the states (the approval in a title block, the Sign-off
//! table, the index's columns) are each page's own. Measured on
//! the meshes, so compared as numbers or sets: a section's plane (to 0.01),
//! and the fits' faces and clearances (FreeCAD numbers the faces from where
//! its section starts, and of equal least clearances which it reports is
//! its own).

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Every `<div class="wrap"><table>..</table></div>` in `html`.
fn tables(html: &str) -> Vec<&str> {
    let (open, close) = ("<div class=\"wrap\"><table>", "</table></div>");
    let mut out = vec![];
    let mut rest = html;
    while let Some(i) = rest.find(open) {
        let j = rest[i..].find(close).unwrap() + i + close.len();
        out.push(&rest[i..j]);
        rest = &rest[j..];
    }
    out
}

/// The page between its header and how it's used: the Python's FreeCAD
/// section, the Rust's Use (its command line).
fn body(html: &str) -> String {
    let b = html.split("all primitives</a></p>").nth(1).unwrap();
    b.split("<h2>Use</h2>").next().unwrap().split("<h2>FreeCAD</h2>").next().unwrap().to_string()
}

/// The part as a `.prim` file, as the page shows it.
fn prim_format(html: &str) -> Option<&str> {
    let rest = html.split("<h2>prim format</h2>").nth(1)?;
    rest.split("</pre>").next()
}

/// Each `<tag>..</tag>` in `html`, drawings left out.
fn elements(html: &str, tag: &str) -> Vec<String> {
    let html = without_svg(html);
    let (open, close) = (format!("<{tag}>"), format!("</{tag}>"));
    let mut out = vec![];
    let mut rest = html.as_str();
    while let Some(i) = rest.find(&open) {
        let j = rest[i..].find(&close).unwrap() + i;
        out.push(rest[i + open.len()..j].to_string());
        rest = &rest[j..];
    }
    out
}

fn without_svg(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(i) = rest.find("<svg") {
        out.push_str(&rest[..i]);
        rest = &rest[rest[i..].find("</svg>").unwrap() + i + 6..];
    }
    out.push_str(rest);
    out
}

/// A section's caption's plane, if it is one.
fn plane(caption: &str) -> Option<f64> {
    let rest = caption.strip_prefix("Section at y = ")?;
    rest.split([',', ' ']).next()?.parse().ok()
}

/// Where a least clearance is reported (`at e5.`, `(p2–p3)`) left out.
fn unplaced(text: &str) -> String {
    let mut s = text.to_string();
    for (open, close) in [("</b>, at ", "."), ("minimum clearance (", ")")] {
        if let Some(i) = s.find(open) {
            let from = i + open.len();
            if let Some(j) = s[from..].find(close) {
                s.replace_range(from..from + j, "_");
            }
        }
    }
    s
}

/// Every label on the drawings, sorted.
fn svg_texts(html: &str) -> Vec<String> {
    let mut out = vec![];
    let mut rest = html;
    while let Some(i) = rest.find("<text") {
        let start = rest[i..].find('>').unwrap() + i + 1;
        let end = rest[start..].find("</text>").unwrap() + start;
        let label = &rest[start..end];
        if !label.starts_with("APPROVED ") && label != "NOT APPROVED" {
            out.push(label.to_string());
        }
        rest = &rest[end..];
    }
    out.sort();
    out
}

/// The fits' faces: (kind, ends sorted, clearance) for a slide fit, the
/// clearance for a revolved one; sorted.
fn fit_rows(html: &str) -> Vec<Vec<String>> {
    let mut out = vec![];
    for t in tables(html).into_iter().filter(|t| t.contains("<th>mate face</th>")) {
        for row in t.split("<tr>").skip(2) {
            let cells: Vec<String> = row
                .split("<td")
                .skip(1)
                .map(|c| c.split_once('>').unwrap().1.split("</td>").next().unwrap().to_string())
                .collect();
            out.push(if cells.len() == 5 {
                let mut ends: Vec<String> = cells[2].split(" → ").map(String::from).collect();
                ends.sort();
                vec![cells[1].clone(), ends.join(" "), cells[4].clone()]
            } else {
                vec![cells[3].clone()]
            });
        }
    }
    out.sort();
    out
}

#[test]
fn pages_say_what_the_python_pages_say() {
    let out = std::env::temp_dir().join(format!("primlib-docs-{}", std::process::id()));
    let o = Command::new(env!("CARGO_BIN_EXE_primlib")).args(["docs", out.to_str().unwrap()]).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let dir = out.join("primlib/primitives");
    let mut pages = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_string();
        if !name.ends_with(".html") || name.ends_with("_spec.html") {
            continue; // the Markdown and its figures (tests/markdown.rs); the specs below
        }
        let rs = std::fs::read_to_string(&path).unwrap();
        let py = std::fs::read_to_string(root().join("primlib/primitives").join(&name)).unwrap();
        let (rs_body, py_body) = (body(&rs), body(&py));
        for t in tables(&rs_body) {
            if t.contains("<th>mate face</th>") {
                continue; // below, as sets
            }
            assert!(py_body.contains(t), "{name}: a table the Python's page hasn't:\n{t}");
        }
        assert_eq!(fit_rows(&rs_body), fit_rows(&py_body), "{name}: the fits' faces");
        let intro = rs.split("all primitives</a></p>").nth(1).unwrap().split("<h2>").next().unwrap();
        assert!(!intro.is_empty() && py.contains(intro), "{name}: the introduction differs:\n{intro}");
        for tag in ["h2", "figcaption", "p"] {
            let (a, b) = (elements(&rs_body, tag), elements(&py_body, tag));
            assert_eq!(a.len(), b.len(), "{name}: <{tag}>s\n{a:#?}\n{b:#?}");
            for (x, y) in a.iter().zip(&b) {
                if let (Some(u), Some(v)) = (plane(x), plane(y)) {
                    assert!((u - v).abs() < 0.01, "{name}: {x} against {y}");
                } else {
                    assert_eq!(unplaced(x), unplaced(y), "{name}");
                }
            }
        }
        let (a, b) = (svg_texts(&rs_body), svg_texts(&py_body));
        assert_eq!(a, b, "{name}: the drawings' labels");
        assert_eq!(prim_format(&rs), prim_format(&py), "{name}: the part as a .prim file");
        assert!(rs.contains("<h2>Sign-off</h2>"), "{name}: no sign-off");
        pages += 1;
    }
    assert_eq!(pages, 31);
    let rs = std::fs::read_to_string(out.join("index.html")).unwrap();
    let py = std::fs::read_to_string(root().join("index.html")).unwrap();
    // Each row's primitive, key and description (its sign-off is the page's own).
    let first3 = |row: &str| row.splitn(5, "</td>").take(3).collect::<Vec<_>>().join("</td>");
    let rows: Vec<String> =
        // The groups, the other primitives and those in development.
        tables(&rs).iter().take(3).flat_map(|t| t.split("<tr>").skip(2).map(first3).collect::<Vec<_>>()).collect();
    assert_eq!(rows.len(), 31);
    for row in rows {
        assert!(py.contains(&format!("<tr>{row}</td>")), "index: {row}");
    }
    assert_eq!(elements(&rs, "h2"), elements(&py, "h2"), "the index's groups");
    assert_eq!(rs.split("<div class").next(), py.split("<div class").next(), "the index's head");
    let paths = |h: &str| h.split("<h2>Paths</h2>").nth(1).map(String::from);
    assert_eq!(paths(&rs), paths(&py), "the index's paths");

    // R7d: the rails' specifications, word for word; the measurements to
    // within 0.0005 (FreeCAD's points along a round fall a little short of
    // its extent, the arcs rebuilt from the mesh don't).
    for name in ["rail15_spec.html", "topeak_rail_spec.html"] {
        let rs = std::fs::read_to_string(dir.join(name)).unwrap();
        let py = std::fs::read_to_string(root().join("primlib/primitives").join(name)).unwrap();
        let (a, b) = (without_svg(&rs), without_svg(&py));
        let (ta, tb) = (tables(&a), tables(&b));
        assert_eq!(ta.len(), tb.len(), "{name}: tables");
        let measured = |t: &str| -> Vec<Vec<String>> {
            t.split("<tr>")
                .skip(2)
                .map(|r| {
                    r.split("<td")
                        .skip(1)
                        .map(|c| c.split_once('>').unwrap().1.split("</td>").next().unwrap().to_string())
                        .collect()
                })
                .collect()
        };
        let (ra, rb) = (measured(ta[ta.len() - 1]), measured(tb[tb.len() - 1]));
        assert_eq!(ra.len(), rb.len(), "{name}: verification rows");
        for (x, y) in ra.iter().zip(&rb) {
            assert_eq!((&x[0], &x[1], &x[3]), (&y[0], &y[1], &y[3]), "{name}");
            // Lined up on the point: figure and punctuation spaces round the number.
            let n = |c: &str| c.trim_matches(['\u{2007}', '\u{2008}']).parse::<f64>().unwrap();
            let (u, v): (f64, f64) = (n(&x[2]), n(&y[2]));
            assert!((u - v).abs() <= 0.0005, "{name}: {} measures {u}, the Python's {v}", x[0]);
        }
        let last = |h: &str| h[..h.rfind("<div class=\"wrap\"><table>").unwrap()].to_string();
        assert_eq!(last(&a), last(&b), "{name}: all but the verification table");
        assert_eq!(svg_texts(&rs), svg_texts(&py), "{name}: the drawings' labels");
    }

    // The dovetail path's page: from its introduction to its Use section
    // (which shows the Rust).
    let rs = std::fs::read_to_string(out.join("primlib/paths/dovetail.html")).unwrap();
    let py = std::fs::read_to_string(root().join("primlib/paths/dovetail.html")).unwrap();
    let middle = |h: &str| {
        without_svg(h)
            .split("all primitives and paths</a></p>")
            .nth(1)
            .unwrap()
            .split("<h2>Use")
            .next()
            .unwrap()
            .to_string()
    };
    assert_eq!(middle(&rs), middle(&py), "the dovetail's page");
    assert_eq!(svg_texts(&rs), svg_texts(&py), "the dovetail's drawings' labels");
}
