//! The FreeCAD writer: a primitive's `.prim` as a `.FCStd` that stock FreeCAD
//! opens and recomputes, as the Python's FreeCAD target makes it
//! (`primlib/targets/freecad.py`, `Primitive.make`): a `Params` sheet of
//! aliased rows, and an object for each operation, every size an expression
//! over the sheet.
//!
//! The file holds `Document.xml`, each object's type, links, the few
//! properties that aren't expressions, and its expressions, marked touched so
//! that FreeCAD builds it on the first recompute. FreeCAD fills in every
//! other property with its default; and `GuiDocument.xml`, which shows
//! only the part.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use primlib_prim::expr::{Env, evaluate};
use primlib_prim::json::Value as Json;
use primlib_prim::{Error, Prim};

use crate::zip;

/// The Draft objects' properties, as FreeCAD 1.1 saves them (made by
/// `Draft.make_ortho_array`, `make_polar_array` with `use_link=False` and
/// `Fuse`, and `make_shapestring` scaled to its cap height): every one is
/// written, since Draft adds only a few when it opens a file.
const ORTHO: &str = include_str!("draft/ortho.xml");
const POLAR: &str = include_str!("draft/polar.xml");
const SHAPESTRING: &str = include_str!("draft/shapestring.xml");

/// An empty compound, as FreeCAD saves one.
const EMPTY_SHAPE: &str = "\nCASCADE Topology V1, (c) Matra-Datavision\nLocations 0\nCurve2ds 0\nCurves 0\nPolygon3D 0\nPolygonOnTriangulations 0\nSurfaces 0\nTriangulations 0\n\nTShapes 1\nCo\n\n1100000\n*\n\n+1 0 ";

/// The sheet's name, as the Python's `SHEET`.
const SHEET: &str = "Params";

type M3 = [[f64; 3]; 3];
const IDENTITY: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn mul(a: &M3, b: &M3) -> M3 {
    let mut m = [[0.0; 3]; 3];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, c) in row.iter_mut().enumerate() {
            *c = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    m
}

fn apply(m: &M3, v: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| (0..3).map(|k| m[i][k] * v[k]).sum())
}

/// The rotation by `degrees` about the unit `axis`.
fn about(axis: [f64; 3], degrees: f64) -> M3 {
    let (s, c) = degrees.to_radians().sin_cos();
    let [x, y, z] = axis;
    let t = 1.0 - c;
    [
        [t * x * x + c, t * x * y - s * z, t * x * z + s * y],
        [t * x * y + s * z, t * y * y + c, t * y * z - s * x],
        [t * x * z - s * y, t * y * z + s * x, t * z * z + c],
    ]
}

/// The rotation taking the primitive's z onto a cylinder's `axis`, as the
/// Python's `_AXES`.
fn axis_rotation(axis: usize) -> M3 {
    match axis {
        0 => about([0.0, 1.0, 0.0], 90.0),
        1 => about([1.0, 0.0, 0.0], -90.0),
        _ => IDENTITY,
    }
}

/// The least rotation taking +z onto the unit `n`.
fn z_onto(n: [f64; 3]) -> M3 {
    let c = n[2].clamp(-1.0, 1.0);
    let cross = [-n[1], n[0], 0.0]; // z × n
    let s = (cross[0] * cross[0] + cross[1] * cross[1]).sqrt();
    if s < 1e-12 {
        return if c > 0.0 { IDENTITY } else { about([1.0, 0.0, 0.0], 180.0) };
    }
    about([cross[0] / s, cross[1] / s, 0.0], c.acos().to_degrees())
}

/// A rotation matrix as FreeCAD's quaternion (x, y, z, w).
fn quaternion(m: &M3) -> [f64; 4] {
    let tr = m[0][0] + m[1][1] + m[2][2];
    let q = if tr > 0.0 {
        let s = (tr + 1.0).sqrt() * 2.0;
        [(m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, s / 4.0]
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        [s / 4.0, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s, (m[2][1] - m[1][2]) / s]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        [(m[0][1] + m[1][0]) / s, s / 4.0, (m[1][2] + m[2][1]) / s, (m[0][2] - m[2][0]) / s]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        [(m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, s / 4.0, (m[1][0] - m[0][1]) / s]
    };
    let n = q.iter().map(|x| x * x).sum::<f64>().sqrt();
    q.map(|x| x / n)
}

/// The rotation of FreeCAD's quaternion (x, y, z, w).
fn from_quaternion([x, y, z, w]: [f64; 4]) -> M3 {
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

fn about_z(degrees: f64) -> M3 {
    about([0.0, 0.0, 1.0], degrees)
}

/// The XZ plane: a sketch's (u, v) at (u, 0, v).
fn xz() -> M3 {
    about([1.0, 0.0, 0.0], 90.0)
}

/// A sketch plane's rotation and the axis of its normal, as the Python's
/// `_PLANES`: each right-handed, xy → z, yz → x, zx → y.
fn plane(name: &str) -> Result<(M3, usize), Error> {
    match name {
        "xy" => Ok((IDENTITY, 2)),
        "yz" => Ok((from_quaternion([0.5, 0.5, 0.5, 0.5]), 0)),
        "zx" => Ok((from_quaternion([-0.5, -0.5, -0.5, 0.5]), 1)),
        _ => Err(Error(format!("plane {name:?}: xy, yz or zx"))),
    }
}

// Sketcher's constraint types.
const COINCIDENT: u8 = 1;
const TANGENT: u8 = 5;
const DISTANCE_X: u8 = 7;
const DISTANCE_Y: u8 = 8;
const RADIUS: u8 = 11;
const POINT_ON_OBJECT: u8 = 13;

/// A sketch's line or arc.
enum Geo {
    /// From, to, and whether it is construction.
    Line([f64; 2], [f64; 2], bool),
    /// Centre, radius, start and end angles (rad, anticlockwise).
    Arc([f64; 2], f64, f64, f64),
}

impl Geo {
    fn xml(&self, id: usize) -> String {
        let construction = matches!(self, Geo::Line(_, _, true));
        let (kind, body) = match self {
            Geo::Line(a, b, _) => (
                "Part::GeomLineSegment",
                format!(
                    "<LineSegment StartX=\"{:.16}\" StartY=\"{:.16}\" StartZ=\"0\" EndX=\"{:.16}\" EndY=\"{:.16}\" EndZ=\"0\"/>",
                    a[0], a[1], b[0], b[1]
                ),
            ),
            Geo::Arc(c, r, start, end) => (
                "Part::GeomArcOfCircle",
                format!(
                    "<ArcOfCircle CenterX=\"{:.16}\" CenterY=\"{:.16}\" CenterZ=\"0\" NormalX=\"0\" NormalY=\"0\" NormalZ=\"1\" AngleXU=\"0\" Radius=\"{r:.16}\" StartAngle=\"{start:.16}\" EndAngle=\"{end:.16}\"/>",
                    c[0], c[1]
                ),
            ),
        };
        format!(
            "<Geometry type=\"{kind}\" id=\"{id}\" migrated=\"1\"><GeoExtensions count=\"1\"><GeoExtension type=\"Sketcher::SketchGeometryExtension\" id=\"{id}\" internalGeometryType=\"0\" geometryModeFlags=\"{:032b}\" geometryLayer=\"0\"/></GeoExtensions>{body}<Construction value=\"{}\"/></Geometry>",
            if construction { 2 } else { 0 },
            u8::from(construction)
        )
    }
}

/// A sketch constraint: its name, type, value, and the geometry and point
/// (1 start, 2 end, 0 the whole) of its first and second elements.
struct Con {
    name: String,
    kind: u8,
    value: f64,
    first: (usize, u8),
    second: Option<(usize, u8)>,
}

impl Con {
    fn new(name: &str, kind: u8, value: f64, first: (usize, u8), second: Option<(usize, u8)>) -> Con {
        Con { name: name.to_string(), kind, value, first, second }
    }

    fn xml(&self) -> String {
        const UNDEF: i64 = -2000;
        let (s, sp) = self.second.map_or((UNDEF, 0), |(g, p)| (g as i64, p));
        let (f, fp) = (self.first.0 as i64, self.first.1);
        format!(
            "<Constrain Name=\"{}\" Type=\"{}\" Value=\"{:.16}\" LabelDistance=\"10\" LabelPosition=\"0\" IsDriving=\"1\" IsInVirtualSpace=\"0\" IsVisible=\"1\" IsActive=\"1\" First=\"{f}\" FirstPos=\"{fp}\" Second=\"{s}\" SecondPos=\"{sp}\" Third=\"{UNDEF}\" ThirdPos=\"0\" ElementIds=\"{f} {s} {UNDEF}\" ElementPositions=\"{fp} {sp} 0\" />",
            esc(&self.name),
            self.kind,
            self.value
        )
    }
}

/// A rounded vertex: its arc, whether it turns left, where it meets the
/// edge before and the edge after.
type Round = (Geo, bool, [f64; 2], [f64; 2]);

/// The real edges of a pinned polygon with rounded vertices, as the
/// Python's `_round_corners`: the polygon (geometry 0 … n-1) is construction;
/// each real line lies on its edge, an end at a plain vertex coincident with
/// it, an end at a rounded vertex sliding along the edge to meet the vertex's
/// arc, tangent to both edges, its radius `fillet{k}` bound to r. The
/// tangencies are written undecided (0), for the solver to settle from the
/// geometry as drawn.
fn round_corners(
    name: &str,
    pts: &[[f64; 2]],
    radii: &[Option<(String, f64)>],
    geo: &mut Vec<Geo>,
    cons: &mut Vec<Con>,
    bound: &mut Vec<(String, String)>,
) -> Result<(), Error> {
    let n = pts.len();
    let unit = |v: [f64; 2]| {
        let l = v[0].hypot(v[1]);
        [v[0] / l, v[1] / l]
    };
    let mut t = vec![0.0; n];
    let mut arcs: Vec<Option<Round>> = (0..n).map(|_| None).collect();
    for (k, r) in radii.iter().enumerate() {
        let Some((_, rv)) = r else { continue };
        let prev = pts[(k + n - 1) % n];
        let u = unit([pts[k][0] - prev[0], pts[k][1] - prev[1]]);
        let next = pts[(k + 1) % n];
        let w = unit([next[0] - pts[k][0], next[1] - pts[k][1]]);
        let turn = u[0] * w[1] - u[1] * w[0];
        if *rv <= 0.0 || turn.abs() < 1e-9 {
            return Err(Error(format!("{name}: vertex {k} can't be rounded (radius {rv:.4})")));
        }
        let half = (-(u[0] * w[0] + u[1] * w[1])).clamp(-1.0, 1.0).acos() / 2.0;
        t[k] = rv / half.tan();
        let p1 = [pts[k][0] - u[0] * t[k], pts[k][1] - u[1] * t[k]];
        let p2 = [pts[k][0] + w[0] * t[k], pts[k][1] + w[1] * t[k]];
        let left = turn > 0.0;
        let nrm = if left { [-u[1], u[0]] } else { [u[1], -u[0]] };
        let c = [p1[0] + nrm[0] * rv, p1[1] + nrm[1] * rv];
        let (a, b) = if left { (p1, p2) } else { (p2, p1) };
        let start = (a[1] - c[1]).atan2(a[0] - c[0]);
        let mut end = (b[1] - c[1]).atan2(b[0] - c[0]);
        if end <= start {
            end += 2.0 * std::f64::consts::PI;
        }
        arcs[k] = Some((Geo::Arc(c, *rv, start, end), left, p1, p2));
    }
    for i in 0..n {
        let j = (i + 1) % n;
        if t[i] + t[j] >= (pts[j][0] - pts[i][0]).hypot(pts[j][1] - pts[i][1]) - 1e-6 {
            return Err(Error(format!("{name}: the rounds at vertices {i} and {j} don't fit on the edge between")));
        }
    }
    let mut lines = vec![];
    for i in 0..n {
        let j = (i + 1) % n;
        let a = arcs[i].as_ref().map_or(pts[i], |x| x.3);
        let b = arcs[j].as_ref().map_or(pts[j], |x| x.2);
        geo.push(Geo::Line(a, b, false));
        lines.push(geo.len() - 1);
    }
    for (i, &line) in lines.iter().enumerate() {
        let j = (i + 1) % n;
        for (pos, k) in [(1, i), (2, j)] {
            cons.push(match arcs[k] {
                None => Con::new("", COINCIDENT, 0.0, (line, pos), Some((k, 1))),
                Some(_) => Con::new("", POINT_ON_OBJECT, 0.0, (line, pos), Some((i, 0))),
            });
        }
    }
    for (k, arc) in arcs.into_iter().enumerate() {
        let Some((g, left, _, _)) = arc else { continue };
        let Geo::Arc(_, rv, _, _) = g else { unreachable!() };
        geo.push(g);
        let id = geo.len() - 1;
        let (into, out) = if left { (1, 2) } else { (2, 1) };
        cons.push(Con::new("", TANGENT, 0.0, (lines[(k + n - 1) % n], 2), Some((id, into))));
        cons.push(Con::new("", TANGENT, 0.0, (id, out), Some((lines[k], 1))));
        cons.push(Con::new(&format!("fillet{k}"), RADIUS, rv, (id, 0), None));
        bound.push((format!(".Constraints.fillet{k}"), radii[k].as_ref().map(|r| r.0.clone()).unwrap_or_default()));
    }
    Ok(())
}

/// Text for an XML attribute.
fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\n' => out.push_str("&#10;"),
            c => out.push(c),
        }
    }
    out
}

/// A property that isn't an expression: its type and its XML.
struct Prop {
    name: &'static str,
    kind: &'static str,
    xml: String,
}

fn links(names: &[String]) -> String {
    let mut xml = format!("<LinkList count=\"{}\">", names.len());
    for n in names {
        let _ = write!(xml, "<Link value=\"{}\"/>", esc(n));
    }
    xml + "</LinkList>"
}

/// A FreeCAD object.
struct Obj {
    kind: &'static str,
    name: String,
    props: Vec<Prop>,
    /// path → expression, as FreeCAD's `ExpressionEngine`.
    exprs: Vec<(String, String)>,
    /// The objects it links to.
    links: Vec<String>,
    rotation: M3,
    /// The placement's base where it isn't an expression.
    base: [f64; 3],
    visible: bool,
    /// The `PrimlibPrimitive` property: the key of the primitive it is.
    primitive: Option<String>,
    /// A Draft object's properties, as FreeCAD saves them (`cli/src/draft/`).
    draft: Option<String>,
}

impl Obj {
    fn expr(&self, path: &str) -> Option<&str> {
        self.exprs.iter().find(|(p, _)| p == path).map(|(_, e)| e.as_str())
    }

    /// Bind `path` to `expr`, or unbind it (None).
    fn bind(&mut self, path: &str, expr: Option<String>) {
        self.exprs.retain(|(p, _)| p != path);
        if let Some(e) = expr {
            self.exprs.push((path.to_string(), e));
        }
    }
}

fn base_path(axis: usize) -> String {
    format!(".Placement.Base.{}", ["x", "y", "z"][axis])
}

/// The expressions (or an object of the file) an operation's field holds.
fn field<'j>(op: &'j Json, key: &str) -> Result<&'j Json, Error> {
    op.get(key).ok_or_else(|| Error(format!("{}: no {key:?}", op_label(op))))
}

fn op_label(op: &Json) -> String {
    let kind = op.get("op").and_then(Json::as_str).unwrap_or("?");
    match op.get("name").and_then(Json::as_str) {
        Some(n) => format!("{kind} {n:?}"),
        None => kind.to_string(),
    }
}

fn text(op: &Json, key: &str) -> Result<String, Error> {
    let v = field(op, key)?;
    match (v.as_str(), v.as_f64()) {
        (Some(s), _) => Ok(s.to_string()),
        (None, Some(x)) => Ok(format!("{x}")),
        _ => Err(Error(format!("{}: {key:?} is not an expression", op_label(op)))),
    }
}

fn texts(op: &Json, key: &str) -> Result<Vec<Option<String>>, Error> {
    let a = field(op, key)?.as_array().ok_or_else(|| Error(format!("{}: {key:?} is not a list", op_label(op))))?;
    Ok(a.iter().map(|v| v.as_str().map(String::from).or_else(|| v.as_f64().map(|x| format!("{x}")))).collect())
}

fn span(op: &Json, key: &str) -> Result<(String, String), Error> {
    match texts(op, key)?.as_slice() {
        [Some(a), Some(b)] => Ok((a.clone(), b.clone())),
        _ => Err(Error(format!("{}: {key:?} is not a span", op_label(op)))),
    }
}

fn reference(op: &Json, key: &str) -> Result<usize, Error> {
    field(op, key)?.as_index().ok_or_else(|| Error(format!("{}: {key:?} is not an operation", op_label(op))))
}

fn references(op: &Json, key: &str) -> Result<Vec<usize>, Error> {
    let a = field(op, key)?.as_array().ok_or_else(|| Error(format!("{}: {key:?} is not a list", op_label(op))))?;
    a.iter()
        .map(|v| v.as_index().ok_or_else(|| Error(format!("{}: {key:?} holds a non-operation", op_label(op)))))
        .collect()
}

fn axis_of(op: &Json, key: &str) -> Result<usize, Error> {
    match op.get(key).and_then(Json::as_str) {
        Some("x") => Ok(0),
        Some("y") => Ok(1),
        Some("z") => Ok(2),
        a => Err(Error(format!("{}: {key} {a:?}", op_label(op)))),
    }
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Whether an expression in `v` names the series index `i`.
fn mentions_index(v: &Json) -> bool {
    if let Some(s) = v.as_str() {
        let chars: Vec<char> = s.chars().collect();
        (0..chars.len()).any(|k| {
            chars[k] == 'i'
                && !(k > 0 && (is_word(chars[k - 1]) || chars[k - 1] == '.'))
                && !chars.get(k + 1).is_some_and(|&c| is_word(c))
        })
    } else if let Some(a) = v.as_array() {
        a.iter().any(mentions_index)
    } else if let Some(o) = v.as_object() {
        o.iter().any(|(_, x)| mentions_index(x))
    } else {
        false
    }
}

/// `expr` with each name of `env` replaced by its expression, in brackets
/// (a conditional gets a unary plus as well, which FreeCAD keeps when it
/// saves), as the Python's `expand`; each `xmin(@id)` and the like by
/// `extent(id, axis, max)`. Text in `<<…>>` is left as it is.
fn expand(
    expr: &str,
    env: &HashMap<String, String>,
    extent: &mut dyn FnMut(usize, usize, bool) -> Result<String, Error>,
) -> Result<String, Error> {
    let chars: Vec<char> = expr.chars().collect();
    let mut out = String::with_capacity(expr.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '<' && chars.get(i + 1) == Some(&'<') {
            let end = (i + 2..chars.len().saturating_sub(1))
                .find(|&k| chars[k] == '>' && chars[k + 1] == '>')
                .map_or(chars.len(), |k| k + 2);
            out.extend(&chars[i..end]);
            i = end;
            continue;
        }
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
        let mut k = i;
        while k < chars.len() && chars[k].is_whitespace() {
            k += 1;
        }
        if chars.get(i) == Some(&'.') {
            out.push_str(&word);
        } else if chars.get(k) == Some(&'(') {
            let bounds = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];
            match bounds.iter().position(|b| *b == word) {
                Some(n) => {
                    let close =
                        (k..chars.len()).find(|&j| chars[j] == ')').ok_or_else(|| Error(format!("{expr}: no )")))?;
                    let inner: String = chars[k + 1..close].iter().collect();
                    let id = inner
                        .trim()
                        .strip_prefix('@')
                        .and_then(|d| d.parse().ok())
                        .ok_or_else(|| Error(format!("{word}({inner}): an operation, @id")))?;
                    out.push_str(&extent(id, n / 2, n % 2 == 1)?);
                    i = close + 1;
                }
                None => out.push_str(&word),
            }
        } else {
            match env.get(&word) {
                Some(e) if e.contains('?') => {
                    let _ = write!(out, "+({e})");
                }
                Some(e) => {
                    let _ = write!(out, "({e})");
                }
                None => out.push_str(&word),
            }
        }
    }
    Ok(out)
}

/// A sheet cell: address, content, alias, style.
struct Cell {
    address: String,
    content: String,
    alias: Option<String>,
    style: Option<&'static str>,
}

/// The `Params` sheet, laid out as the Python's `Primitive.bind`.
#[derive(Default)]
struct Sheet {
    cells: Vec<Cell>,
    next: usize,
}

impl Sheet {
    fn new() -> Sheet {
        let mut s = Sheet { cells: vec![], next: 2 };
        for (col, title) in [("A", "alias"), ("B", "value"), ("C", "note")] {
            s.cells.push(Cell {
                address: format!("{col}1"),
                content: format!("'{title}"),
                alias: None,
                style: Some("bold"),
            });
        }
        s
    }

    /// A title row, with a blank row above unless at the top.
    fn section(&mut self, title: &str, style: &'static str) {
        if self.next > 2 {
            self.next += 1;
        }
        self.cells.push(Cell {
            address: format!("A{}", self.next),
            content: format!("'{title}"),
            alias: None,
            style: Some(style),
        });
        self.next += 1;
    }

    /// An aliased row: alias, content, note.
    fn row(&mut self, alias: &str, content: &str, note: &str) {
        let r = self.next;
        self.cells.push(Cell { address: format!("A{r}"), content: format!("'{alias}"), alias: None, style: None });
        self.cells.push(Cell {
            address: format!("B{r}"),
            content: content.to_string(),
            alias: Some(alias.to_string()),
            style: None,
        });
        if !note.is_empty() {
            self.cells.push(Cell { address: format!("C{r}"), content: format!("'{note}"), alias: None, style: None });
        }
        self.next += 1;
    }
}

/// What the writer makes of one operation in one place: an object, or a
/// series' pieces before they're joined.
struct Writer<'a> {
    prim: &'a Prim,
    name: String,
    ops: HashMap<usize, &'a Json>,
    /// Each name → its expression over the sheet, for the objects.
    env: HashMap<String, String>,
    /// The values, for what is fixed when the file is written: a choice, a count.
    values: Env,
    objs: Vec<Obj>,
    taken: HashSet<String>,
    /// (operation, series index) → object.
    made: HashMap<(usize, Option<usize>), usize>,
    /// Files beside `Document.xml`: each Draft array's placement list.
    files: Vec<(String, Vec<u8>)>,
}

impl Writer<'_> {
    /// A new object of `kind`, named `{name}_{suffix}` (or `name`), made
    /// unique as FreeCAD does, by a number after it.
    fn add(&mut self, kind: &'static str, suffix: Option<&str>) -> usize {
        let want = match suffix {
            Some(s) => format!("{}_{s}", self.name),
            None => self.name.clone(),
        };
        self.add_named(kind, want)
    }

    /// A new object of `kind` named `want`, made unique.
    fn add_named(&mut self, kind: &'static str, want: String) -> usize {
        let mut name = want.clone();
        let mut n = 0;
        while self.taken.contains(&name) {
            n += 1;
            name = format!("{want}{n:03}");
        }
        self.taken.insert(name.clone());
        self.objs.push(Obj {
            kind,
            name,
            props: vec![],
            exprs: vec![],
            links: vec![],
            rotation: IDENTITY,
            base: [0.0; 3],
            visible: false,
            primitive: None,
            draft: None,
        });
        self.objs.len() - 1
    }

    /// `expr` over the sheet, `i` the series index if in one.
    fn x(&mut self, expr: &str, i: Option<usize>) -> Result<String, Error> {
        let mut env = std::mem::take(&mut self.env);
        if let Some(k) = i {
            env.insert("i".into(), k.to_string());
        }
        let mut refs = vec![];
        let out = expand(expr, &env, &mut |id, axis, max| {
            refs.push(id);
            Ok(format!("\u{0}{id}.Shape.BoundBox.{}{}", ["X", "Y", "Z"][axis], if max { "Max" } else { "Min" }))
        });
        env.remove("i");
        self.env = env;
        let mut out = out?;
        for id in refs {
            let obj = self.build(id, i)?;
            out = out.replace(&format!("\u{0}{id}."), &format!("{}.", self.objs[obj].name));
        }
        Ok(out)
    }

    /// The value of `expr` now, for what the file fixes.
    fn value(&self, expr: &str, i: Option<usize>) -> Result<f64, Error> {
        let mut env = self.values.clone();
        if let Some(k) = i {
            env.set("i", k as f64);
        }
        evaluate(expr, &env).map_err(|e| Error(format!("{expr}: {e}")))
    }

    fn bind(&mut self, obj: usize, path: &str, expr: &str, i: Option<usize>) -> Result<(), Error> {
        let e = self.x(expr, i)?;
        self.objs[obj].bind(path, Some(e));
        Ok(())
    }

    fn link(&mut self, obj: usize, prop: &'static str, to: &[usize]) {
        let names: Vec<String> = to.iter().map(|&t| self.objs[t].name.clone()).collect();
        let single = ["Base", "Tool", "Source"].contains(&prop);
        let xml = if single { format!("<Link value=\"{}\"/>", esc(&names[0])) } else { links(&names) };
        let kind = if single { "App::PropertyLink" } else { "App::PropertyLinkList" };
        self.objs[obj].links.extend(names);
        self.objs[obj].props.push(Prop { name: prop, kind, xml });
    }

    fn refine(&mut self, obj: usize) {
        self.objs[obj].props.push(Prop {
            name: "Refine",
            kind: "App::PropertyBool",
            xml: "<Bool value=\"true\"/>".into(),
        });
    }

    fn boolean(&mut self, kind: &'static str, suffix: Option<&str>, of: &[usize]) -> usize {
        let obj = self.add(kind, suffix);
        self.link(obj, "Shapes", of);
        self.refine(obj);
        obj
    }

    /// A Draft array of `base`, fused, its properties those of `template`
    /// (`cli/src/draft/`), its placement list a file of its own, empty until
    /// it is recomputed.
    fn draft(&mut self, template: &str, suffix: Option<&str>, base: usize) -> usize {
        let obj = self.add("Part::FeaturePython", suffix);
        let list = match self.files.len() {
            0 => "PlacementList".to_string(),
            n => format!("PlacementList{n}"),
        };
        self.files.push((list.clone(), 0u32.to_le_bytes().to_vec()));
        // An empty shape, not none: Draft builds an array with no shape as
        // soon as it is opened, before its base is built, and fails.
        let name = self.objs[obj].name.clone();
        self.files.push((format!("{name}.Shape.brp"), EMPTY_SHAPE.as_bytes().to_vec()));
        let base_name = self.objs[base].name.clone();
        self.objs[obj].links.push(base_name.clone());
        let mut xml = template.replace("{BASE}", &esc(&base_name)).replace("{PLIST}", &list);
        let _ = write!(
            xml,
            "<Property name=\"Shape\" type=\"Part::PropertyPartShape\">\n<Part file=\"{}.Shape.brp\"/>\n</Property>\n",
            esc(&name)
        );
        self.objs[obj].draft = Some(xml);
        obj
    }

    fn flag(&mut self, obj: usize, name: &'static str, on: bool) {
        self.objs[obj].props.push(Prop { name, kind: "App::PropertyBool", xml: format!("<Bool value=\"{on}\"/>") });
    }

    fn vector(&mut self, obj: usize, name: &'static str, v: [f64; 3]) {
        let xml = format!("<PropertyVector valueX=\"{:.16}\" valueY=\"{:.16}\" valueZ=\"{:.16}\"/>", v[0], v[1], v[2]);
        self.objs[obj].props.push(Prop { name, kind: "App::PropertyVector", xml });
    }

    /// A sketch's name, as the Python's: `{name}_{suffix or kind}_sketch`,
    /// a loft's numbered.
    fn sketch_name(&self, suffix: Option<&str>, kind: &str, k: Option<usize>) -> String {
        let k = k.map(|k| k.to_string()).unwrap_or_default();
        format!("{}_{}_sketch{k}", self.name, suffix.unwrap_or(kind))
    }

    /// A closed polygon sketch `name` placed by `rot`, as the Python's
    /// `pinned_sketch`: vertex k held by the constraints `{labels[0]}{k}` and
    /// `{labels[1]}{k}`, bound to its expressions; a vertex (a, b, r) whose
    /// radius is over 0 now is rounded by a tangent arc, its radius the
    /// constraint `fillet{k}`, the polygon then construction lines the real
    /// edges lie on.
    fn sketch(
        &mut self,
        name: &str,
        points: &Json,
        rot: &M3,
        labels: [&str; 2],
        i: Option<usize>,
    ) -> Result<usize, Error> {
        let rows = points.as_array().ok_or_else(|| Error(format!("{name}: the points are not a list")))?;
        let mut exprs: Vec<(String, String)> = vec![];
        let mut pts: Vec<[f64; 2]> = vec![];
        let mut radii: Vec<Option<(String, f64)>> = vec![];
        for p in rows {
            let e: Vec<String> =
                p.as_array().unwrap_or_default().iter().filter_map(|v| v.as_str().map(String::from)).collect();
            if e.len() < 2 || e.len() > 3 {
                return Err(Error(format!("{name}: a point is (a, b) or (a, b, radius)")));
            }
            pts.push([self.value(&e[0], i)?, self.value(&e[1], i)?]);
            exprs.push((self.x(&e[0], i)?, self.x(&e[1], i)?));
            radii.push(match e.get(2) {
                Some(r) if self.value(r, i)? > 1e-6 => Some((self.x(r, i)?, self.value(r, i)?)),
                _ => None,
            });
        }
        let n = pts.len();
        for k in 0..n {
            let (p, q) = (pts[k], pts[(k + 1) % n]);
            if (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-6 {
                return Err(Error(format!(
                    "{name}: profile vertices {k} and {} coincide at {}={:.4}, {}={:.4}",
                    (k + 1) % n,
                    labels[0],
                    p[0],
                    labels[1],
                    p[1]
                )));
            }
        }
        let rounded = radii.iter().any(Option::is_some);
        let mut geo: Vec<Geo> = (0..n).map(|k| Geo::Line(pts[k], pts[(k + 1) % n], rounded)).collect();
        let mut cons: Vec<Con> =
            (0..n).map(|k| Con::new("", COINCIDENT, 0.0, (k, 2), Some(((k + 1) % n, 1)))).collect();
        let mut bound = vec![];
        for (k, (a, b)) in exprs.into_iter().enumerate() {
            cons.push(Con::new(&format!("{}{k}", labels[0]), DISTANCE_X, pts[k][0], (k, 1), None));
            cons.push(Con::new(&format!("{}{k}", labels[1]), DISTANCE_Y, pts[k][1], (k, 1), None));
            bound.push((format!(".Constraints.{}{k}", labels[0]), a));
            bound.push((format!(".Constraints.{}{k}", labels[1]), b));
        }
        if rounded {
            round_corners(name, &pts, &radii, &mut geo, &mut cons, &mut bound)?;
        }
        let obj = self.add_named("Sketcher::SketchObject", name.to_string());
        self.objs[obj].rotation = *rot;
        self.objs[obj].exprs = bound;
        let mut xml = format!("<GeometryList count=\"{}\">", geo.len());
        for (k, g) in geo.iter().enumerate() {
            xml.push_str(&g.xml(k + 1));
        }
        xml.push_str("</GeometryList>");
        self.objs[obj].props.push(Prop { name: "Geometry", kind: "Part::PropertyGeometryList", xml });
        let mut xml = format!("<ConstraintList count=\"{}\">", cons.len());
        for c in &cons {
            xml.push_str(&c.xml());
        }
        xml.push_str("</ConstraintList>");
        self.objs[obj].props.push(Prop { name: "Constraints", kind: "Sketcher::PropertyConstraintList", xml });
        Ok(obj)
    }

    /// Whether operation `id`, or one it is made of, reads the series index.
    fn uses_index(&self, id: usize, seen: &mut HashSet<usize>) -> bool {
        if !seen.insert(id) {
            return false;
        }
        let Some(op) = self.ops.get(&id) else { return false };
        let skip = ["op", "name", "axis", "plane", "join", "index", "along"];
        if op.as_object().is_some_and(|o| o.iter().any(|(k, v)| !skip.contains(&k.as_str()) && mentions_index(v))) {
            return true;
        }
        let mut children = vec![];
        for key in ["base", "item", "then", "otherwise"] {
            if let Some(id) = op.get(key).and_then(Json::as_index) {
                children.push(id);
            }
        }
        for key in ["of", "tools"] {
            if let Some(a) = op.get(key).and_then(Json::as_array) {
                children.extend(a.iter().filter_map(Json::as_index));
            }
        }
        children.into_iter().any(|c| self.uses_index(c, seen))
    }

    /// The object operation `id` makes, `i` the series index if in one.
    fn build(&mut self, id: usize, i: Option<usize>) -> Result<usize, Error> {
        let key = (id, if i.is_some() && self.uses_index(id, &mut HashSet::new()) { i } else { None });
        if let Some(&obj) = self.made.get(&key) {
            return Ok(obj);
        }
        let op = *self.ops.get(&id).ok_or_else(|| Error(format!("no operation {id}")))?;
        let obj = self.op(op, i).map_err(|e| Error(format!("{} (@{id}): {}", op_label(op), e.0)))?;
        self.made.insert(key, obj);
        Ok(obj)
    }

    fn op(&mut self, op: &Json, i: Option<usize>) -> Result<usize, Error> {
        let kind = op.get("op").and_then(Json::as_str).unwrap_or("");
        let suffix = op.get("name").and_then(Json::as_str).map(String::from);
        let suffix = suffix.as_deref();
        match kind {
            "box" => {
                let obj = self.add("Part::Box", suffix);
                for (axis, (key, size)) in [("x", "Length"), ("y", "Width"), ("z", "Height")].into_iter().enumerate() {
                    let (lo, hi) = span(op, key)?;
                    self.bind(obj, size, &format!("({hi}) - ({lo})"), i)?;
                    self.bind(obj, &base_path(axis), &lo, i)?;
                }
                Ok(obj)
            }
            "beyond" => {
                let n: Vec<f64> =
                    field(op, "normal")?.as_array().unwrap_or_default().iter().filter_map(Json::as_f64).collect();
                let [a, b, c] = n[..] else { return Err(Error("the normal is not 3 numbers".into())) };
                let len = (a * a + b * b + c * c).sqrt();
                let n = [a / len, b / len, c / len];
                let (d, size) = (text(op, "d")?, text(op, "size").unwrap_or_else(|_| "500".into()));
                let obj = self.add("Part::Box", suffix);
                let rot = z_onto(n);
                let (u, v) = (apply(&rot, [1.0, 0.0, 0.0]), apply(&rot, [0.0, 1.0, 0.0]));
                self.objs[obj].rotation = rot;
                for p in ["Length", "Width", "Height"] {
                    self.bind(obj, p, &size, i)?;
                }
                for axis in 0..3 {
                    let e = format!("({d}) * ({:.10}) - ({size}) / 2 * ({:.10})", n[axis], u[axis] + v[axis]);
                    self.bind(obj, &base_path(axis), &e, i)?;
                }
                Ok(obj)
            }
            "cylinder" | "cone" => {
                let axis = axis_of(op, "axis")?;
                let obj = self.add(if kind == "cylinder" { "Part::Cylinder" } else { "Part::Cone" }, suffix);
                self.objs[obj].rotation = axis_rotation(axis);
                if kind == "cylinder" {
                    self.bind(obj, "Radius", &text(op, "r")?, i)?;
                } else {
                    self.bind(obj, "Radius1", &text(op, "r1")?, i)?;
                    self.bind(obj, "Radius2", &text(op, "r2")?, i)?;
                }
                let (lo, hi) = span(op, "span")?;
                self.bind(obj, "Height", &format!("({hi}) - ({lo})"), i)?;
                self.bind(obj, &base_path(axis), &lo, i)?;
                let centre = texts(op, "centre")?;
                for (a, c) in (0..3).filter(|&a| a != axis).zip(centre) {
                    self.bind(obj, &base_path(a), &c.ok_or_else(|| Error("a centre is two expressions".into()))?, i)?;
                }
                Ok(obj)
            }
            "sector" => {
                let cone = op.get("r2").is_some();
                let obj = self.add(if cone { "Part::Cone" } else { "Part::Cylinder" }, suffix);
                self.objs[obj].rotation = about([0.0, 0.0, 1.0], 90.0);
                let (lo, hi) = span(op, "span")?;
                if cone {
                    self.bind(obj, "Radius1", &text(op, "r")?, i)?;
                    self.bind(obj, "Radius2", &text(op, "r2")?, i)?;
                } else {
                    self.bind(obj, "Radius", &text(op, "r")?, i)?;
                }
                self.bind(obj, "Height", &format!("({hi}) - ({lo})"), i)?;
                self.bind(obj, "Angle", &text(op, "angle")?, i)?;
                self.bind(obj, &base_path(2), &lo, i)?;
                self.bind(obj, ".Placement.Rotation.Angle", &text(op, "start")?, i)?;
                Ok(obj)
            }
            "polygon" => {
                let sides = field(op, "sides")?.as_index().ok_or_else(|| Error("\"sides\" is not a count".into()))?;
                let obj = self.add("Part::Prism", suffix);
                self.objs[obj].props.push(Prop {
                    name: "Polygon",
                    kind: "App::PropertyIntegerConstraint",
                    xml: format!("<Integer value=\"{sides}\"/>"),
                });
                let (lo, hi) = span(op, "span")?;
                self.bind(obj, "Circumradius", &text(op, "r")?, i)?;
                self.bind(obj, "Height", &format!("({hi}) - ({lo})"), i)?;
                self.bind(obj, &base_path(2), &lo, i)?;
                Ok(obj)
            }
            "sphere" => {
                let obj = self.add("Part::Sphere", suffix);
                self.bind(obj, "Radius", &text(op, "r")?, i)?;
                for (axis, c) in texts(op, "centre")?.into_iter().enumerate() {
                    self.bind(
                        obj,
                        &base_path(axis),
                        &c.ok_or_else(|| Error("a centre is three expressions".into()))?,
                        i,
                    )?;
                }
                Ok(obj)
            }
            "fuse" | "common" => {
                let mut of = vec![];
                for id in references(op, "of")? {
                    of.push(self.build(id, i)?);
                }
                Ok(self.boolean(if kind == "fuse" { "Part::MultiFuse" } else { "Part::MultiCommon" }, suffix, &of))
            }
            "compound" => {
                let mut of = vec![];
                for id in references(op, "of")? {
                    of.push(self.build(id, i)?);
                }
                let obj = self.add("Part::Compound", suffix);
                self.link(obj, "Links", &of);
                Ok(obj)
            }
            "cut" => {
                let base = self.build(reference(op, "base")?, i)?;
                let mut tools = vec![];
                for id in references(op, "tools")? {
                    tools.push(self.build(id, i)?);
                }
                let tool = match tools.as_slice() {
                    [one] => *one,
                    _ => self.boolean("Part::MultiFuse", Some(&format!("{}_tools", suffix.unwrap_or("cut"))), &tools),
                };
                let obj = self.add("Part::Cut", suffix);
                self.link(obj, "Base", &[base]);
                self.link(obj, "Tool", &[tool]);
                self.refine(obj);
                Ok(obj)
            }
            "move" => {
                let obj = self.build(reference(op, "base")?, i)?;
                for (axis, d) in texts(op, "by")?.into_iter().enumerate() {
                    let Some(d) = d else { continue };
                    let d = self.x(&d, i)?;
                    let path = base_path(axis);
                    let o = &mut self.objs[obj];
                    let e = match o.expr(&path) {
                        Some(old) => format!("({old}) + ({d})"),
                        None if o.base[axis] != 0.0 => format!("{:?} + ({d})", o.base[axis]),
                        None => d,
                    };
                    o.bind(&path, Some(e));
                }
                Ok(obj)
            }
            "turn" => {
                let obj = self.build(reference(op, "base")?, i)?;
                let degrees = self.value(&text(op, "angle")?, i)?;
                let m = primlib_prim::recipe::turn(axis_of(op, "axis")?, degrees);
                let o = &mut self.objs[obj];
                if o.expr(".Placement.Rotation.Angle").is_some() {
                    return Err(Error("a sector's start is bound: it can't be turned too".into()));
                }
                let terms: Vec<Option<String>> = (0..3).map(|a| o.expr(&base_path(a)).map(String::from)).collect();
                let old = o.base;
                o.rotation = mul(&m, &o.rotation);
                o.base = apply(&m, old);
                for a in 0..3 {
                    let bound = (0..3).any(|k| terms[k].is_some() && m[a][k].abs() >= 1e-12);
                    let path = base_path(a);
                    if bound {
                        let mut parts = vec![];
                        for k in 0..3 {
                            let c = m[a][k];
                            if c.abs() < 1e-12 {
                                continue;
                            }
                            let t = terms[k].clone().unwrap_or_else(|| format!("{:?}", old[k]));
                            parts.push(if c == 1.0 {
                                format!("({t})")
                            } else if c == -1.0 {
                                format!("-({t})")
                            } else {
                                format!("{c:?} * ({t})")
                            });
                        }
                        o.bind(&path, Some(parts.join(" + ")));
                    } else if terms[a].is_some() {
                        o.bind(&path, None);
                    }
                }
                Ok(obj)
            }
            "choose" => {
                let guard = self.value(&text(op, "guard")?, i)?;
                self.build(reference(op, if guard > 0.0 { "then" } else { "otherwise" })?, i)
            }
            "series" => {
                if op.get("index").and_then(Json::as_str).is_some_and(|x| x != "i") {
                    return Err(Error("only an index \"i\" is read".into()));
                }
                let n = self.value(&text(op, "count")?, i)?.trunc();
                if n < 1.0 {
                    return Err(Error(format!("a count of {n}: nothing to build")));
                }
                let item = reference(op, "item")?;
                let mut items = vec![];
                for k in 0..n as usize {
                    items.push(self.build(item, Some(k))?);
                }
                let compound = op.get("join").and_then(Json::as_str) == Some("compound");
                Ok(match (items.as_slice(), compound) {
                    ([one], false) => *one,
                    (_, false) => self.boolean("Part::MultiFuse", suffix, &items),
                    (_, true) => {
                        let obj = self.add("Part::Compound", suffix);
                        self.link(obj, "Links", &items);
                        obj
                    }
                })
            }
            "revolve" => {
                let sketch = self.sketch(
                    &self.sketch_name(suffix, "revolve", None),
                    field(op, "points")?,
                    &xz(),
                    ["r", "z"],
                    i,
                )?;
                let obj = self.add("Part::Revolution", suffix);
                self.link(obj, "Source", &[sketch]);
                self.vector(obj, "Axis", [0.0, 0.0, 1.0]);
                self.vector(obj, "Base", [0.0, 0.0, 0.0]);
                self.flag(obj, "Solid", true);
                let (lo, hi) = span(op, "span")?;
                self.bind(obj, "Angle", &format!("({hi}) - ({lo})"), i)?;
                self.bind(obj, ".Placement.Rotation.Angle", &lo, i)?;
                Ok(obj)
            }
            "prism" => {
                let (rot, normal) = plane(&text(op, "plane")?)?;
                let (lo, hi) = span(op, "span")?;
                let sketch =
                    self.sketch(&self.sketch_name(suffix, "prism", None), field(op, "points")?, &rot, ["a", "b"], i)?;
                self.bind(sketch, &base_path(normal), &lo, i)?;
                let obj = self.add("Part::Extrusion", suffix);
                self.link(obj, "Base", &[sketch]);
                self.objs[obj].props.push(Prop {
                    name: "DirMode",
                    kind: "App::PropertyEnumeration",
                    xml: "<Integer value=\"2\"/>".into(),
                });
                self.flag(obj, "Solid", true);
                self.bind(obj, "LengthFwd", &format!("({hi}) - ({lo})"), i)?;
                Ok(obj)
            }
            "loft" | "loft_about" => {
                let about = kind == "loft_about";
                let (rot, normal) = if about { (xz(), 0) } else { plane(&text(op, "plane")?)? };
                let sections = field(op, "sections")?.as_array().unwrap_or_default();
                let mut sketches = vec![];
                for (k, sec) in sections.iter().enumerate() {
                    let name = self.sketch_name(suffix, "loft", Some(k));
                    let sketch = if about {
                        let turn = about_z(self.value(&text(sec, "angle")?, i)?);
                        self.sketch(&name, field(sec, "points")?, &mul(&turn, &rot), ["r", "z"], i)?
                    } else {
                        let sketch = self.sketch(&name, field(sec, "points")?, &rot, ["a", "b"], i)?;
                        self.bind(sketch, &base_path(normal), &text(sec, "at")?, i)?;
                        sketch
                    };
                    sketches.push(sketch);
                }
                let obj = self.add("Part::Loft", suffix);
                self.link(obj, "Sections", &sketches);
                self.flag(obj, "Solid", true);
                self.flag(obj, "Ruled", !about);
                Ok(obj)
            }
            "array" => {
                let base = self.build(reference(op, "base")?, i)?;
                let along =
                    field(op, "along")?.as_object().ok_or_else(|| Error("\"along\" is not an object".into()))?;
                let obj = self.draft(ORTHO, suffix, base);
                for (axis, a) in along {
                    let n = ["x", "y", "z"]
                        .iter()
                        .position(|x| x == axis)
                        .ok_or_else(|| Error(format!("along {axis:?}")))?;
                    let up = axis.to_uppercase();
                    self.bind(obj, &format!("Number{up}"), &text(a, "count")?, i)?;
                    self.bind(obj, &format!(".Interval{up}.{axis}"), &text(a, "step")?, i)?;
                    self.bind(obj, &base_path(n), &text(a, "start")?, i)?;
                }
                Ok(obj)
            }
            "polar" => {
                let base = self.build(reference(op, "base")?, i)?;
                let obj = self.draft(POLAR, suffix, base);
                self.bind(obj, "NumberPolar", &text(op, "count")?, i)?;
                self.bind(obj, "Angle", &text(op, "angle")?, i)?;
                Ok(obj)
            }
            "text" => {
                let obj = self.add("Part::Part2DObjectPython", suffix);
                self.objs[obj].draft = Some(SHAPESTRING.to_string());
                self.bind(obj, "String", &text(op, "string")?, i)?;
                self.bind(obj, "FontFile", &text(op, "font")?, i)?;
                self.bind(obj, "Size", &text(op, "size")?, i)?;
                let justify = op.get("justify").and_then(Json::as_str).unwrap_or("4").to_string();
                self.bind(obj, "Justification", &justify, i)?;
                for (axis, at) in texts(op, "at")?.into_iter().enumerate() {
                    self.bind(
                        obj,
                        &base_path(axis),
                        &at.ok_or_else(|| Error("\"at\" is three expressions".into()))?,
                        i,
                    )?;
                }
                Ok(obj)
            }
            "extrude" => {
                let base = self.build(reference(op, "base")?, i)?;
                let obj = self.add("Part::Extrusion", suffix);
                self.link(obj, "Base", &[base]);
                self.objs[obj].props.push(Prop {
                    name: "DirMode",
                    kind: "App::PropertyEnumeration",
                    xml: "<Integer value=\"0\"/>".into(),
                });
                self.vector(obj, "Dir", [0.0, 0.0, 1.0]);
                self.flag(obj, "Solid", true);
                self.bind(obj, "LengthFwd", &text(op, "length")?, i)?;
                if op.get("z").is_some_and(|z| *z != Json::Null) {
                    self.bind(obj, &base_path(2), &text(op, "z")?, i)?;
                }
                Ok(obj)
            }
            other => Err(Error(format!("{other:?} isn't written for FreeCAD yet"))),
        }
    }

    /// The sheet, laid out as `Primitive.make` writes it, and each name's
    /// expression over it.
    fn sheet(&mut self, values: &[(String, String)]) -> Result<Sheet, Error> {
        let prim = self.prim;
        let prefix = format!("{}_", self.name);
        let mut sheet = Sheet::new();
        // Formulas in the sheet name its aliases bare; objects, qualified.
        let mut bare: HashMap<String, String> = HashMap::new();
        let mut none =
            |_: usize, _: usize, _: bool| -> Result<String, Error> { Err(Error("an extent in the sheet".into())) };
        sheet.section(&format!("{}: {}", self.name, prim.title), "bold");
        if !prim.fixed.is_empty() {
            sheet.section("Fixed (read only)", "italic");
            for f in &prim.fixed {
                let alias = format!("{prefix}{}", f.name);
                let content = if f.expr.starts_with('\'') {
                    f.expr.clone()
                } else {
                    format!("={}", expand(&f.expr, &bare, &mut none)?)
                };
                sheet.row(&alias, &content, &f.note);
                bare.insert(f.name.clone(), alias);
            }
        }
        let given = |name: &str| values.iter().chain(&prim.values).find(|(k, _)| k == name).map(|(_, v)| v.clone());
        let mut group: Option<&str> = None;
        for p in &prim.params {
            if let Some(g) = p.group.as_deref()
                && Some(g) != group
            {
                group = Some(g);
                sheet.section(g, "italic");
            }
            let alias = format!("{prefix}{}", p.name);
            let content = given(&p.name).unwrap_or_else(|| p.default.clone());
            let content = match content.strip_prefix('=') {
                Some(f) => format!("={}", expand(f, &bare, &mut none)?),
                None => content,
            };
            sheet.row(&alias, &content, &p.note);
            bare.insert(p.name.clone(), alias);
        }
        for (name, alias) in &bare {
            self.env.insert(name.clone(), format!("{SHEET}.{alias}"));
        }
        for d in &prim.derived {
            let e = expand(&d.expr, &self.env, &mut none)?;
            self.env.insert(d.name.clone(), e);
        }
        Ok(sheet)
    }
}

/// A rotation as FreeCAD's axis and angle (deg).
fn axis_angle(rot: &M3) -> ([f64; 3], f64) {
    let [x, y, z, w] = quaternion(rot);
    let s = (1.0 - w * w).max(0.0).sqrt();
    let axis = if s < 1e-12 { [0.0, 0.0, 1.0] } else { [x / s, y / s, z / s] };
    (axis, (2.0 * w.clamp(-1.0, 1.0).acos()).to_degrees())
}

/// A sketch's whole placement as one expression. FreeCAD takes a sketch's
/// placement from its saved shape when it opens a file, and this file saves
/// none, so the `Placement` written is lost; an expression is applied on
/// every recompute.
fn hold_placement(o: &mut Obj) {
    if o.rotation == IDENTITY {
        return;
    }
    let base: Vec<String> = (0..3)
        .map(|a| match o.expr(&base_path(a)) {
            Some(e) => e.to_string(),
            None => format!("{:?}", o.base[a]),
        })
        .collect();
    let (axis, angle) = axis_angle(&o.rotation);
    for a in 0..3 {
        o.bind(&base_path(a), None);
    }
    let e = format!(
        "placement(vector({}; {}; {}); rotation(vector({:?}; {:?}; {:?}); {angle:?}))",
        base[0], base[1], base[2], axis[0], axis[1], axis[2]
    );
    o.bind(".Placement", Some(e));
}

fn placement(rot: &M3, base: [f64; 3]) -> String {
    let [x, y, z, w] = quaternion(rot);
    let angle = 2.0 * w.clamp(-1.0, 1.0).acos();
    let s = (1.0 - w * w).max(0.0).sqrt();
    let axis = if s < 1e-12 { [0.0, 0.0, 1.0] } else { [x / s, y / s, z / s] };
    format!(
        "<PropertyPlacement Px=\"{:.16}\" Py=\"{:.16}\" Pz=\"{:.16}\" Q0=\"{x:.16}\" Q1=\"{y:.16}\" Q2=\"{z:.16}\" Q3=\"{w:.16}\" A=\"{angle:.16}\" Ox=\"{:.16}\" Oy=\"{:.16}\" Oz=\"{:.16}\"/>",
        base[0], base[1], base[2], axis[0], axis[1], axis[2]
    )
}

fn property(out: &mut String, name: &str, kind: &str, xml: &str) {
    let _ = writeln!(
        out,
        "                <Property name=\"{name}\" type=\"{kind}\">\n                    {xml}\n                </Property>"
    );
}

/// The document's XML.
fn document(label: &str, sheet: &Sheet, objs: &[Obj]) -> String {
    let mut out = String::new();
    out.push_str("<?xml version='1.0' encoding='utf-8'?>\n");
    out.push_str("<!--\n FreeCAD Document, written by primlib: every object is recomputed when it is opened.\n-->\n");
    out.push_str("<Document SchemaVersion=\"4\" ProgramVersion=\"1.1\" FileVersion=\"1\">\n");
    out.push_str("    <Properties Count=\"1\" TransientCount=\"0\">\n");
    property(&mut out, "Label", "App::PropertyString", &format!("<String value=\"{}\"/>", esc(label)));
    out.push_str("    </Properties>\n");
    // What each object needs first: what it links to, and the sheet or
    // objects its expressions name (`Params.x`, `Obj.Shape.BoundBox.XMin`).
    let deps = |o: &Obj| -> Vec<String> {
        let mut d: Vec<String> = o.links.clone();
        for (_, e) in &o.exprs {
            for token in e.split(|c: char| !(is_word(c) || c == '.')) {
                if let Some((first, _)) = token.split_once('.')
                    && (first == SHEET || objs.iter().any(|x| x.name == first))
                {
                    d.push(first.to_string());
                }
            }
        }
        let mut seen = HashSet::new();
        d.retain(|n| seen.insert(n.clone()));
        d
    };
    let _ = writeln!(out, "    <Objects Count=\"{}\" Dependencies=\"1\">", objs.len() + 1);
    let _ = writeln!(out, "        <ObjectDeps Name=\"{SHEET}\" Count=\"0\"/>");
    for o in objs {
        let d = deps(o);
        let _ = writeln!(out, "        <ObjectDeps Name=\"{}\" Count=\"{}\">", o.name, d.len());
        for n in d {
            let _ = writeln!(out, "            <Dep Name=\"{n}\"/>");
        }
        out.push_str("        </ObjectDeps>\n");
    }
    let _ = writeln!(out, "        <Object type=\"Spreadsheet::Sheet\" name=\"{SHEET}\" id=\"1\" Touched=\"1\"/>");
    for (k, o) in objs.iter().enumerate() {
        let _ =
            writeln!(out, "        <Object type=\"{}\" name=\"{}\" id=\"{}\" Touched=\"1\"/>", o.kind, o.name, k + 2);
    }
    out.push_str("    </Objects>\n");
    let _ = writeln!(out, "    <ObjectData Count=\"{}\">", objs.len() + 1);
    let _ =
        writeln!(out, "        <Object name=\"{SHEET}\">\n            <Properties Count=\"3\" TransientCount=\"0\">");
    property(&mut out, "Label", "App::PropertyString", "<String value=\"Parameters\"/>");
    let mut cells = format!(
        "<Cells Count=\"{}\" xlink=\"1\">\n                        <XLinks count=\"0\">\n                        </XLinks>",
        sheet.cells.len()
    );
    for c in &sheet.cells {
        let _ =
            write!(cells, "\n                        <Cell address=\"{}\" content=\"{}\"", c.address, esc(&c.content));
        if let Some(s) = c.style {
            let _ = write!(cells, " style=\"{s}\"");
        }
        if let Some(a) = &c.alias {
            let _ = write!(cells, " alias=\"{}\"", esc(a));
        }
        cells.push_str(" />");
    }
    cells.push_str("\n                    </Cells>");
    property(&mut out, "cells", "Spreadsheet::PropertySheet", &cells);
    property(
        &mut out,
        "columnWidths",
        "Spreadsheet::PropertyColumnWidths",
        "<ColumnInfo Count=\"2\">\n                        <Column name=\"A\" width=\"170\" />\n                        <Column name=\"C\" width=\"300\" />\n                    </ColumnInfo>",
    );
    out.push_str("            </Properties>\n        </Object>\n");
    for o in objs {
        let mut props = String::new();
        let mut count = 4 + o.props.len();
        property(&mut props, "Label", "App::PropertyString", &format!("<String value=\"{}\"/>", esc(&o.name)));
        property(&mut props, "Visibility", "App::PropertyBool", &format!("<Bool value=\"{}\"/>", o.visible));
        property(&mut props, "Placement", "App::PropertyPlacement", &placement(&o.rotation, o.base));
        let mut engine = format!("<ExpressionEngine count=\"{}\">", o.exprs.len());
        for (p, e) in &o.exprs {
            let _ =
                write!(engine, "\n                        <Expression path=\"{}\" expression=\"{}\"/>", esc(p), esc(e));
        }
        engine.push_str("\n                    </ExpressionEngine>");
        property(&mut props, "ExpressionEngine", "App::PropertyExpressionEngine", &engine);
        for p in &o.props {
            property(&mut props, p.name, p.kind, &p.xml);
        }
        if let Some(draft) = &o.draft {
            count += draft.matches("<Property ").count();
            props.push_str(draft);
        }
        if let Some(key) = &o.primitive {
            count += 1;
            let _ = writeln!(
                props,
                "                <Property name=\"PrimlibPrimitive\" type=\"App::PropertyString\" group=\"Primlib\" doc=\"primlib primitive this solid was built from\" attr=\"0\" ro=\"0\" hide=\"0\">\n                    <String value=\"{}\"/>\n                </Property>",
                esc(key)
            );
        }
        let _ = writeln!(
            out,
            "        <Object name=\"{}\">\n            <Properties Count=\"{count}\" TransientCount=\"0\">\n{props}            </Properties>\n        </Object>",
            o.name
        );
    }
    out.push_str("    </ObjectData>\n</Document>\n");
    out
}

/// The view's XML: each object shown or hidden. Without it, FreeCAD's GUI
/// hides every object it opens.
fn gui_document(objs: &[Obj]) -> String {
    let mut out = String::from("<?xml version='1.0' encoding='utf-8'?>\n<Document SchemaVersion=\"1\">\n");
    let _ = writeln!(out, "    <ViewProviderData Count=\"{}\">", objs.len() + 1);
    let shown = std::iter::once((SHEET, true)).chain(objs.iter().map(|o| (o.name.as_str(), o.visible)));
    for (name, visible) in shown {
        let _ = writeln!(
            out,
            "        <ViewProvider name=\"{name}\">\n            <Properties Count=\"1\" TransientCount=\"0\">\n                <Property name=\"Visibility\" type=\"App::PropertyBool\">\n                    <Bool value=\"{visible}\"/>\n                </Property>\n            </Properties>\n        </ViewProvider>"
        );
    }
    out.push_str("    </ViewProviderData>\n</Document>\n");
    out
}

/// The primitive's name in a document, as the toolbar's: its key in
/// capitals (`rotary_latch` → `RotaryLatch`).
pub fn default_name(key: &str) -> String {
    key.split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
        })
        .collect()
}

/// The `.FCStd` of `prim` at `values` (each param's cell holds its given
/// value, else the file's, else its default), its objects named after
/// `name`. An error if a check fails, as `Primitive.make` refuses.
pub fn write(prim: &Prim, values: &[(String, String)], name: &str) -> Result<Vec<u8>, Error> {
    if name.is_empty() || !name.chars().all(is_word) || name.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(Error(format!("{name:?}: a name is letters, digits and _")));
    }
    let env = prim.names(values)?;
    let failed = prim.failed_checks(&env)?;
    if !failed.is_empty() {
        return Err(Error(format!("{}: {}", prim.primitive, failed.join("; "))));
    }
    let ops = prim.ops.iter().filter_map(|op| Some((op.get("id")?.as_index()?, op))).collect();
    let mut w = Writer {
        prim,
        name: name.to_string(),
        ops,
        env: HashMap::new(),
        values: env,
        objs: vec![],
        taken: HashSet::from([SHEET.to_string()]),
        made: HashMap::new(),
        files: vec![],
    };
    let sheet = w.sheet(values)?;
    let result = w.build(prim.result, None)?;
    for o in w.objs.iter_mut().filter(|o| o.kind == "Sketcher::SketchObject") {
        hold_placement(o);
    }
    w.objs[result].visible = true;
    w.objs[result].primitive = Some(prim.primitive.clone());
    let xml = document(name, &sheet, &w.objs);
    let gui = gui_document(&w.objs);
    let mut files: Vec<(&str, &[u8])> = vec![("Document.xml", xml.as_bytes()), ("GuiDocument.xml", gui.as_bytes())];
    files.extend(w.files.iter().map(|(n, b)| (n.as_str(), b.as_slice())));
    Ok(zip::stored(&files))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: usize, _: usize, _: bool) -> Result<String, Error> {
        Ok("E".into())
    }

    #[test]
    fn expands_as_python() {
        let env: HashMap<String, String> =
            [("a", "Params.P_a"), ("c", "a > 0 ? 1 : 2"), ("mm", "no")].map(|(k, v)| (k.into(), v.into())).into();
        let out = expand("a + 2*a - b.a + sin(a) + c + 2mm + <<a>> + xmin(@3)", &env, &mut none).unwrap();
        assert_eq!(out, "(Params.P_a) + 2*(Params.P_a) - b.a + sin((Params.P_a)) + +(a > 0 ? 1 : 2) + 2mm + <<a>> + E");
    }

    /// The written `Document.xml` of the test file at `values`.
    fn written(values: &[(&str, &str)]) -> Result<String, Error> {
        document_of(include_str!("../tests/data/fcstd_ops.prim"), values)
    }

    fn document_of(text: &str, values: &[(&str, &str)]) -> Result<String, Error> {
        let prim = Prim::parse(text)?;
        let values: Vec<(String, String)> = values.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        let bytes = write(&prim, &values, "Ops")?;
        // Stored, so the document is there as it is, after its local header.
        let at = bytes.windows(12).position(|w| w == b"Document.xml").expect("Document.xml") + 12;
        let end = bytes.windows(11).position(|w| w == b"</Document>").expect("its end") + 11;
        Ok(String::from_utf8(bytes[at..end].to_vec()).expect("text"))
    }

    #[test]
    fn writes_every_operation() {
        let xml = written(&[]).unwrap();
        // The sheet as `make` lays it out: title, fixed, params under their groups.
        for cell in [
            r#"<Cell address="A2" content="&apos;Ops: Every operation the FreeCAD writer takes" style="bold""#,
            r#"<Cell address="A4" content="&apos;Fixed (read only)" style="italic""#,
            r#"<Cell address="B5" content="=2" alias="Ops_wall""#,
            r#"<Cell address="B6" content="20" alias="Ops_size""#,
            r#"<Cell address="A8" content="&apos;Rounds" style="italic""#,
            r#"<Cell address="B9" content="=(Ops_size) / 4" alias="Ops_r""#,
        ] {
            assert!(xml.contains(cell), "{cell}");
        }
        // A size is an expression over the sheet, derived names written out.
        assert!(xml.contains(
            r#"<Expression path="Length" expression="(((Params.Ops_size) / 2)) - (-((Params.Ops_size) / 2))"/>"#
        ));
        // The choice and the series fixed by the values; an extent names its object.
        assert!(xml.contains(r#"name="Ops_big_box""#) && !xml.contains(r#"name="Ops_small_ball""#));
        assert!(xml.contains(r#"name="Ops_ring_box002""#) && !xml.contains(r#"name="Ops_ring_box003""#));
        assert!(xml.contains("Ops_body.Shape.BoundBox.XMax + 1"));
        // Only the part is shown, and it says what it is.
        assert_eq!(xml.matches(r#"<Bool value="true"/>"#).count() - xml.matches(r#""Refine""#).count(), 1);
        assert!(xml.contains("<String value=\"fcstd_ops\"/>"));
    }

    #[test]
    fn written_at_values() {
        let xml = written(&[("big", "0"), ("n", "1")]).unwrap();
        assert!(xml.contains(r#"name="Ops_small_ball""#) && !xml.contains(r#"name="Ops_big_box""#));
        assert!(xml.contains(r#"name="Ops_ring_box""#) && !xml.contains(r#"name="Ops_rings""#));
        assert!(xml.contains(r#"content="0" alias="Ops_big""#));
        let err = written(&[("r", "11")]).unwrap_err();
        assert!(err.0.contains("r is too big for size"), "{err}");
    }

    #[test]
    fn writes_sketches() {
        let text = include_str!("../tests/data/fcstd_sketches.prim");
        let xml = document_of(text, &[]).unwrap();
        // Pinned vertices, bound rounds; a round of 0 is a sharp corner.
        assert!(xml.contains(r#"<Expression path=".Constraints.a1" expression="(Params.Ops_w)"/>"#));
        assert!(xml.contains(r#"<Expression path=".Constraints.fillet1" expression="(Params.Ops_rr)"/>"#));
        let flat = &xml[xml.find(r#"<Object name="Ops_flat_sketch">"#).unwrap()..];
        let flat = &flat[..flat.find("</Object>").unwrap()];
        assert!(flat.contains("fillet1") && !flat.contains("fillet3"));
        // A sketch out of the xy plane holds its placement by an expression.
        assert!(xml.contains(r#"expression="placement(vector(0.0; 0.0; 0.0); rotation(vector(1.0; 0.0; 0.0); 90"#));
        assert!(xml.contains(r#"expression="placement(vector(20; 0.0; 0.0); rotation("#));
        // Vertices that meet are refused, as the Python refuses them.
        let err = document_of(text, &[("w", "0")]).unwrap_err();
        assert!(err.0.contains("rounds don't fit"), "{err}");
        let err = document_of(&text.replace(r#"["w", "w / 2"]"#, r#"["w", "0"]"#), &[]).unwrap_err();
        assert!(err.0.contains("profile vertices 1 and 2 coincide"), "{err}");
    }

    #[test]
    fn writes_draft_objects() {
        let prim = Prim::parse(include_str!("../tests/data/fcstd_draft.prim")).unwrap();
        let bytes = write(&prim, &[], "Ops").unwrap();
        let has = |s: &str| bytes.windows(s.len()).any(|w| w == s.as_bytes());
        // Every Draft property, the array's base linked, each array its own
        // placement list and an empty shape.
        assert!(has(r#"<Object type="Part::FeaturePython" name="Ops_pegs" id="#));
        assert!(has(r#"<Link value="Ops_peg"/>"#) && has(r#"module="draftobjects.array" class="Array""#));
        assert!(has(r#"<PlacementList file="PlacementList"/>"#) && has(r#"<PlacementList file="PlacementList2"/>"#));
        assert!(has("Ops_pegs.Shape.brp") && has("CASCADE Topology V1"));
        assert!(has(r#"<Expression path=".IntervalY.y" expression="-6"/>"#));
        assert!(has(r#"<Expression path="NumberPolar" expression="(Params.Ops_spokes)"/>"#));
        assert!(has(r#"<Object type="Part::Part2DObjectPython" name="Ops_label" id="#));
        assert!(has(r#"<Expression path="FontFile" expression="(Params.Ops_font)"/>"#));
        assert!(!has("{BASE}") && !has("{PLIST}"));
    }

    #[test]
    fn rotations() {
        for n in [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.6, 0.0, 0.8]] {
            let z = apply(&z_onto(n), [0.0, 0.0, 1.0]);
            assert!((0..3).all(|k| (z[k] - n[k]).abs() < 1e-12), "{n:?} → {z:?}");
        }
        let q = quaternion(&about([1.0, 0.0, 0.0], 90.0));
        assert!((q[0] - 0.5f64.sqrt()).abs() < 1e-12 && (q[3] - 0.5f64.sqrt()).abs() < 1e-12);
        assert_eq!(default_name("rotary_latch"), "RotaryLatch");
    }
}
