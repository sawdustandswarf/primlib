//! A path's page (`make_docs.render_path`): the outline dimensioned, its
//! offsets, its option, its points, derived values and checks. The outline
//! is built three ways, 1 thick along x: the tongue, its slot at a clearance
//! g, and a lead-in at -e; each is measured on its section against the
//! parameters, and the page isn't written if they disagree.

use std::collections::BTreeMap;

use primlib_prim::expr::Env;
use primlib_prim::mesh::watertight_faces;
use primlib_prim::paths::dovetail;
use primlib_prim::primitive::{Declared, Path, Primitive, module_doc};
use primlib_prim::record::{Builder, Node, record};
use primlib_prim::{Check, Error, Named, Param, Prim, dumps, primitives};

use crate::docs::{check_expr, esc, eval, num, page, prose, table};
use crate::draw::{Curve, Indexed, P2, axes, curves, slice, view_edges};
use crate::figures::{Dim, Loops, Sheet, VIEWS, ViewLines, loops_svg, views_svg};

/// The slot's clearance and the lead-in drawn on the page.
const SLOT_G: &str = "0.2";
const LEAD_E: &str = "0.5";

/// A primitive drawing the path three ways (`make_docs.path_probe`).
struct Probe {
    title: &'static str,
    declared: Declared,
    groove: bool,
}

impl Primitive for Probe {
    fn key(&self) -> &'static str {
        "path_probe"
    }
    fn title(&self) -> &'static str {
        self.title
    }
    fn params(&self) -> Vec<Param> {
        let mut p = self.declared.params.clone();
        p.push(primlib_prim::primitive::param("slot_g", SLOT_G, "the slot's offset"));
        p.push(primlib_prim::primitive::param("lead_e", LEAD_E, "the lead-in's offset"));
        p
    }
    fn derived(&self) -> Vec<Named> {
        self.declared.derived.clone()
    }
    fn checks(&self) -> Vec<Check> {
        self.declared.checks.clone()
    }
    fn build(&self, b: &mut Builder) -> Result<Node, Error> {
        let span = ("0", "1");
        let g = self.groove;
        let tongue = b.prism("tongue", &dovetail::points("0", None, "0", g), "yz", span);
        let lead = b.prism("lead", &dovetail::points("-lead_e", Some("0"), "0", g), "yz", span);
        let slot = b.prism("slot", &dovetail::points("slot_g", None, "0", g), "yz", span);
        Ok(b.compound("", &[tongue, lead, slot]))
    }
}

/// The probe built: its names, and the tongue, lead-in and slot as meshes.
struct Built {
    env: Env,
    tongue: Indexed,
    lead: Indexed,
    slot: Indexed,
}

fn build(path: &Path, groove: bool) -> Result<Built, Error> {
    let on: &[&str] = if groove { &["groove"] } else { &[] };
    let probe = Probe { title: path.title, declared: path.declare(on)?, groove };
    let prim = Prim::parse(&dumps(&record(&probe)?)?)?;
    let env = prim.names(&[])?;
    let mut pieces = BTreeMap::new();
    for p in prim.build(&env)? {
        pieces.insert(p.name.clone().unwrap_or_default(), Indexed::new(&watertight_faces(&p.solid)));
    }
    let mut take = |n: &str| pieces.remove(n).ok_or_else(|| Error(format!("the probe has no {n}")));
    Ok(Built { tongue: take("tongue")?, lead: take("lead")?, slot: take("slot")?, env })
}

/// A probe's (u, v) section, halfway through its thickness.
fn section(m: &Indexed) -> Vec<Vec<P2>> {
    slice(m, 0, 0.5).into_iter().map(|l| l.iter().map(|v| [v.y, v.z]).collect()).collect()
}

/// The section as lines and arcs.
fn outline(m: &Indexed) -> Vec<Curve> {
    section(m).iter().flat_map(|l| curves(l)).collect()
}

/// A curve's points where an extent can be: its ends, an arc's quarter
/// points on it, and where it crosses v = 0.
fn extreme_points(c: &Curve) -> Vec<P2> {
    let (a, b) = c.ends();
    let mut out = vec![a, b];
    match *c {
        Curve::Line(p, q) => {
            if (p[1] < 0.0) != (q[1] < 0.0) {
                let t = p[1] / (p[1] - q[1]);
                out.push([p[0] + (q[0] - p[0]) * t, 0.0]);
            }
        }
        Curve::Arc { c: o, r, .. } => {
            let mut ts: Vec<f64> = (0..4).map(|k| k as f64 * std::f64::consts::FRAC_PI_2).collect();
            if r > (o[1]).abs() {
                let s = (-o[1] / r).asin();
                ts.extend([s, std::f64::consts::PI - s]);
            }
            for t in ts {
                let p = [o[0] + r * t.cos(), o[1] + r * t.sin()];
                if dist(c.nearest(p), p) < 1e-9 {
                    out.push(p);
                }
            }
        }
    }
    out
}

fn dist(a: P2, b: P2) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// Points along each curve, as FreeCAD's discretizing at 0.002 places them:
/// a line's ends, an arc's every few degrees.
fn boundary_points(cs: &[Curve]) -> Vec<P2> {
    let mut out = vec![];
    for c in cs {
        match *c {
            Curve::Line(a, _) => out.push(a),
            Curve::Arc { c: o, r, start, sweep } => {
                let step = 2.0 * (1.0 - 0.002 / r).max(-1.0).acos();
                let n = (sweep.abs() / step).ceil().max(1.0) as usize;
                out.extend((0..n).map(|k| {
                    let t = start + sweep * k as f64 / n as f64;
                    [o[0] + r * t.cos(), o[1] + r * t.sin()]
                }));
            }
        }
    }
    out
}

fn distance_to(p: P2, cs: &[Curve]) -> f64 {
    cs.iter().map(|c| dist(p, c.nearest(p))).fold(f64::INFINITY, f64::min)
}

/// What the probe measures (`make_docs._measure`): Err, naming each
/// difference, if it disagrees with its parameters.
struct Measured {
    width: f64,
    depth: f64,
    base_width: f64,
    base_height: f64,
    radii: Vec<f64>,
    gap: (f64, f64),
    lead: (f64, f64),
}

fn measure(b: &Built, groove: bool) -> Result<Measured, Error> {
    let ev = |e: &str| eval(e, &b.env);
    let tongue = outline(&b.tongue);
    let pts: Vec<P2> = tongue.iter().flat_map(extreme_points).collect();
    let span = |ps: &[&P2], i: usize| {
        let lo = ps.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min);
        let hi = ps.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max);
        (lo, hi)
    };
    let below: Vec<&P2> = pts.iter().filter(|p| p[1] <= 1e-9).collect();
    let above: Vec<&P2> = pts.iter().filter(|p| p[1] >= -1e-9).collect();
    let (w0, w1) = span(&below, 0);
    let (b0, b1) = span(&above, 0);
    let mut radii: Vec<f64> = tongue
        .iter()
        .filter_map(|c| if let Curve::Arc { r, .. } = c { Some((r * 1e6).round() / 1e6) } else { None })
        .collect();
    radii.sort_by(f64::total_cmp);
    radii.dedup();
    let slot = outline(&b.slot);
    let gaps: Vec<f64> = boundary_points(&tongue).into_iter().map(|p| distance_to(p, &slot)).collect();
    let leads: Vec<f64> = boundary_points(&outline(&b.lead))
        .into_iter()
        .filter(|p| p[1] < -1.0)
        .map(|p| distance_to(p, &tongue))
        .collect();
    let range = |xs: &[f64], want: f64| {
        let lo = xs.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let share = xs.iter().filter(|x| (*x - want).abs() < 1e-5).count() as f64 / xs.len() as f64;
        (lo, hi, share)
    };
    let (g, e) = (ev("slot_g")?, ev("lead_e")?);
    let m = Measured {
        width: w1 - w0,
        depth: -span(&below, 1).0,
        base_width: b1 - b0,
        base_height: span(&above, 1).1,
        radii,
        gap: (0.0, 0.0),
        lead: (0.0, 0.0),
    };
    let mut wrong = vec![];
    for (n, v) in [("width", m.width), ("depth", m.depth), ("base_width", m.base_width), ("base_height", m.base_height)]
    {
        if (v - ev(n)?).abs() > 1e-5 {
            wrong.push(format!("{n} measures {v:.6}, not {}", ev(n)?));
        }
    }
    for n in ["tip_radius", "root_radius"] {
        let want = ev(n)?;
        if want > 0.0 && !m.radii.iter().any(|r| (r - want).abs() < 1e-5) {
            wrong.push(format!("no round of {n} {want}"));
        }
    }
    let (lo, hi, share) = range(&gaps, g);
    if (lo - g).abs() > 1e-5 || share < if groove { 0.9 } else { 0.999 } || (!groove && (hi - g).abs() > 1e-5) {
        wrong.push(format!("the slot is {lo:.6} to {hi:.6} off the tongue, not {g}"));
    }
    let (llo, lhi, lshare) = range(&leads, e);
    if (llo - e).abs() > 1e-5 || lshare < 0.9 {
        wrong.push(format!("the lead-in is {llo:.6} to {lhi:.6} inside the tongue, not {e}"));
    }
    if !wrong.is_empty() {
        return Err(Error(format!("the dovetail's solids disagree with it: {}", wrong.join("; "))));
    }
    Ok(Measured { gap: (lo, hi), lead: (llo, lhi), ..m })
}

/// A dimension: kind, from, to (an angle's two), where, label; points as
/// expressions.
type DimSpec<'a> = (&'a str, [&'a str; 3], &'a [[&'a str; 3]], f64, &'a str);

/// The side view of `m` (its section), dimensioned with `dims` ((kind, p1, p2s, at,
/// label), points as expressions in `env`).
fn front(m: &Indexed, dims: &[DimSpec], env: &Env) -> Result<String, Error> {
    let (name, u, v, _) = VIEWS[2];
    let mut views: BTreeMap<&str, ViewLines> = BTreeMap::new();
    views.insert(name, view_edges(std::slice::from_ref(m), axes(u, v)));
    let pt = |q: &[&str; 3]| -> Result<[f64; 3], Error> { Ok([eval(q[0], env)?, eval(q[1], env)?, eval(q[2], env)?]) };
    let mut out: Vec<Dim> = vec![];
    for (kind, p1, p2, at, label) in dims {
        let p2 = p2.iter().map(pt).collect::<Result<Vec<_>, Error>>()?;
        out.push(("side".into(), kind.to_string(), pt(p1)?, p2, *at, label.to_string()));
    }
    Ok(views_svg(
        &views,
        &out,
        &[],
        &Sheet { letters: None, title: "", key: "", origin: None, shade: &[] },
        620.0,
        420.0,
    ))
}

fn param_rows(ps: &[Param]) -> Vec<Vec<String>> {
    ps.iter()
        .map(|p| {
            vec![format!("<code>{}</code>", esc(&p.name)), format!("<code>{}</code>", esc(&p.default)), esc(&p.note)]
        })
        .collect()
}

/// The primitives whose source draws the path.
fn users(path: &Path) -> Vec<&'static str> {
    let mark = format!("paths::{}", path.key);
    primitives::available().into_iter().filter(|p| p.source().contains(&mark)).map(|p| p.key()).collect()
}

/// The path's page.
pub fn render(path: &Path) -> Result<String, Error> {
    let key = path.key;
    let has_groove = path.options.iter().any(|o| o.name == "groove");
    let plain = build(path, false)?;
    let m = measure(&plain, false)?;
    let grooved = if has_groove { Some(build(path, true)?) } else { None };
    let gm = grooved.as_ref().map(|g| measure(g, true)).transpose()?;
    let every: Vec<&str> = path.options.iter().map(|o| o.name).collect();
    let d = path.declare(&every)?;
    let ev = |e: &str| eval(e, &plain.env);

    let users = users(path);
    let status = if users.is_empty() {
        "Designed: no primitive draws it yet. <code>tests/test_path.py</code> holds it, base included, to the outlines <code>rail15</code>, <code>topeak_rail</code> and their housings draw today, number for number, with lead-ins, offsets and clearances.".to_string()
    } else {
        format!("Used by {}.", users.iter().map(|u| format!("<code>{u}</code>")).collect::<Vec<_>>().join(", "))
    };
    let mut body = vec![
        format!("<h1>{} path</h1>", esc(path.title)),
        format!(
            "<p class=\"sub\"><code>prim/src/paths/{key}.rs</code> · <a href=\"../../index.html\">all primitives and paths</a></p>"
        ),
        module_doc(path.source).iter().map(|p| format!("<p>{}</p>", prose(p))).collect(),
        format!("<p><strong>Status:</strong> {status}</p>"),
        "<h2>Parameters</h2><p>A primitive takes these into its own names: as its parameters, or as fixed parameters where they define the part. The profile's defaults are the 15 mm rail's.</p>".into(),
        table(&["name", "default", "note"], &param_rows(&path.params), &[]),
    ];
    for opt in &path.options {
        body.push(format!("<h3>Option <code>{}</code></h3>", esc(opt.name)));
        body.push(table(&["name", "default", "note"], &param_rows(&opt.adds.params), &[]));
    }

    // The outline, dimensioned: a front view of the tongue, 1 thick.
    let dims: [DimSpec; 7] = [
        ("u", ["0", "-width / 2", "tip_radius - depth"], &[["0", "width / 2", "tip_radius - depth"]], 1.0, "width"),
        ("v", ["0", "-root_hw", "-depth"], &[["0", "-root_hw", "0"]], 1.0, "depth"),
        ("angle", ["0", "-tip_hw", "-depth"], &[["0", "3 - tip_hw", "-depth"], ["0", "-root_hw", "0"]], 1.5, "angle"),
        (
            "a",
            ["0", "width / 2 - tip_radius", "tip_radius - depth"],
            &[["0", "width / 2", "tip_radius - depth"]],
            0.0,
            "tip_radius",
        ),
        (
            "a",
            ["0", "root_hw + t_root", "-root_radius"],
            &[["0", "root_hw + t_root - root_radius", "-root_radius"]],
            0.0,
            "root_radius",
        ),
        ("u", ["0", "-base_width / 2", "base_height"], &[["0", "base_width / 2", "base_height"]], -1.0, "base_width"),
        ("v", ["0", "base_width / 2", "0"], &[["0", "base_width / 2", "base_height"]], -1.0, "base_height"),
    ];
    body.push("<h2>Outline</h2>".into());
    body.push(format!(
        "<figure>{}<figcaption>The outline at the defaults, seen along its normal: u across, v up, the root line at v = 0, the base above it. Dimensions in mm.</figcaption></figure>",
        front(&plain.tongue, &dims, &plain.env)?
    ));
    let radii: Vec<String> = m.radii.iter().map(|r| num(*r)).collect();
    body.push(table(
        &["measured on the solid", "value", "parameter"],
        &[
            vec![
                "width, between vertical tangents to the tip rounds".into(),
                num(m.width),
                format!("<code>width</code> {}", num(ev("width")?)),
            ],
            vec![
                "depth, root line to tip face".into(),
                num(m.depth),
                format!("<code>depth</code> {}", num(ev("depth")?)),
            ],
            vec![
                "rounds".into(),
                radii.join(", "),
                format!(
                    "<code>tip_radius</code> {}, <code>root_radius</code> {}",
                    num(ev("tip_radius")?),
                    num(ev("root_radius")?)
                ),
            ],
            vec!["base width".into(), num(m.base_width), format!("<code>base_width</code> {}", num(ev("base_width")?))],
            vec![
                "base height, up from the root line".into(),
                num(m.base_height),
                format!("<code>base_height</code> {}", num(ev("base_height")?)),
            ],
        ],
        &[1],
    ));

    // Offsets: the tongue, its slot at g, its lead-in at -e.
    let (t, lead, slot) = (section(&plain.tongue), section(&plain.lead), section(&plain.slot));
    let layers: [Loops; 3] = [
        (&slot, "transparent", "var(--mate-edge)", false),
        (&t, "transparent", "var(--edge)", false),
        (&lead, "transparent", "var(--axis)", true),
    ];
    let v_t = -ev("depth")?;
    let window =
        [ev("root_hw")? - 1.6, ev("base_width / 2 + slot_g")? + 0.5, v_t - 0.7, ev("base_height + slot_g")? + 0.4];
    body.push(format!(
        "<h2>Offsets</h2><p>Each mate is the same outline offset: <code>points(grow, face)</code>. Drawn here: the tongue (blue, <code>grow</code> 0); its slot (orange), the tongue grown by a clearance g = {} normal to every face, base and all (<code>grow</code> = <code>face</code> = g); and a lead-in (red, dashed), the dovetail shrunk by e = {} with its base kept (<code>grow</code> = -e, <code>face</code> 0).</p>",
        num(ev("slot_g")?),
        num(ev("lead_e")?)
    ));
    let lip = ev("root_radius - slot_g")?;
    body.push(format!(
        "<figure>{}<figcaption>The three outlines, whole.</figcaption></figure><p></p><figure>{}<figcaption>The right side, larger: the slot's tip round is concentric with the tongue's, <code>tip_radius</code> + g; its root corner is <code>root_radius</code> - g, {}; its base is g further out and up.</figcaption></figure>",
        loops_svg(&layers, None, 640.0),
        loops_svg(&layers, Some(window), 420.0),
        if lip <= 1e-9 { "here 0, so sharp".to_string() } else { num(lip) }
    ));
    body.push(table(
        &["measured on the solids", "value", "should be"],
        &[
            vec![
                "gap, tongue to slot, at every point of the tongue".into(),
                format!("{} to {}", num(m.gap.0), num(m.gap.1)),
                format!("g = {}", num(ev("slot_g")?)),
            ],
            vec![
                "lead-in inside the tongue, flanks and tip face".into(),
                format!("{} to {}", num(m.lead.0), num(m.lead.1)),
                format!("e = {}", num(ev("lead_e")?)),
            ],
        ],
        &[1],
    ));

    if let (Some(gb), Some(gm)) = (&grooved, &gm) {
        let top_u = "groove_width / 2 - groove_depth / tan(groove_angle)";
        let gdims: [DimSpec; 3] = [
            ("u", ["0", "-groove_width / 2", "-depth"], &[["0", "groove_width / 2", "-depth"]], 1.0, "groove_width"),
            ("v", ["0", "groove_width / 2", "-depth"], &[["0", top_u, "-depth + groove_depth"]], -1.0, "groove_depth"),
            (
                "angle",
                ["0", "groove_width / 2", "-depth"],
                &[["0", "groove_width / 2 - 2", "-depth"], ["0", top_u, "-depth + groove_depth"]],
                1.0,
                "groove_angle",
            ),
        ];
        body.push("<h2>Option <code>groove</code></h2>".into());
        body.push(format!(
            "<figure>{}<figcaption>With a centre groove in the tip face, at the defaults. Dimensions in mm.</figcaption></figure>",
            front(&gb.tongue, &gdims, &gb.env)?
        ));
        let (gt, glead, gslot) = (section(&gb.tongue), section(&gb.lead), section(&gb.slot));
        let gl: [Loops; 3] = [
            (&gslot, "transparent", "var(--mate-edge)", false),
            (&gt, "transparent", "var(--edge)", false),
            (&glead, "transparent", "var(--axis)", true),
        ];
        let gw = eval("groove_width / 2", &gb.env)?;
        let gwin = [-gw - 1.5, gw + 1.5, v_t - 0.8, v_t + eval("groove_depth", &gb.env)? + 0.6];
        body.push(format!(
            "<p></p><figure>{}<figcaption>The groove offset with the rest: the slot's guide is the groove shrunk by g; measured {} to {} from the tongue (its sharp corners stand further off at a few points, never nearer).</figcaption></figure>",
            loops_svg(&gl, Some(gwin), 640.0),
            num(gm.gap.0),
            num(gm.gap.1)
        ));
    }

    body.push("<h2>The points</h2><p><code>points(grow=g, face=f, widen=w, groove=True)</code>, the closed outline from the left root corner anticlockwise. A round of 0 or less is a sharp corner. <code>face</code> left out is <code>grow</code>; <code>widen</code> is a printer's width offset, half each side, and leaves the groove alone.</p>".into());
    let mut labels = vec!["left root", "left tip"];
    if has_groove {
        labels.extend(["groove, left foot", "groove, left top", "groove, right top", "groove, right foot"]);
    }
    labels.extend([
        "right tip",
        "right root",
        "base, right foot",
        "base, right top",
        "base, left top",
        "base, left foot",
    ]);
    let pts = dovetail::points("g", Some("f"), "w", has_groove);
    let rows: Vec<Vec<String>> = labels
        .iter()
        .zip(&pts)
        .enumerate()
        .map(|(i, (lab, p))| {
            vec![
                i.to_string(),
                esc(lab),
                format!("<code>{}</code>", esc(&p[0])),
                format!("<code>{}</code>", esc(&p[1])),
                p.get(2).map_or("sharp".into(), |r| format!("<code>{}</code>", esc(r))),
            ]
        })
        .collect();
    body.push(table(&["", "point", "u", "v", "round"], &rows, &[]));
    body.push("<h2>Derived values</h2><p>Worked in from the width; values at the defaults.</p>".into());
    let all_env = grooved.as_ref().map_or(&plain.env, |g| &g.env);
    let rows: Vec<Vec<String>> = d
        .derived
        .iter()
        .map(|n| {
            Ok(vec![
                format!("<code>{}</code>", esc(&n.name)),
                format!("<code>{}</code>", esc(&n.expr)),
                num(eval(&n.name, all_env)?),
                esc(&n.note),
            ])
        })
        .collect::<Result<_, Error>>()?;
    body.push(table(&["name", "expression", "value", "note"], &rows, &[2]));
    body.push("<h2>Valid range</h2><p>A primitive drawing the path takes these checks into its own (an option's only with it on). Its offsets have limits of their own: a lead-in e must be less than <code>tip_radius</code>, and a slot's root round goes sharp once g reaches <code>root_radius</code>.</p>".into());
    let rows: Vec<Vec<String>> = d.checks.iter().map(|c| vec![check_expr(&c.expr), esc(&c.message)]).collect();
    body.push(table(&["must be > 0", "otherwise"], &rows, &[]));
    body.push("<h2>Use</h2>".into());
    body.push(format!(
        "<pre><code>use crate::paths::{key};
use crate::primitive::Primitive;
use crate::record::{{Builder, Node}};

// declare(&[]), or declare(&[\"groove\"]): params, derived and checks
let d = {key}::path().declare(&[])?;

impl Primitive for Rail {{
    // params: d.params and its own (or fixed, to hold them); derived, checks: likewise
    fn build(&self, b: &mut Builder) -&gt; Result&lt;Node, Error&gt; {{
        let pts = {key}::points(\"0\", None, \"0\", false);   // the tongue and its base
        // its slot: {key}::points(\"clearance\", None, \"0\", false)
        // lead-in sections: {key}::points(\"-end_taper\", Some(\"0\"), \"0\", false)
        Ok(b.prism(\"\", &amp;pts, \"yz\", (\"0\", \"length\")))
    }}
}}</code></pre>"
    ));
    body.push("<p>A path makes no object of its own: the primitive's prism, loft or revolve sketch holds its points, bound to the sheet as any other.</p>".into());
    Ok(page(&format!("{} path — primlib", path.title), &body.concat()))
}
