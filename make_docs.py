"""Regenerate the HTML page of every primitive, plus index.html.

    tools/run.sh make_docs.py            # every page
    tools/run.sh make_docs.py box pin    # only these pages (and index.html)

Each primlib/primitives/<key>.py gets primlib/primitives/<key>.html rendered
from the class declarations (docstring, params, derived, checks, walls),
with the section drawing and every number evaluated at the defaults --
so the page cannot drift from the code. Do not edit the HTML by hand.
"""

import html
import inspect
import itertools
import json
import math
import os
import re
import sys

ROOT = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, ROOT)

import FreeCAD as App  # noqa: E402
import Part  # noqa: E402

from primlib import available  # noqa: E402
from primlib.core import Revolved, expand, parameter_sheet, value, value_str  # noqa: E402
from primlib.prim import export as prim_export  # noqa: E402

sys.path.insert(0, os.path.join(ROOT, "tools"))
import signoff  # noqa: E402

CSS = """
:root { --bg:#fff; --fg:#1d1d1f; --muted:#6e6e73; --line:#d2d2d7;
        --panel:#f5f5f7; --solid:#9fb8d8; --edge:#2b5d9b; --axis:#c0392b;
        --mate:#f0c48f; --mate-edge:#b35f12; }
@media (prefers-color-scheme: dark) {
  :root { --bg:#161618; --fg:#ececf0; --muted:#9a9aa2; --line:#3a3a40;
          --panel:#202024; --solid:#2f4a6e; --edge:#8db4e8; --axis:#e57368;
          --mate:#7a4f22; --mate-edge:#f0b071; } }
body { background:var(--bg); color:var(--fg); margin:0;
       font:15px/1.55 system-ui, sans-serif; }
main { max-width:860px; margin:0 auto; padding:32px 16px 64px; }
h1 { font-size:1.7rem; margin:0 0 4px; } h2 { font-size:1.15rem; margin:36px 0 8px; }
.sub { color:var(--muted); margin:0 0 24px; }
p { margin:0 0 12px; } code { font:0.9em ui-monospace, monospace; }
pre { background:var(--panel); padding:12px 14px; border-radius:6px; overflow-x:auto; }
.wrap { overflow-x:auto; }
table { border-collapse:collapse; width:100%; font-size:0.92rem; }
th, td { text-align:left; padding:6px 10px; border-bottom:1px solid var(--line);
         vertical-align:top; }
th { color:var(--muted); font-weight:600; }
td.num, td code { font-variant-numeric:tabular-nums; white-space:pre-wrap; }
figure { margin:0; background:var(--panel); border-radius:6px; padding:16px; }
figcaption { color:var(--muted); font-size:0.88rem; margin-top:8px; }
.row { display:flex; flex-wrap:wrap; gap:12px; }
.row figure { flex:1 1 200px; }
svg { display:block; max-width:100%; height:auto; margin:0 auto; }
a { color:var(--edge); }
"""


def esc(text):
    return html.escape(str(text))


def num(v):
    s = f"{v:.3f}".rstrip("0").rstrip(".")
    return "0" if s in ("", "-0") else s


def prose(text):
    """One docstring paragraph as HTML, `name` spans set as code,
    **text** bold."""
    html = re.sub(r"`([^`]+)`", r"<code>\1</code>", esc(" ".join(text.split())))
    return re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", html)


def page(title, body):
    return (f"<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">"
            f"<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">"
            f"<title>{esc(title)}</title><style>{CSS}</style></head>"
            f"<body><main>{body}</main></body></html>\n")


# A cell that is only a number (a parameter's default is in <code>).
NUMBER = re.compile(r"^(<code>)?(-?\d+)(?:\.(\d+))?(</code>)?$")
FIGURE, POINT = "\u2007", "\u2008"   # a digit's width, a decimal point's


def decimal_aligned(rows):
    """`rows` with each column's numbers padded to line up on the decimal
    point: figure spaces before the whole part and after the fraction, a
    punctuation space for a missing point. Other cells as they are."""
    rows = [list(r) for r in rows]
    for i in range(max((len(r) for r in rows), default=0)):
        found = [(r, NUMBER.match(str(r[i]))) for r in rows if i < len(r)]
        found = [(r, m) for r, m in found if m]
        if not found:
            continue
        whole = max(len(m[2]) for _, m in found)
        frac = max(len(m[3] or "") for _, m in found)
        for r, m in found:
            tail = ("." + m[3] if m[3] else POINT if frac else "") + FIGURE * (frac - len(m[3] or ""))
            r[i] = f"{m[1] or ''}{FIGURE * (whole - len(m[2]))}{m[2]}{tail}{m[4] or ''}"
    return rows


def table(head, rows, num_cols=()):
    out = ["<div class=\"wrap\"><table><tr>"]
    out += [f"<th>{esc(h)}</th>" for h in head]
    out.append("</tr>")
    for row in decimal_aligned(rows):
        out.append("<tr>" + "".join(
            f"<td class=\"num\">{c}</td>" if i in num_cols else f"<td>{c}</td>"
            for i, c in enumerate(row)) + "</tr>")
    out.append("</table></div>")
    return "".join(out)


LAYER = {"self": ("var(--solid)", "var(--edge)"),
         "mate": ("var(--mate)", "var(--mate-edge)")}


_CLIPS = itertools.count()     # one clip path id per drawing on a page


def section_svg(layers, window=None, gap=None, mirror=True):
    """Meridian section through the axis, profiles mirrored about it.

    `layers` is a list of (points, style, label prefix) drawn in order,
    style a LAYER key. `window` (r0, r1, z0, z1) zooms onto a region of
    the right half instead of fitting everything. `gap` (p, q, text)
    draws a dimension between two (r, z) points. With `mirror` False the
    points are a whole section, (y, z), drawn as they are, without the
    axis or vertex numbers (a label prefix of None also leaves a layer's
    numbers off).
    """
    if window:
        r_lo, r_hi, z_lo, z_hi = window
        scale = 360.0 / max(r_hi - r_lo, z_hi - z_lo)
    else:
        r_hi = max(r for pts, _, _ in layers for r, _ in pts)
        r_lo = -r_hi if mirror else min(r for pts, _, _ in layers for r, _ in pts)
        z_lo = min(z for pts, _, _ in layers for _, z in pts)
        z_hi = max(z for pts, _, _ in layers for _, z in pts)
        scale = (300.0 if mirror else 600.0) / max(r_hi - r_lo, z_hi - z_lo)
    pad = 44.0
    w = (r_hi - r_lo) * scale + 2 * pad
    hgt = (z_hi - z_lo) * scale + 2 * pad

    def xy(r, z):
        return pad + (r - r_lo) * scale, pad + (z_hi - z) * scale

    def poly(pts, sign):
        return " ".join("{:.2f},{:.2f}".format(*xy(sign * r, z)) for r, z in pts)

    cx = xy(0.0, 0.0)[0]
    clip = f"clip{next(_CLIPS)}"
    parts = [f'<svg viewBox="0 0 {w:.0f} {hgt:.0f}" width="{w:.0f}" '
             f'role="img" aria-label="section through the axis">'
             f'<clipPath id="{clip}"><rect x="{pad / 2}" y="{pad / 2}" '
             f'width="{w - pad:.2f}" height="{hgt - pad:.2f}"/></clipPath>'
             f'<g clip-path="url(#{clip})">']
    for pts, style, _ in layers:
        fill, stroke = LAYER[style]
        for sign in ((1, -1) if mirror else (1,)):
            parts.append(f'<polygon points="{poly(pts, sign)}" fill="{fill}" '
                         f'fill-opacity="0.85" stroke="{stroke}" '
                         f'stroke-width="1.5" stroke-linejoin="round"/>')
    if mirror:
        parts.append(f'<line x1="{cx:.2f}" y1="0" x2="{cx:.2f}" y2="{hgt:.2f}" '
                     f'stroke="var(--axis)" stroke-dasharray="8 4 2 4"/>')
    for pts, style, prefix in layers:
        if not mirror or prefix is None:
            continue
        for i, (r, z) in enumerate(pts):
            x, y = xy(r, z)
            parts.append(f'<circle cx="{x:.2f}" cy="{y:.2f}" r="2.5" '
                         f'fill="{LAYER[style][1]}"/><text x="{x + 6:.2f}" '
                         f'y="{y - 5:.2f}" font-size="11" '
                         f'fill="{LAYER[style][1]}">{prefix}{i}</text>')
    if gap:
        (pr, pz), (qr, qz), text = gap
        (x1, y1), (x2, y2) = xy(pr, pz), xy(qr, qz)
        parts.append(f'<line x1="{x1:.2f}" y1="{y1:.2f}" x2="{x2:.2f}" '
                     f'y2="{y2:.2f}" stroke="var(--fg)" stroke-width="1.5"/>'
                     f'<text x="{max(x1, x2) + 8:.2f}" y="{(y1 + y2) / 2 + 4:.2f}" '
                     f'font-size="13" fill="var(--fg)">{esc(text)}</text>')
    parts.append("</g></svg>")
    return "".join(parts)


def _face(pts):
    """Planar face of a closed (r, z) profile, z mapped to global y."""
    vs = [App.Vector(r, z, 0.0) for r, z in pts]
    return Part.Face(Part.makePolygon(vs + vs[:1]))


def _boundary(pts):
    """The profile's real faces as edges: the closing run along the axis is left out."""
    edges = [Part.makeLine(App.Vector(p[0], p[1], 0), App.Vector(q[0], q[1], 0))
             for p, q in zip(pts, pts[1:] + pts[:1])
             if not (abs(p[0]) < 1e-9 and abs(q[0]) < 1e-9)]
    return Part.Compound(edges)


def fit_section(cls, env, sheet, pts, mate, prims):
    """HTML for one Mate: the pair in section and the clearance per face."""
    mcls = prims[mate.key]
    menv = mcls.bind(sheet, prefix=f"{mate.key}_",
                     bind={k: expand(v, env) for k, v in mate.bind.items()})
    sheet.Document.recompute()
    mpts = [(value(sheet, r), value(sheet, z)) for r, z in mcls.profile(menv)]

    body_face, mate_face = _face(pts), _face(mpts)
    boundary = _boundary(pts)
    if mate.fit == "inside":      # this part is an envelope around the mate
        overlap = mate_face.cut(body_face).Area
    else:                         # the mate sits in a cavity of this part
        overlap = body_face.common(mate_face).Area
    rows, closest = [], None
    for i, (p, q) in enumerate(zip(mpts, mpts[1:] + mpts[:1])):
        if abs(p[0]) < 1e-9 and abs(q[0]) < 1e-9:
            continue                      # on the axis: not a real face
        edge = Part.makeLine(App.Vector(p[0], p[1], 0), App.Vector(q[0], q[1], 0))
        dist, pairs, _ = edge.distToShape(boundary)
        a, b = pairs[0]
        rows.append((f"p{i}–p{(i + 1) % len(mpts)}",
                     f"{num(a.x)}, {num(a.y)}", f"{num(b.x)}, {num(b.y)}",
                     num(dist)))
        if closest is None or dist < closest[0]:
            closest = (dist, (a.x, a.y), (b.x, b.y), rows[-1][0])

    bound = "".join(f"<tr><td><code>{esc(k)}</code></td><td><code>{esc(v)}"
                    f"</code></td></tr>" for k, v in mate.bind.items())
    out = [f"<h2>Fit with {esc(mcls.title)}</h2>",
           f"<p>{esc(mate.note).capitalize()}. Its parameters follow this "
           f"part's; the rest keep the <a href=\"{mate.key}.html\">"
           f"{esc(mcls.title.lower())}</a> defaults.</p>",
           f"<div class=\"wrap\"><table><tr><th>{esc(mate.key)} param</th>"
           f"<th>bound to</th></tr>{bound}</table></div>",
           "<p></p><figure>",
           section_svg([(pts, "self", ""), (mpts, "mate", "p")]),
           f"<figcaption>{esc(cls.title)} (blue) with {esc(mcls.title.lower())} "
           f"(orange) at the defaults. Mate vertices are numbered "
           f"p0, p1, …</figcaption></figure>"]

    if mate.fit == "inside":
        verdict = ("the mate lies wholly inside this part" if overlap < 1e-9 else
                   f"<b>{num(overlap)} mm² of the mate's section sticks out</b>")
    else:
        verdict = ("no interference" if overlap < 1e-9 else
                   f"<b>interference: {num(overlap)} mm² of the section overlaps</b>")
    out.append(f"<p></p><p>Check of the two sections: {verdict}. Minimum "
               f"clearance <b>{num(closest[0])} mm</b>, at {closest[3]}.</p>")
    out.append(table(("mate face", "closest point on mate (r, z)",
                      "closest point on this part (r, z)", "clearance (mm)"),
                     rows, num_cols=(1, 2, 3)))

    layers = [(pts, "self", ""), (mpts, "mate", "p")]
    dist, a, b, where = closest
    out.append(detail_figure(layers, dist, a, b,
                             f"Detail at the minimum clearance ({where})"))
    for index, label in mate.details:
        v = mpts[index]
        dist, pairs, _ = Part.Vertex(App.Vector(v[0], v[1], 0)).distToShape(boundary)
        q = pairs[0][1]
        out.append(detail_figure(layers, dist, v, (q.x, q.y),
                                 f"Detail at p{index}, {esc(label)}: "
                                 f"clearance {num(dist)} mm"))
    return "".join(out)


def detail_figure(layers, dist, a, b, caption, mirror=True):
    """Enlarged section around the gap a -> b, dimensioned."""
    half = max(0.6, 6.0 * dist)
    mid = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
    window = (mid[0] - half, mid[0] + half, mid[1] - half, mid[1] + half)
    return ("<p></p><figure>" + section_svg(layers, window=window, mirror=mirror,
                                            gap=(a, b, f"{num(dist)} mm")) +
            f"<figcaption>{caption}, {num(2 * half)} mm square."
            f"</figcaption></figure>")


def _cross_section(shape, x):
    """`shape` cut across at x: (face, its wires, its outline as (y, z) loops)."""
    wires = shape.slice(App.Vector(1, 0, 0), x)
    face = Part.makeFace(wires, "Part::FaceMakerBullseye")
    loops = [[(p.y, p.z) for p in w.discretize(Deflection=0.002)] for w in wires]
    return face, wires, loops


def slide_fit_section(cls, env, sheet, shape, key, note, prims):
    """HTML for one of `fits`: the mate built with this part's values at
    the same origin, the pair cut across halfway along, and the clearance
    of each of the mate's faces near this part."""
    mcls = prims[key]
    shared = [p.name for p in mcls.params if p.name in env]
    menv = mcls.bind(sheet, prefix=f"{key}_",
                     bind={n: expand(n, env) for n in shared})
    sheet.Document.recompute()
    mate = mcls.build(sheet.Document, "Mate", sheet, menv)
    sheet.Document.recompute()
    x = value(sheet, expand("length", env)) / 2
    face, wires, loops = _cross_section(shape, x)
    mface, mwires, mloops = _cross_section(mate.Shape, x)
    boundary = Part.Compound(wires)

    rows, closest, near = [], None, 1.0
    for i, edge in enumerate(e for w in mwires for e in w.Edges):
        dist, pairs, _ = edge.distToShape(boundary)
        a, b = pairs[0]
        if closest is None or dist < closest[0]:
            closest = (dist, (a.y, a.z), (b.y, b.z), f"e{i}")
        if dist >= near:
            continue
        p, q = edge.Vertexes[0].Point, edge.Vertexes[-1].Point
        kind = (f"arc r {num(edge.Curve.Radius)}" if hasattr(edge.Curve, "Radius")
                else "line")
        rows.append((f"e{i}", kind, f"{num(p.y)}, {num(p.z)} → {num(q.y)}, {num(q.z)}",
                     f"{num(a.y)}, {num(a.z)}", num(dist)))
    overlap = face.common(mface).Area
    verdict = ("no interference" if overlap < 1e-9 else
               f"<b>interference: {num(overlap)} mm² of the section overlaps</b>")
    layers = [(p, "self", None) for p in loops] + [(p, "mate", None) for p in mloops]
    dist, a, b, where = closest
    return "".join([
        f"<h2>Fit with {esc(mcls.title)}</h2>",
        f"<p>{esc(note).capitalize()}: the <a href=\"{key}.html\">"
        f"{esc(mcls.title.lower())}</a> takes this part's values of "
        f"{', '.join(f'<code>{esc(n)}</code>' for n in shared)}; its own "
        f"parameters keep their defaults. Both are cut across at x = {num(x)}, "
        f"halfway along.</p><figure>",
        section_svg(layers, mirror=False),
        f"<figcaption>{esc(cls.title)} (blue) with {esc(mcls.title.lower())} "
        f"(orange) at the defaults, looking along -x (y across, z up)."
        f"</figcaption></figure>",
        f"<p></p><p>Check of the two sections: {verdict}. Minimum clearance "
        f"<b>{num(dist)} mm</b>, at {where}.</p>",
        f"<p>The mate's faces within {num(near)} mm of this part, numbered "
        f"e0, e1, … round the mate's section:</p>",
        table(("mate face", "kind", "from → to (y, z)",
               "closest point on mate (y, z)", "clearance (mm)"),
              rows, num_cols=(2, 3, 4)),
        detail_figure(layers, dist, a, b,
                      f"Detail at the minimum clearance ({where})", mirror=False)])


def check_expr(expr, limit=70):
    """A check expression as code; long ones (expanded from a primitive
    used inside this one) folded away behind a disclosure."""
    if len(expr) <= limit:
        return f"<code>{esc(expr)}</code>"
    return (f"<details><summary>expression</summary><code>{esc(expr)}</code>"
            f"</details>")


def numeric_profile(cls, sheet, env):
    return [(value(sheet, r), value(sheet, z)) for r, z in cls.profile(env)]


def profile_section(cls, env, sheet):
    """Revolved: the profile, its vertex table, variants and mates."""
    pts = numeric_profile(cls, sheet, env)
    out = [] if not cls.profile_on_page else ["<h2>Profile</h2>",
           f"<figure>{section_svg([(pts, 'self', '')])}<figcaption>Section "
           f"through the axis at the defaults. The half-profile on the right "
           f"is the sketch; vertex numbers match the table.</figcaption></figure>",
           table(("vertex", "r", "z", "r, z at defaults"),
                 [(str(i), f"<code>{esc(r)}</code>", f"<code>{esc(z)}</code>",
                   f"{num(pts[i][0])}, {num(pts[i][1])}")
                  for i, (r, z) in enumerate(cls.symbolic_profile())],
                 num_cols=(3,))]
    if cls.variants and cls.profile_on_page:
        out.append("<h2>Variants</h2><p>The same sketch at other parameter "
                   "values; all other parameters at their defaults.</p>"
                   "<div class=\"row\">")
        for i, (label, values) in enumerate(cls.variants):
            vsheet = parameter_sheet(sheet.Document, f"Variant{i}")
            venv = cls.bind(vsheet, **values)
            sheet.Document.recompute()
            setting = ", ".join(f"{k} = {v}" for k, v in values.items())
            out.append(f"<figure>{section_svg([(numeric_profile(cls, vsheet, venv), 'self', '')])}"
                       f"<figcaption><b>{esc(label)}</b> ({esc(setting)})"
                       f"</figcaption></figure>")
        out.append("</div>")
    for mate in cls.mates:
        out.append(fit_section(cls, env, sheet, pts, mate, available()))
    return "".join(out)


def _polyline(edge):
    return [(v.x, v.y, v.z) for v in edge.discretize(Deflection=0.01)]


def shape_svg(groups, lines, width=640.0, max_height=420.0, hidden=(), dims=()):
    """Filled groups of closed loops (each group one even-odd path) plus thin
    lines and dashed `hidden` lines, (u, v) with v up. `dims` are dimension
    lines: ("u", a, b, at, base) runs along u from a to b at v = `at`, with
    extension lines from v = `base`; ("v", ...) the same along v."""
    every = [p for group in groups for pts in group for p in pts] + \
        [p for pts in list(lines) + list(hidden) for p in pts]
    for kind, a, b, at, _ in dims:
        every += [(a, at), (b, at)] if kind == "u" else [(at, a), (at, b)]
    u_lo, u_hi = min(p[0] for p in every), max(p[0] for p in every)
    v_lo, v_hi = min(p[1] for p in every), max(p[1] for p in every)
    scale = min(width / max(u_hi - u_lo, 1e-9), max_height / max(v_hi - v_lo, 1e-9))
    pad = 28.0 if dims else 16.0
    w = (u_hi - u_lo) * scale + 2 * pad
    h = (v_hi - v_lo) * scale + 2 * pad

    def xy(p):
        return f"{pad + (p[0] - u_lo) * scale:.2f},{pad + (v_hi - p[1]) * scale:.2f}"

    out = [f'<svg viewBox="0 0 {w:.0f} {h:.0f}" width="{w:.0f}" role="img">']
    if dims:
        out.append('<defs><marker id="dim" viewBox="0 0 10 10" refX="10" refY="5" '
                   'markerWidth="6" markerHeight="6" orient="auto-start-reverse">'
                   '<path d="M 0 2 L 10 5 L 0 8 z" fill="var(--muted)"/></marker></defs>')
    for group in groups:
        fill = " ".join("M " + " L ".join(xy(p) for p in pts) + " Z" for pts in group)
        out.append(f'<path d="{fill}" fill="var(--solid)" fill-rule="evenodd" '
                   f'stroke="var(--edge)" stroke-width="1.5" stroke-linejoin="round"/>')
    for pts in hidden:
        out.append(f'<polyline points="{" ".join(xy(p) for p in pts)}" '
                   f'fill="none" stroke="var(--edge)" stroke-width="0.6" '
                   f'stroke-dasharray="3 2" opacity="0.45"/>')
    for pts in lines:
        out.append(f'<polyline points="{" ".join(xy(p) for p in pts)}" '
                   f'fill="none" stroke="var(--edge)" stroke-width="0.8"/>')
    for kind, a, b, at, base in dims:
        ends = [(a, at), (b, at)] if kind == "u" else [(at, a), (at, b)]
        roots = [(a, base), (b, base)] if kind == "u" else [(base, a), (base, b)]
        line = 'stroke="var(--muted)" stroke-width="0.7" fill="none"'
        for root, end in zip(roots, ends):
            out.append(f'<polyline points="{xy(root)} {xy(end)}" {line}/>')
        (x0, y0), (x1, y1) = ([float(c) for c in xy(e).split(",")] for e in ends)
        out.append(dim_line(x0, y0, x1, y1, line, marker="dim", head=6 * 0.7))
        mid = [float(c) for c in xy(((a + b) / 2, at) if kind == "u" else (at, (a + b) / 2)).split(",")]
        turn = "" if kind == "u" else f' transform="rotate(-90 {mid[0]:.2f} {mid[1]:.2f})"'
        out.append(f'<text x="{mid[0]:.2f}" y="{mid[1] - 3:.2f}" text-anchor="middle" '
                   f'font-size="11" fill="var(--fg)"{turn}>{num(abs(b - a))}</text>')
    out.append("</svg>")
    return "".join(out)


def front_svg(shape, dims=()):
    """Hidden-line view of `shape` from +x, y across and z up: visible
    edges solid, hidden ones dashed. `dims` are (axis, lo, hi, row) in
    model coordinates, axis "y" (drawn below) or "z" (drawn on the left),
    row 1 nearest the drawing."""
    import TechDraw

    views = TechDraw.projectEx(shape, App.Vector(1, 0, 0))

    def edges(indices):
        # projectEx lays the view out with u = z and v = -y; turn it so
        # y runs across and z up.
        return [[(-y, x) for x, y, _ in _polyline(e)]
                for i in indices if views[i] and not views[i].isNull()
                for e in views[i].Edges]

    seen, hidden = edges((0, 3)), edges((5, 8))
    pts = [p for e in seen + hidden for p in e]
    u_lo = min(p[0] for p in pts)
    v_lo = min(p[1] for p in pts)
    step = 0.07 * max(max(p[0] for p in pts) - u_lo, max(p[1] for p in pts) - v_lo)
    placed = [("u", lo, hi, v_lo - row * step, v_lo) if axis == "y"
              else ("v", lo, hi, u_lo - row * step, u_lo)
              for axis, lo, hi, row in dims]
    return shape_svg([], seen, hidden=hidden, dims=placed)


# Third angle projection (.claude/skills/primlib-drawing): (u, v) axes in
# model coordinates, each view looking along -(u x v). The front view looks
# from the front (-y), the top view goes above it and the right side view
# to its right.
VIEW_AXES = {"front": ((1, 0, 0), (0, 0, 1)),
             "top": ((1, 0, 0), (0, 1, 0)),
             "side": ((0, 1, 0), (0, 0, 1))}
VIEW_TITLES = {"front": "FRONT VIEW", "top": "TOP VIEW", "side": "RIGHT SIDE VIEW"}

# The isometric view: from the front, right and above.
ISO_AXES = ((2 ** -0.5, 2 ** -0.5, 0), (-(6 ** -0.5), 6 ** -0.5, 2 * 6 ** -0.5))
# Isometric views by where they're seen from: the usual one; one from +x, +y
# and above, looking into a corner whose walls run towards -x and -y; and that
# one modified, seen from lower (25 degrees above the horizontal, not 35.26), so
# faces sloping down and out (a chamfer at a bottom end) aren't edge on. Each:
# (u, v), the words for where it's seen from, and whether it's modified.
ISO_VIEWS = {"+x-y": (ISO_AXES, "from the front, right and above", False),
             "+x+y": (((-(2 ** -0.5), 2 ** -0.5, 0), (-(6 ** -0.5), -(6 ** -0.5), 2 * 6 ** -0.5)),
                      "from +x, +y and above", False),
             "+x+y low": (((-(2 ** -0.5), 2 ** -0.5, 0), (-0.29883623873011983, -0.29883623873011983, 0.9063077870366499)),
                          "from +x, +y and above, %s" % "seen from 25° above the horizontal rather than isometric's 35.26°", True),
             # From below, z still up the page: for a part whose features face -z.
             "+x-y below": (((2 ** -0.5, 2 ** -0.5, 0), (6 ** -0.5, -(6 ** -0.5), 2 * 6 ** -0.5)),
                            "from the front, right and below", False),
             "-x-y below": (((2 ** -0.5, -(2 ** -0.5), 0), (-(6 ** -0.5), -(6 ** -0.5), 2 * 6 ** -0.5)),
                            "from the front, left and below", False)}
ISO_LIGHT = (-0.4, -0.6, 1.0)

# Line types after ISO 128, in drawing units (px): wide lines twice the
# width of narrow ones; dashes and chains in proportion to the line.
LINE_VISIBLE = 'stroke="var(--fg)" stroke-width="1.6" stroke-linejoin="round" stroke-linecap="round"'
LINE_HIDDEN = 'stroke="var(--fg)" stroke-width="0.8" stroke-dasharray="6 2"'
LINE_CENTRE = 'stroke="var(--fg)" stroke-width="0.6" stroke-dasharray="16 2.5 1.5 2.5"'
LINE_THIN = 'stroke="var(--fg)" stroke-width="0.6"'
# An adjacent part (ISO 128-2 type 05.1): long dash, two short dashes.
LINE_PART = 'stroke="var(--fg)" stroke-width="0.6" stroke-dasharray="16 2.5 1.5 2.5 1.5 2.5"'
# Shading, where a view asks for it: the part, and the adjacent parts lighter.
SHADE_SELF = "color-mix(in srgb, var(--fg) 22%, var(--panel))"
SHADE_PART = "color-mix(in srgb, var(--fg) 9%, var(--panel))"
FONT = "font-family=\"osifont, ISOCPEUR, 'DejaVu Sans', Arial, sans-serif\""
TEXT = 11.0            # lettering height
ROW = 18.0             # from a view to its first dimension line, and between rows
OVERSHOOT = 6.0        # a centre line past its feature
VIEW_GAP = 40.0        # between views
TITLE_ROOM = 22.0      # under each view, for its title
BORDER = 4.0           # the border's inset
MARGIN = 16.0          # inside the border
BLOCK_W, BLOCK_H = 290.0, 74.0   # the title block
ORIGIN_R = 6.0    # the datum origin symbol's radius on the views (px)
APPROVAL = '<g class="approval"></g>'   # where the title block's approval goes
LETTERS = "ABCDEFGHJKLMNPQRSTUVWXYZ"   # no I or O


def _uv(view, p):
    u, v = VIEW_AXES[view]
    return (sum(a * b for a, b in zip(u, p)), sum(a * b for a, b in zip(v, p)))


def _cross(u, v):
    return (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])


def _dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def letters_for(names):
    """A reference letter for each parameter on a page, in order."""
    return {n: LETTERS[i] if i < len(LETTERS) else f"{LETTERS[i % len(LETTERS)]}{i // len(LETTERS)}"
            for i, n in enumerate(names)}


def _prefix(kind, name):
    """⌀ for a diameter, R for a radius measured from its centre."""
    if "diam" in name:
        return "⌀"
    if kind == "a" and "radius" in name:
        return "R"
    return ""


def _text_width(text):
    return 0.6 * TEXT * len(text)


LETTERED = set()  # the parameters the last figure labelled by letter (see dim_label)
PAGE_LETTERED = set()  # those any figure on the page being written labelled by letter


def dim_label(kind, name, letters, room):
    """A dimension's text: the parameter's name if it fits in `room` (px),
    else its reference letter; ⌀ or R before it. Names shown by letter are
    added to `LETTERED`, for the figure's table."""
    prefix = _prefix(kind, name)
    text = f"{prefix} {name}" if prefix else name
    if letters is None or name not in letters or _text_width(text) + 4 <= room:
        return text
    LETTERED.add(name)
    return prefix + letters[name]


def _arrow(mid, colour="var(--fg)"):
    """An ISO arrowhead marker: closed, filled, narrow."""
    return (f'<marker id="{mid}" viewBox="0 0 10 10" refX="10" refY="5" markerUnits="userSpaceOnUse" '
            f'markerWidth="9" markerHeight="9" orient="auto-start-reverse">'
            f'<path d="M 0 3.2 L 10 5 L 0 6.8 z" fill="{colour}"/></marker>')


def _text(x, y, text, angle=0.0, anchor="middle", size=TEXT, extra=""):
    turn = f' transform="rotate({angle:.1f} {x:.2f} {y:.2f})"' if angle else ""
    return (f'<text x="{x:.2f}" y="{y:.2f}" text-anchor="{anchor}" font-size="{size:g}" {FONT} '
            f'fill="var(--fg)"{extra}{turn}>{esc(text)}</text>')


def _readable(x0, y0, x1, y1):
    """The angle (degrees) to write along a line, read from below or from
    the right."""
    angle = math.degrees(math.atan2(y1 - y0, x1 - x0))
    if angle >= 90 or angle < -90:
        angle -= 180 if angle > 0 else -180
    return angle


def dim_line(x0, y0, x1, y1, style, marker="vdim", head=9.0):
    """A dimension line from (x0, y0) to (x1, y1) in px, an arrowhead's tip
    on each end. With no room for both heads between the ends, the heads go
    outside, pointing in, and the line runs on out past them."""
    length = math.hypot(x1 - x0, y1 - y0)
    if length >= 2 * head + 2:
        return (f'<path d="M {x0:.2f} {y0:.2f} L {x1:.2f} {y1:.2f}" fill="none" {style} '
                f'marker-start="url(#{marker})" marker-end="url(#{marker})"/>')
    dx, dy = ((x1 - x0) / length, (y1 - y0) / length) if length > 1e-9 else (1.0, 0.0)
    tail = head + 6
    return (f'<path d="M {x0 - tail * dx:.2f} {y0 - tail * dy:.2f} L {x0:.2f} {y0:.2f}" fill="none" '
            f'{style} marker-end="url(#{marker})"/>'
            f'<path d="M {x0:.2f} {y0:.2f} L {x1:.2f} {y1:.2f}" fill="none" {style}/>'
            f'<path d="M {x1 + tail * dx:.2f} {y1 + tail * dy:.2f} L {x1:.2f} {y1:.2f}" fill="none" '
            f'{style} marker-end="url(#{marker})"/>')


def _linear(out, roots, ends, text):
    """A dimension in px: extension lines from `roots` (a small gap off the
    part, a little past the dimension line), the dimension line between
    `ends` with an arrowhead at each, and `text` above it."""
    for (x0, y0), (x1, y1) in zip(roots, ends):
        length = math.hypot(x1 - x0, y1 - y0)
        if length < 4:
            continue
        dx, dy = (x1 - x0) / length, (y1 - y0) / length
        out.append(f'<path d="M {x0 + 2 * dx:.2f} {y0 + 2 * dy:.2f} '
                   f'L {x1 + 3 * dx:.2f} {y1 + 3 * dy:.2f}" {LINE_THIN}/>')
    (x0, y0), (x1, y1) = ends
    out.append(dim_line(x0, y0, x1, y1, LINE_THIN))
    angle = _readable(x0, y0, x1, y1)
    a = math.radians(angle)
    mx, my = (x0 + x1) / 2 + 3 * math.sin(a), (y0 + y1) / 2 - 3 * math.cos(a)
    out.append(_text(mx, my, text, angle))


def _leader(out, centre, point, text):
    """A radius in px: a line from the centre to the arc, an arrowhead on
    the arc, on out to a short shelf and the text."""
    (x0, y0), (x1, y1) = centre, point
    length = max(math.hypot(x1 - x0, y1 - y0), 1e-9)
    dx, dy = (x1 - x0) / length, (y1 - y0) / length
    kx, ky = x1 + 14 * dx, y1 + 14 * dy
    side = 1 if dx >= 0 else -1
    out.append(f'<path d="M {x0:.2f} {y0:.2f} L {x1:.2f} {y1:.2f}" fill="none" {LINE_THIN} '
               f'marker-end="url(#vdim)"/>')
    out.append(f'<path d="M {x1:.2f} {y1:.2f} L {kx:.2f} {ky:.2f} H {kx + 8 * side:.2f}" '
               f'fill="none" {LINE_THIN}/>')
    out.append(_text(kx + 10 * side, ky + 4, text, anchor="start" if side > 0 else "end"))


def view_edges(shape, view):
    """(visible, hidden) polylines of `shape` seen along -(u x v), in its
    (u, v); `view` a name of VIEW_AXES or the axes (u, v) themselves."""
    import TechDraw

    u, v = VIEW_AXES[view] if isinstance(view, str) else view
    w = _cross(u, v)
    m = App.Matrix(*u, 0, *v, 0, *w, 0, 0, 0, 0, 1)
    turned = shape.copy()
    turned.transformShape(m)
    out = TechDraw.projectEx(turned, App.Vector(0, 0, 1))

    def edges(indices):
        return [[(x, y) for x, y, _ in _polyline(e)]
                for i in indices if out[i] and not out[i].isNull() for e in out[i].Edges]
    return edges((0, 3)), edges((5, 8))


def centre_axes(shape):
    """The axes of the round features of `shape` (holes, bosses, pins),
    from its whole circles: (axis, foot, t_lo, t_hi, radius), the axis a
    unit vector, the foot the axis's point nearest the origin, t along the
    axis from it, the radius the largest. Coaxial circles share one."""
    groups = {}
    for e in shape.Edges:
        try:
            c = e.Curve
        except TypeError:                # a curve FreeCAD can't name: not a circle
            continue
        if not isinstance(c, Part.Circle) or not e.isClosed():
            continue
        n = (c.Axis.x, c.Axis.y, c.Axis.z)
        size = math.sqrt(_dot(n, n))
        n = tuple(x / size for x in n)
        if next(x for x in n if abs(x) > 1e-9) < 0:
            n = tuple(-x for x in n)
        p = (c.Center.x, c.Center.y, c.Center.z)
        t = _dot(p, n)
        foot = tuple(a - b * t for a, b in zip(p, n))
        key = tuple(round(x, 3) + 0.0 for x in n + foot)
        groups.setdefault(key, (n, foot, []))[2].append((t, c.Radius))
    return [(n, foot, min(t for t, _ in ts), max(t for t, _ in ts), max(r for _, r in ts))
            for n, foot, ts in groups.values()]


def projection_symbol(cx, cy, size=1.0):
    """The third angle projection symbol centred at (cx, cy) (px): a
    truncated cone's end view on the left and its side view, narrow end
    towards it, on the right, with their centre lines."""
    big, small, half = 8.0 * size, 4.5 * size, 18.0 * size
    ex = cx - half + big                  # the end view's centre
    cone_l, cone_r = cx + half - 22.0 * size, cx + half
    return (f'<g fill="none">'
            f'<circle cx="{ex:.2f}" cy="{cy:.2f}" r="{big:.2f}" {LINE_THIN} stroke-width="1"/>'
            f'<circle cx="{ex:.2f}" cy="{cy:.2f}" r="{small:.2f}" {LINE_THIN} stroke-width="1"/>'
            f'<path d="M {cone_l:.2f} {cy - small:.2f} L {cone_r:.2f} {cy - big:.2f} '
            f'L {cone_r:.2f} {cy + big:.2f} L {cone_l:.2f} {cy + small:.2f} Z" '
            f'{LINE_THIN} stroke-width="1"/>'
            f'<path d="M {ex - big - 3:.2f} {cy:.2f} H {cone_r + 3:.2f} '
            f'M {ex:.2f} {cy - big - 3:.2f} V {cy + big + 3:.2f}" {LINE_THIN} '
            f'stroke-dasharray="6 1.5 1 1.5"/></g>')


def title_block(right, bottom, title, key):
    """The title block, its lower right corner at (right, bottom) (px): the
    part's title and key, the units, the approval (`APPROVAL`, filled in
    by `approve`), and the projection symbol."""
    x0, y0 = right - BLOCK_W, bottom - BLOCK_H
    split, mid, low = x0 + BLOCK_W - 100, y0 + 30, y0 + 52
    return (f'<path d="M {x0:.2f} {bottom:.2f} V {y0:.2f} H {right:.2f} M {split:.2f} {y0:.2f} '
            f'V {bottom:.2f} M {x0:.2f} {mid:.2f} H {split:.2f} M {x0:.2f} {low:.2f} H {split:.2f}" '
            f'fill="none" stroke="var(--fg)" stroke-width="1.2"/>'
            # Smaller for a title too long for its row (bold capitals, wider than TEXT's).
            + _text(x0 + 8, y0 + 20, title.upper(), anchor="start",
                    size=min(13.0, (split - x0 - 16) / (0.68 * max(len(title), 1))),
                    extra=' font-weight="700"')
            + _text(x0 + 8, low - 7, key, anchor="start", size=10)
            + _text(split - 8, low - 7, "DIMENSIONS IN mm", anchor="end", size=9)
            + APPROVAL.replace("></g>", f' data-x="{x0 + 8:.2f}" data-y="{bottom - 7:.2f}"></g>')
            + projection_symbol(split + 50, y0 + 18)
            + _text(split + 50, bottom - 7, "3rd ANGLE PROJECTION", size=7.5))


def origin_symbol(ox, oy):
    """The datum origin symbol at (ox, oy) on the drawing (primlib-drawing,
    "The origin"): a circle quartered, the upper right and lower left
    quarters filled."""
    r = ORIGIN_R
    return (f'<path d="M {ox:.2f} {oy:.2f} H {ox + r:.2f} A {r} {r} 0 0 0 {ox:.2f} {oy - r:.2f} Z '
            f'M {ox:.2f} {oy:.2f} H {ox - r:.2f} A {r} {r} 0 0 0 {ox:.2f} {oy + r:.2f} Z" '
            f'fill="var(--axis)"/>'
            f'<circle cx="{ox:.2f}" cy="{oy:.2f}" r="{r}" fill="none" stroke="var(--axis)" '
            f'stroke-width="0.8"/><path d="M {ox - r:.2f} {oy:.2f} H {ox + r:.2f} '
            f'M {ox:.2f} {oy - r:.2f} V {oy + r:.2f}" stroke="var(--axis)" stroke-width="0.8"/>')


def views_svg(shape, dims, width=620.0, max_height=560.0, only=None, letters=None,
              title=None, key=None, origin=None, shade=False):
    """Top, front and right side views of `shape` in third angle projection
    (.claude/skills/primlib-drawing), with `dims`: (view, kind, p1, p2, at,
    label), the points in model coordinates. Kind "u" or "v" measures
    along that view axis, drawn `at` rows beyond the view (u: + below,
    - above; v: + left, - right); "a" measures p1 to p2 directly, drawn
    `at` rows to the left of the line from p1 to p2 (a radius, from its
    centre p1, as a leader); "angle" measures the angle at p1 between the
    lines to the two points in p2, an arc `at` rows out from p1; "mark" is
    a centre mark at p1, "line" a centre line from p1 to p2 and "part" an
    adjacent part's outline, from p1 through the points in p2 (no label).
    Round features get their centre lines by themselves. Each label is the
    parameter's name, or its letter in `letters` where the name won't fit.
    `only` draws just those views (names of VIEW_AXES); a single view is
    drawn without titles, border or title block. `shade` tones the faces
    seen in each view, and the adjacent parts lighter, under everything
    else (the origin too)."""
    views = {name: view_edges(shape, name) for name in (only or VIEW_AXES)}
    boxes = {}
    for name, (seen, hidden) in views.items():
        pts = [p for e in seen + hidden for p in e]
        boxes[name] = [min(p[0] for p in pts), max(p[0] for p in pts),
                       min(p[1] for p in pts), max(p[1] for p in pts)]
    # Adjacent parts are in the view: dimensions go beyond them too.
    for view, kind, p1, p2, *_ in dims:
        if kind == "part" and view in boxes:
            for q in (p1, *p2):
                u, v = _uv(view, q)
                b = boxes[view]
                b[:] = [min(b[0], u), max(b[1], u), min(b[2], v), max(b[3], v)]
    axes = centre_axes(shape)
    single = len(views) == 1
    base = "front" if "front" in views else next(iter(views))
    wide = [n for n in (base, "side") if n in views and (n == base or base == "front")]
    tall = [n for n in (base, "top") if n in views and (n == base or base == "front")]
    inset = MARGIN + (0 if single else BORDER)
    titles = 0.0 if single else TITLE_ROOM
    below = 0.0 if single else BLOCK_H + 8

    def lay(step):
        """The dimensions laid out `step` (model units) a row: (items, ext)."""
        items = {name: [] for name in views}   # (kind, ends, roots, label, size) in (u, v)
        ext = {name: list(box) for name, box in boxes.items()}

        def grow(view, q, du, dv):
            e = ext[view]
            e[0], e[1] = min(e[0], q[0] - du), max(e[1], q[0] + du)
            e[2], e[3] = min(e[2], q[1] - dv), max(e[3], q[1] + dv)
        for view, kind, p1, p2, at, label in dims:
            if kind == "part":
                ends = [_uv(view, q) for q in (p1, *p2)]
                items[view].append(("part", ends, [], "", 0))
                for q in ends:
                    grow(view, q, 0, 0)
                continue
            a, b = _uv(view, p1), _uv(view, p1 if kind == "angle" else p2 or p1)
            u_lo, u_hi, v_lo, v_hi = boxes[view]
            if kind in ("mark", "line"):
                items[view].append((kind, [a, b], [], "", 0))
                continue
            if kind == "angle":
                legs = [_uv(view, q) for q in p2]
                t1, t2 = (math.atan2(q[1] - a[1], q[0] - a[0]) for q in legs)
                sweep = (t2 - t1 + math.pi) % (2 * math.pi) - math.pi
                r = at * step
                arc = [(a[0] + r * math.cos(t1 + sweep * i / 24),
                        a[1] + r * math.sin(t1 + sweep * i / 24)) for i in range(25)]
                items[view].append(("angle", arc, [a] + legs, label, abs(sweep) * r))
                for q in arc:
                    grow(view, q, 3 * step, step)
                # Its label, out beyond the arc's middle (as drawn below).
                mid = arc[len(arc) // 2]
                far = (a[0] + 1.6 * (mid[0] - a[0]), a[1] + 1.6 * (mid[1] - a[1]))
                grow(view, far, (_text_width(label) / 2 + 4) * step / ROW, step)
                continue
            if kind == "u":
                line = v_lo - at * step if at > 0 else v_hi - at * step
                ends, size = [(a[0], line), (b[0], line)], abs(b[0] - a[0])
            elif kind == "v":
                line = u_lo - at * step if at > 0 else u_hi - at * step
                ends, size = [(line, a[1]), (line, b[1])], abs(b[1] - a[1])
            else:
                du, dv = b[0] - a[0], b[1] - a[1]
                size = (du * du + dv * dv) ** 0.5
                n = (-dv / size, du / size)
                ends = [(a[0] + n[0] * at * step, a[1] + n[1] * at * step),
                        (b[0] + n[0] * at * step, b[1] + n[1] * at * step)]
                if _prefix(kind, label) == "R":
                    ends = [a, b]       # a leader: room for it and its text
                    grow(view, b, (32 + _text_width(f"R {label}")) / ROW * step, step)
            items[view].append((kind, ends, [a, b], label, size))
            for q in ends:
                grow(view, q, step, step)
        return items, ext

    def fit(ext):
        model_w = sum(ext[n][1] - ext[n][0] for n in wide)
        model_h = sum(ext[n][3] - ext[n][2] for n in tall)
        return min((width - 2 * inset - VIEW_GAP * (len(wide) - 1)) / model_w,
                   (max_height - 2 * inset - (VIEW_GAP + titles) * (len(tall) - 1) - titles - below)
                   / model_h)
    extent = max(max(b[1] - b[0], b[3] - b[2]) for b in boxes.values())
    items, ext = lay(0.06 * extent)
    step = ROW / fit(ext)
    items, ext = lay(step)
    scale = fit(ext)

    gap = VIEW_GAP / scale
    offset = {base: (0.0, 0.0)}
    if "top" in views and base == "front":
        offset["top"] = (0.0, ext["front"][3] + gap + TITLE_ROOM / scale - ext["top"][2])
    if "side" in views and base == "front":
        offset["side"] = (ext["front"][1] + gap - ext["side"][0], 0.0)
    u_lo = min(ext[n][0] + offset[n][0] for n in views)
    u_hi = max(ext[n][1] + offset[n][0] for n in views)
    v_lo = min(ext[n][2] + offset[n][1] for n in views)
    v_hi = max(ext[n][3] + offset[n][1] for n in views)
    w = (u_hi - u_lo) * scale + 2 * inset
    if not single:
        w = max(w, BLOCK_W + 2 * BORDER + 40)
    h = (v_hi - v_lo) * scale + 2 * inset + titles + below

    def place(name):
        du, dv = offset[name]
        return lambda p: (inset + (p[0] + du - u_lo) * scale, inset + (v_hi - p[1] - dv) * scale)

    out = [f'<svg viewBox="0 0 {w:.0f} {h:.0f}" width="{w:.0f}" role="img" '
           f'aria-label="third angle projection">', f'<defs>{_arrow("vdim")}</defs>']
    if not single:
        out.append(f'<rect x="{BORDER}" y="{BORDER}" width="{w - 2 * BORDER:.2f}" '
                   f'height="{h - 2 * BORDER:.2f}" fill="none" stroke="var(--fg)" '
                   f'stroke-width="1.4"/>')
    for name, (seen, hidden) in views.items():
        xy = place(name)
        u, v = VIEW_AXES[name]
        wv = _cross(u, v)

        def pts(ps):
            return " ".join(f"{x:.2f},{y:.2f}" for x, y in map(xy, ps))
        if shade:
            # The adjacent parts toned lightly; the faces seen, darker.
            for kind, ends, *_ in items[name]:
                if kind == "part":
                    out.append(f'<polygon points="{pts(ends)}" style="fill:{SHADE_PART};stroke:none"/>')
            points, tris = shape.tessellate(0.01 * shape.BoundBox.DiagonalLength)
            for i, j, k in tris:
                a, b, c = points[i], points[j], points[k]
                n = (b - a).cross(c - a)
                if n.Length > 1e-12 and _dot(n, wv) > 1e-9:
                    tri = [(_dot(p, u), _dot(p, v)) for p in (a, b, c)]
                    out.append(f'<polygon points="{pts(tri)}" style="fill:{SHADE_SELF};stroke:{SHADE_SELF}" '
                               f'stroke-width="0.6" stroke-linejoin="round"/>')
        if origin is not None:
            # The origin first, behind everything: the datum origin symbol
            # (primlib-drawing, "The origin").
            out.append(origin_symbol(*xy(_uv(name, origin))))
        # Centre lines of the round features: a cross where the axis points
        # at the viewer, a line along it where it lies across the view.
        b0, b1, b2, b3 = boxes[name]
        for n, foot, t_lo, t_hi, r in axes:
            nu, nv, nw = _dot(n, u), _dot(n, v), _dot(n, wv)
            c = _uv(name, foot)
            if abs(nw) > 0.999:
                (cx, cy), half = xy(c), r * scale + OVERSHOOT
                if r * scale > 2:
                    out.append(f'<path d="M {cx - half:.2f} {cy:.2f} H {cx + half:.2f} M {cx:.2f} '
                               f'{cy - half:.2f} V {cy + half:.2f}" {LINE_CENTRE}/>')
            elif abs(nw) < 0.001:
                if t_hi - t_lo < 1e-6:     # one circle: across the part
                    s = [nu * p + nv * q for p in (b0, b1) for q in (b2, b3)]
                    t_lo, t_hi = min(s) - (nu * c[0] + nv * c[1]), max(s) - (nu * c[0] + nv * c[1])
                (x0, y0) = xy((c[0] + nu * t_lo, c[1] + nv * t_lo))
                (x1, y1) = xy((c[0] + nu * t_hi, c[1] + nv * t_hi))
                length = max(math.hypot(x1 - x0, y1 - y0), 1e-9)
                dx, dy = (x1 - x0) / length * OVERSHOOT, (y1 - y0) / length * OVERSHOOT
                out.append(f'<path d="M {x0 - dx:.2f} {y0 - dy:.2f} L {x1 + dx:.2f} {y1 + dy:.2f}" '
                           f'{LINE_CENTRE}/>')
        for e in hidden:
            out.append(f'<polyline points="{pts(e)}" fill="none" {LINE_HIDDEN}/>')
        for e in seen:
            out.append(f'<polyline points="{pts(e)}" fill="none" {LINE_VISIBLE}/>')
        for kind, ends, roots, label, size in items[name]:
            if kind == "mark":
                (cx, cy), r = xy(ends[0]), 0.7 * ROW
                out.append(f'<path d="M {cx - r:.2f} {cy:.2f} H {cx + r:.2f} M {cx:.2f} '
                           f'{cy - r:.2f} V {cy + r:.2f}" {LINE_CENTRE}/>')
                continue
            if kind == "line":
                out.append(f'<polyline points="{pts(ends)}" fill="none" {LINE_CENTRE}/>')
                continue
            if kind == "part":
                out.append(f'<polyline points="{pts(ends)}" fill="none" {LINE_PART}/>')
                continue
            if kind == "angle":
                vertex = roots[0]
                for leg in roots[1:]:
                    out.append(f'<polyline points="{pts([vertex, leg])}" fill="none" {LINE_THIN}/>')
                out.append(f'<polyline points="{pts(ends)}" fill="none" {LINE_THIN} '
                           f'marker-start="url(#vdim)" marker-end="url(#vdim)"/>')
                mid = ends[len(ends) // 2]
                far = (vertex[0] + 1.6 * (mid[0] - vertex[0]),
                       vertex[1] + 1.6 * (mid[1] - vertex[1]))
                tx, ty = xy(far)
                # Room for the name: the arc's length, or three rows on a short one.
                out.append(_text(tx, ty + 4, dim_label(kind, label, letters, max(3 * ROW, size * scale))))
                continue
            if _prefix(kind, label) == "R":
                _leader(out, xy(roots[0]), xy(roots[1]),
                        dim_label(kind, label, letters, 6 * ROW))
                continue
            (x0, y0), (x1, y1) = xy(ends[0]), xy(ends[1])
            room = math.hypot(x1 - x0, y1 - y0) - 20
            _linear(out, [xy(p) for p in roots], [(x0, y0), (x1, y1)],
                    dim_label(kind, label, letters, room))
        if not single:
            tx, ty = xy(((boxes[name][0] + boxes[name][1]) / 2, ext[name][2]))
            out.append(_text(tx, ty + 17, VIEW_TITLES[name], size=11,
                             extra=' font-weight="700" letter-spacing="0.5"'))
    if not single:
        out.append(title_block(w - BORDER, h - BORDER, title or "", key or ""))
    out.append("</svg>")
    return "".join(out)


def iso_svg(shape, dims=(), letters=None, width=520.0, max_height=320.0, origin=(0.0, 0.0, 0.0),
            axes=ISO_AXES, note="", parts=(), hatch=(), cut=(), colours=()):
    """`shape` in isometric view from the front, right and above, drawn as
    the third angle views are: visible edges wide over faces lightly toned,
    `dims` dimensioned along the model's axes, and the local x, y and z
    axes beside it, the origin marked behind it all. Each of `dims` is (p1, p2, side, at, label[, along]): from
    p1 to p2 (model points), the dimension line `at` rows off towards
    `side` (a unit vector in the model); with `along` (a unit vector), only
    as far as p2 goes that way, each extension line from its own point.
    `axes` (u, v) see it from
    elsewhere, the light turned with them. `note` goes in a box below the
    drawing, on the right, clear of the axes. Each of `cut` is a cut face:
    (loops (model points), its outward normal, its colour (CSS) or None),
    filled, hatched even-odd and outlined thin, over the faces. With `colours`,
    each of the shape's solids in turn is toned in its colour (CSS)."""
    u, v = axes
    w = _cross(u, v)
    u0, v0 = ISO_AXES
    w0 = _cross(u0, v0)
    light_dir = ISO_LIGHT if axes == ISO_AXES else tuple(_dot(ISO_LIGHT, u0) * a + _dot(ISO_LIGHT, v0) * b + _dot(ISO_LIGHT, w0) * c
                  for a, b, c in zip(u, v, w))
    lnorm = math.sqrt(_dot(light_dir, light_dir))
    faces = []
    tol = 0.01 * shape.BoundBox.DiagonalLength
    for colour, piece in (zip(colours, shape.Solids) if colours else [("var(--panel)", shape)]):
        points, tris = piece.tessellate(tol)
        for i, j, k in tris:
            a, b, c = points[i], points[j], points[k]
            n = (b - a).cross(c - a)
            if n.Length < 1e-12:
                continue
            n = n / n.Length
            if _dot(n, w) <= 1e-9:
                continue                    # facing away
            light = max(0.0, _dot(n, light_dir) / lnorm)
            faces.append((_dot((a + b + c) / 3, w), round(4 * (1 - light)) * 5,
                          [(_dot(p, u), _dot(p, v)) for p in (a, b, c)], colour))
    faces.sort(key=lambda f: f[0])
    seen, _ = view_edges(shape, (u, v))
    proj = lambda p: (_dot(p, u), _dot(p, v))  # noqa: E731
    pad = 24.0

    def lay(step):
        out = []
        for p1, p2, side, at, label, *along in dims:
            off = tuple(s * at * step for s in side)
            if along:
                # Measured along that axis only: the line from p1's end on,
                # as far as p2 goes that way.
                a = along[0]
                t = sum((q - p) * c for p, q, c in zip(p1, p2, a))
                ends = [tuple(p + o for p, o in zip(p1, off)),
                        tuple(p + o + t * c for p, o, c in zip(p1, off, a))]
            else:
                ends = [tuple(a + o for a, o in zip(p, off)) for p in (p1, p2)]
            out.append(([proj(p1), proj(p2)], [proj(e) for e in ends], label))
        every = [p for _, _, tri, _ in faces for p in tri] + [(0.0, 0.0)]
        every += [proj(q) for part in (*parts, *hatch, *(lp for face, *_ in cut for lp in face)) for q in part]
        every += [q for _, ends, _ in out for q in ends]
        box = (min(p[0] for p in every), max(p[0] for p in every),
               min(p[1] for p in every), max(p[1] for p in every))
        margin = 2 * TEXT if dims else 0
        scale = min((width - 2 * pad - 2 * margin) / (box[1] - box[0]),
                    (max_height - 2 * pad - 2 * margin) / (box[3] - box[2]))
        return out, box, scale, margin
    placed, box, scale, _ = lay(0)
    placed, box, scale, margin = lay(ROW / scale)
    u_lo, u_hi, v_lo, v_hi = box
    left = 56.0                        # room for the axes
    W = (u_hi - u_lo) * scale + 2 * (pad + margin) + left
    H = (v_hi - v_lo) * scale + 2 * (pad + margin)

    def xy(p):
        return left + pad + margin + (p[0] - u_lo) * scale, pad + margin + (v_hi - p[1]) * scale
    box = note_box(note, W, H, origin=xy(proj(origin))) if note else ""
    if note:
        H += _note_height(note, W) + 8

    def pts(ps):
        return " ".join(f"{x:.2f},{y:.2f}" for x, y in map(xy, ps))
    out = [f'<svg viewBox="0 0 {W:.0f} {H:.0f}" width="{W:.0f}" role="img" '
           f'aria-label="isometric view">',
           f'<defs>{_arrow("vdim")}{_arrow("iso", "var(--axis)")}</defs>',
           # The origin first, behind everything, as on the third angle views.
           origin_symbol(*xy(proj(origin)))]
    for _, shade, tri, colour in faces:
        fill = f"color-mix(in srgb, var(--fg) {shade}%, {colour})"
        out.append(f'<polygon points="{pts(tri)}" style="fill:{fill};stroke:{fill}" '
                   f'stroke-width="0.8" stroke-linejoin="round"/>')
    for e in seen:
        out.append(f'<polyline points="{pts(e)}" fill="none" {LINE_VISIBLE}/>')
    # Areas cross hatched (a cut face, say), outlined thin.
    for area in hatch:
        flat = [xy(proj(q)) for q in area]
        out.append(cross_hatch(flat))
        out.append(f'<polygon points="{" ".join(f"{x:.2f},{y:.2f}" for x, y in flat)}" fill="none" '
                   f'{LINE_THIN}/>')
    # Cut faces, filled (over the faces, which sorting by depth may leave
    # showing through), hatched across all their loops, outlined thin.
    for face, normal, colour in cut:
        loops = [[xy(proj(q)) for q in lp] for lp in face]
        shade = round(4 * (1 - max(0.0, _dot(normal, light_dir) / lnorm))) * 5
        fill = f"color-mix(in srgb, var(--fg) {shade}%, {colour or 'var(--panel)'})"
        d = " ".join("M " + " L ".join(f"{x:.2f} {y:.2f}" for x, y in lp) + " Z" for lp in loops)
        out.append(f'<path d="{d}" fill-rule="evenodd" style="fill:{fill}"/>')
        out.append(hatch_loops(loops))
        for flat in loops:
            out.append(f'<polygon points="{" ".join(f"{x:.2f},{y:.2f}" for x, y in flat)}" fill="none" '
                       f'{LINE_THIN}/>')
    # Outlines of other things (the surfaces a part meets, say) in phantom lines.
    for part in parts:
        out.append(f'<polyline points="{pts([proj(q) for q in part])}" fill="none" {LINE_PART}/>')
    for roots, ends, label in placed:
        (x0, y0), (x1, y1) = xy(ends[0]), xy(ends[1])
        _linear(out, [xy(p) for p in roots], [(x0, y0), (x1, y1)],
                dim_label("u", label, letters, math.hypot(x1 - x0, y1 - y0) - 20))
    # The note last, its leader over the part.
    out.append(box)
    # The axes' directions beside the drawing.
    ox, oy = 32.0, H - 34.0
    for name, e in (("x", (1, 0, 0)), ("y", (0, 1, 0)), ("z", (0, 0, 1))):
        tx, ty = ox + 30 * _dot(e, u), oy - 30 * _dot(e, v)
        out.append(f'<path d="M {ox:.2f} {oy:.2f} L {tx:.2f} {ty:.2f}" stroke="var(--axis)" '
                   f'stroke-width="0.8" marker-end="url(#iso)"/>')
        dx, dy = tx - ox, ty - oy
        k = 9 / max(math.hypot(dx, dy), 1e-9)
        out.append(f'<text x="{tx + dx * k:.2f}" y="{ty + dy * k + 4:.2f}" text-anchor="middle" '
                   f'font-size="11" font-style="italic" {FONT} fill="var(--axis)">{name}</text>')
    out.append("</svg>")
    return "".join(out)


NOTE_ADVANCE = (  # ' ' to '~', per 1000 em: Helvetica's (and Arial's, Liberation Sans's)
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667,
    611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500,
    222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
)
NOTE_PAD = 6.0      # a note's box round its text, each side (px)
NOTE_LINE = 14.0    # a note's line pitch (px)


def _note_width(text):
    """A note's line width (px), from the sans fonts' advances, so its box
    borders it closely."""
    return TEXT * sum(NOTE_ADVANCE[ord(c) - 32] if " " <= c <= "~" else 556 for c in text) / 1000


def _note_lines(note, width):
    """`note` broken between words into lines that fit a box of at most
    half the drawing's `width` (and at least 180 px)."""
    room = max(180.0, width / 2) - 2 * NOTE_PAD
    lines, line = [], ""
    for word in note.split():
        if line and _note_width(f"{line} {word}") > room:
            lines.append(line)
            line = word
        else:
            line = f"{line} {word}".strip()
    return lines + [line] if line else lines


def _note_height(note, width):
    """A note's box's height: the padding over the capitals and under the
    descenders, and the lines between."""
    return 2 * NOTE_PAD + 0.93 * TEXT + NOTE_LINE * (len(_note_lines(note, width)) - 1)


def note_box(note, width, top, origin=None):
    """A note in a thin box bordering its text, its top `top` px down, its
    right edge in from the drawing's right one (`width`), as a drawing's
    general notes go; with `origin` (x, y on the drawing), a leader from
    the box's top to the origin symbol."""
    lines = _note_lines(note, width)
    bw = max(_note_width(line) for line in lines) + 2 * NOTE_PAD
    bx, h = width - 8 - bw, _note_height(note, width)
    out = [f'<rect x="{bx:.2f}" y="{top:.2f}" width="{bw:.2f}" height="{h:.2f}" fill="none" '
           f'stroke="var(--fg)" stroke-width="0.6"/>']
    out += [_text(bx + NOTE_PAD, top + NOTE_PAD + 0.72 * TEXT + NOTE_LINE * i, line, anchor="start")
            for i, line in enumerate(lines)]
    if origin is not None:
        ox, oy = origin
        sx = min(max(ox, bx + NOTE_PAD), bx + bw - NOTE_PAD)
        d = max(math.hypot(ox - sx, oy - top), 1e-9)
        k = (d - ORIGIN_R - 1) / d          # the arrow's tip on the symbol's edge
        out.append(f'<path d="M {sx:.2f} {top:.2f} L {sx + (ox - sx) * k:.2f} {top + (oy - top) * k:.2f}" '
                   f'{LINE_THIN} fill="none" marker-end="url(#vdim)"/>')
    return "".join(out)


HATCH = 4.0    # between hatching lines (px)


def cross_hatch(poly, step=HATCH):
    """Thin lines at 45 degrees both ways across convex polygon `poly` (px),
    `step` apart: a section's hatching (ISO 128-50)."""
    out = []
    n = len(poly)
    for nx, ny in ((0.7071, 0.7071), (0.7071, -0.7071)):
        cs = [nx * x + ny * y for x, y in poly]
        c = min(cs) + step / 2
        while c < max(cs):
            hits = []
            for i in range(n):
                (x0, y0), (x1, y1) = poly[i], poly[(i + 1) % n]
                c0, c1 = cs[i], cs[(i + 1) % n]
                if (c0 - c) * (c1 - c) <= 0 and c0 != c1:
                    t = (c - c0) / (c1 - c0)
                    hits.append((x0 + t * (x1 - x0), y0 + t * (y1 - y0)))
            if len(hits) >= 2:
                hits.sort(key=lambda p: p[0] * ny - p[1] * nx)
                (ax, ay), (bx, by) = hits[0], hits[-1]
                out.append(f"M {ax:.2f} {ay:.2f} L {bx:.2f} {by:.2f}")
            c += step
    return f'<path d="{" ".join(out)}" fill="none" stroke="var(--fg)" stroke-width="0.4"/>' if out else ""


def hatch_loops(loops, step=HATCH):
    """Thin lines at 45 degrees both ways across the area inside `loops`
    (px; even-odd, so holes and concave outlines too), `step` apart on lines
    common to the drawing: a section's hatching (ISO 128-50)."""
    out = []
    for nx, ny in ((0.7071, 0.7071), (0.7071, -0.7071)):
        cs = [[nx * x + ny * y for x, y in lp] for lp in loops]
        every = [c for lc in cs for c in lc]
        if not every:
            continue
        k = math.floor(min(every) / step) + 1
        while k * step < max(every):
            c = k * step
            hits = []
            for lp, lc in zip(loops, cs):
                for i in range(len(lp)):
                    (x0, y0), (x1, y1) = lp[i - 1], lp[i]
                    c0, c1 = lc[i - 1], lc[i]
                    if (c0 < c) != (c1 < c):
                        t = (c - c0) / (c1 - c0)
                        hits.append((x0 + t * (x1 - x0), y0 + t * (y1 - y0)))
            hits.sort(key=lambda p: p[0] * ny - p[1] * nx)
            for (ax, ay), (bx, by) in zip(hits[::2], hits[1::2]):
                out.append(f"M {ax:.2f} {ay:.2f} L {bx:.2f} {by:.2f}")
            k += 1
    return f'<path d="{" ".join(out)}" fill="none" stroke="var(--fg)" stroke-width="0.4"/>' if out else ""


def clip_loop(loop, keep):
    """The part of closed `loop` where `keep(p)` >= 0 (Sutherland-Hodgman);
    where a concave loop crosses back, joined along the line, which even-odd
    hatching passes over."""
    out = []
    for i in range(len(loop)):
        a, b = loop[i - 1], loop[i]
        ka, kb = keep(a), keep(b)
        if (ka >= 0) != (kb >= 0):
            t = ka / (ka - kb)
            out.append(tuple(p + t * (q - p) for p, q in zip(a, b)))
        if kb >= 0:
            out.append(b)
    return out if len(out) >= 3 else None


# The parts of a cutaway, each toned in its colour (CSS, from the theme so it
# holds in the dark), and the colour's name.
PART_COLOURS = (("var(--solid)", "blue"), ("var(--mate)", "orange"),
                ("color-mix(in srgb, var(--axis) 45%, var(--panel))", "red"),
                ("color-mix(in srgb, #3c9a5f 45%, var(--panel))", "green"),
                ("color-mix(in srgb, #8a63c9 45%, var(--panel))", "purple"),
                ("color-mix(in srgb, var(--muted) 45%, var(--panel))", "grey"))


def cutaway_figure(cls, env, sheet, shape):
    """The part in isometric at the defaults, enlarged, its front right
    quarter (beyond `section_cutaway`'s x, in front of its y) cut away, the
    cut faces hatched."""
    x0, y0 = (value(sheet, expand(e, env)) for e in cls.section_cutaway)
    bb = shape.BoundBox
    big = bb.DiagonalLength + 1
    box = Part.makeBox(bb.XMax - x0 + big, y0 - bb.YMin + big, bb.ZLength + 2 * big,
                       App.Vector(x0, bb.YMin - big, bb.ZMin - big))
    cut = Part.makeCompound([s.cut(box) for s in shape.Solids])
    # A name for each solid, in order; solids of the same name are one part,
    # in one colour.
    names = cls.section_cutaway_parts
    parts = list(dict.fromkeys(names))
    colours = [PART_COLOURS[parts.index(n)][0] for n in names]
    faces = []
    # Each solid's cut on each plane: x = x0 facing +x, y = y0 facing -y.
    for axis, normal, at, keep in ((0, (1, 0, 0), x0, lambda p: y0 - p[1]),
                                   (1, (0, -1, 0), y0, lambda p: p[0] - x0)):
        for i, solid in enumerate(shape.Solids):
            plane = App.Vector(*(1 if k == axis else 0 for k in range(3)))
            loops = [lp for w in solid.slice(plane, at)
                     if (lp := clip_loop([(q.x, q.y, q.z) for q in w.discretize(Deflection=0.01)], keep))]
            if loops:
                faces.append((loops, normal, colours[i] if i < len(colours) else None))
    svg = iso_svg(cut, (), None, origin=page_origin(cls, None, lambda p: tuple(value(sheet, expand(c, env)) for c in p)),
                  cut=faces, colours=colours)
    coloured = ", ".join(f"{n} {c}" for n, (_, c) in zip(parts, PART_COLOURS))
    coloured = f"each part in its own colour ({coloured}), " if names else ""
    svg = re.sub(r'^(<svg [^>]*?width=")([\d.]+)"', lambda m: f'{m[1]}{2 * float(m[2]):.0f}"', svg, count=1)
    return (f"<p></p><figure>{svg}<figcaption>Isometric view at the defaults, from the front, right and "
            f"above, enlarged, the front right quarter (x &gt; {num(x0)}, y &lt; {num(y0)}) cut away: "
            f"{coloured}the cut faces hatched, the origin marked, the local x, y and z axes beside it."
            "</figcaption></figure>")


def iso_dim_at(d, pt):
    """An `iso` declaration (p1, p2, side, at, label[, along]) at values: the
    points by `pt`, the side (and the axis it's measured along) as vectors."""
    p1, p2, side, at, label, *along = d
    return (pt(p1), pt(p2), SIDES[side], at, label) + tuple(SIDES[a] for a in along)


SIDES = {"+x": (1, 0, 0), "-x": (-1, 0, 0), "+y": (0, 1, 0), "-y": (0, -1, 0),
         "+z": (0, 0, 1), "-z": (0, 0, -1),
         # Out from a round part's left silhouette, as the isometric view sees it.
         "-x-y": (-0.7071, -0.7071, 0)}


def page_letters(cls):
    """Each dimensioned parameter's reference letter: the isometric view's
    first, then the third angle views'."""
    names = ([label for *_, label in cls.iso] + [label for *_, label in cls.views]
             + [label for _, views in cls.variant_views for *_, label in views]
             + (["start_angle", "stop_angle"] if cls.sector_example else [])
             + ([label for *_, label in cls.detail_view[1]] if cls.detail_view else [])
             + ([label for *_, label in cls.detail_iso[2]] if cls.detail_iso else [])
             + [label for _, _, dims, *_ in cls.part_isos for *_, label in dims])
    return letters_for(list(dict.fromkeys(n for n in names if n)))


def _ref_table(cls, names, letters, ev):
    """The dimensioned parameters: name, default and description. A parameter
    the figure labels by its letter (`LETTERED`) has the letter after its name,
    in brackets."""
    notes = {p.name: p.note for p in cls.params}
    notes.update((n, note) for n, _, note in cls.fixed + cls.derived)
    rows = [(f"<code>{esc(n)}</code>" + (f" ({letters[n]})" if n in LETTERED else ""),
             num(ev(n)), esc(notes.get(n, ""))) for n in names]
    return table(("Name", "Default", "Description"), rows, num_cols=(1,))


def iso_section(cls, env, sheet, shape):
    """The isometric view, dimensioned with the first order parameters
    (`iso`)."""
    ev = lambda e: value(sheet, expand(e, env))  # noqa: E731
    pt = lambda p: tuple(ev(c) for c in p)  # noqa: E731
    letters = page_letters(cls)
    dims = [iso_dim_at(d, pt) for d in cls.iso]
    LETTERED.clear()
    axes, seen_from, _ = ISO_VIEWS[cls.iso_side]
    svg = iso_svg(shape, dims, letters, origin=page_origin(cls, None, pt), axes=axes)
    PAGE_LETTERED.update(LETTERED)
    if not cls.iso:
        return ("<h2>Isometric View</h2>"
                f"<figure>{svg}<figcaption>Isometric view at the defaults, {seen_from}: the origin "
                "ringed, the local x, y and z axes beside it.</figcaption></figure>")
    return ("<h2>Isometric View</h2>"
            f"<figure>{svg}<figcaption>Isometric view at the defaults, {seen_from}, dimensioned "
            "with the first order parameters: the origin ringed, the local x, y and z axes beside "
            "it.</figcaption></figure>")


def part_iso_section(cls, env, sheet, shape, title, names, iso, side="+x-y"):
    """Only the solids `names` names (as `section_cutaway_parts` names each
    solid) in isometric at the defaults, seen from `side`, dimensioned with
    `iso`."""
    ev = lambda e: value(sheet, expand(e, env))  # noqa: E731
    pt = lambda p: tuple(ev(c) for c in p)  # noqa: E731
    keep = [s for s, n in zip(shape.Solids, cls.section_cutaway_parts) if n in names]
    LETTERED.clear()
    axes, seen_from, _ = ISO_VIEWS[side]
    svg = iso_svg(Part.makeCompound(keep), [iso_dim_at(d, pt) for d in iso], page_letters(cls),
                  origin=page_origin(cls, None, pt), axes=axes)
    PAGE_LETTERED.update(LETTERED)
    return (f"<h2>Isometric View, {esc(title)}</h2>"
            f"<figure>{svg}<figcaption>Isometric view of the {esc(title.lower())} alone, at the defaults, "
            f"{seen_from}: the origin ringed, the local x, y and z axes beside it."
            "</figcaption></figure>")


def detail_iso_section(cls, key):
    """A piece of the part in isometric, enlarged, at `detail_iso`'s values
    and from its side, dimensioned."""
    values, side, iso = cls.detail_iso
    doc = App.newDocument(f"docs_{key}_detail_iso")
    try:
        sheet = parameter_sheet(doc)
        env = cls.bind(sheet, **values)
        doc.recompute()
        shape = cls.build(doc, "Part", sheet, env)
        doc.recompute()
        ev = lambda e: value(sheet, expand(e, env))  # noqa: E731
        pt = lambda p: tuple(ev(c) for c in p)  # noqa: E731
        dims = [iso_dim_at(d, pt) for d in iso]
        axes, seen_from, modified = ISO_VIEWS[side]
        LETTERED.clear()
        parts = [[pt(q) for q in part] for part in cls.detail_iso_parts]
        hatch = [[pt(q) for q in area] for area in cls.detail_iso_hatch]
        svg = iso_svg(shape.Shape, dims, page_letters(cls), origin=page_origin(cls, None, pt), axes=axes,
                      note=cls.detail_iso_note, parts=parts, hatch=hatch)
        PAGE_LETTERED.update(LETTERED)
    finally:
        App.closeDocument(doc.Name)
    # Shown at twice the size: the same drawing, scaled up on the page.
    svg = re.sub(r'^(<svg [^>]*?width=")([\d.]+)"', lambda m: f'{m[1]}{2 * float(m[2]):.0f}"', svg, count=1)
    shown = ", ".join(f"<code>{n}</code> {esc(v)}" for n, v in values.items())
    title = "Modified Isometric" if modified else "Isometric"
    why = f" {cls.detail_iso_why}" if cls.detail_iso_why else ""
    return (f"<h2>{title} View, Enlarged</h2><figure>{svg}<figcaption>{title.capitalize()} view at "
            f"{shown}, {seen_from}: the origin marked, the local x, y and z axes beside it.{why}"
            f"</figcaption></figure>")


def page_origin(cls, variant, pt):
    """Where the page shows the origin: `page_origin`'s point for the
    variant (None: at the defaults), evaluated by `pt`, else (0, 0, 0)."""
    at = dict(cls.page_origin).get(variant) or dict(cls.page_origin).get(None)
    return pt(at) if at else (0.0, 0.0, 0.0)


def views_section(cls, env, sheet, shape, key, views=None, variant=None):
    """The views in third angle projection, dimensioned with the
    parameters they show: `cls.views`, or `views` for the variant named
    `variant`."""
    views = cls.views if views is None else views
    ev = lambda e: value(sheet, expand(e, env))  # noqa: E731
    pt = lambda p: tuple(ev(c) for c in p)  # noqa: E731
    dims = [(view, kind, pt(p1),
             tuple(map(pt, p2)) if kind in ("angle", "part") else pt(p2) if p2 else None, at, label)
            for view, kind, p1, p2, at, label in views]
    letters = page_letters(cls)
    LETTERED.clear()
    origin = page_origin(cls, variant, pt)  # always shown
    svg = views_svg(shape, dims, letters=letters, key=key, origin=origin,
                    title=f"{cls.title}: {variant}" if variant else cls.title)
    PAGE_LETTERED.update(LETTERED)
    heading = f"3rd Angle View: {esc(variant)}" if variant else "3rd Angle View"
    return f"<h2>{heading}</h2><figure>{svg}</figure>", signoff.fingerprint(svg)


def detail_section(cls, key):
    """The top view on its own, enlarged, at `detail_view`'s values, with its
    dimensions and adjacent parts. The section and the drawing's fingerprint."""
    values, views = cls.detail_view
    doc = App.newDocument(f"docs_{key}_detail")
    try:
        sheet = parameter_sheet(doc)
        env = cls.bind(sheet, **values)
        doc.recompute()
        shape = cls.build(doc, "Part", sheet, env)
        doc.recompute()
        ev = lambda e: value(sheet, expand(e, env))  # noqa: E731
        pt = lambda p: tuple(ev(c) for c in p)  # noqa: E731
        dims = [(view, kind, pt(p1), tuple(map(pt, p2)) if kind in ("angle", "part")
                 else pt(p2) if p2 else None, at, label)
                for view, kind, p1, p2, at, label in views]
        LETTERED.clear()
        svg = views_svg(shape.Shape, dims, letters=page_letters(cls), only=["top"],
                        origin=page_origin(cls, None, pt), shade=True)
        # Shown at twice the size: the same drawing, scaled up on the page.
        svg = re.sub(r'^(<svg [^>]*?width=")([\d.]+)"', lambda m: f'{m[1]}{2 * float(m[2]):.0f}"', svg, count=1)
        PAGE_LETTERED.update(LETTERED)
    finally:
        App.closeDocument(doc.Name)
    shown = ", ".join(f"<code>{n}</code> {esc(v)}" for n, v in values.items())
    html = (f"<h2>Top View, Enlarged</h2><figure>{svg}<figcaption>The section, from above, at "
            f"{shown}: the panels in place, broken off, in phantom lines.</figcaption></figure>")
    return html, signoff.fingerprint(svg)


def sector_section(cls, key):
    """The top view at `sector_example`'s values, `start_angle` and
    `stop_angle` dimensioned from +x."""
    values, radius = cls.sector_example
    doc = App.newDocument(f"docs_{key}_sector")
    try:
        sheet = parameter_sheet(doc)
        env = cls.bind(sheet, **values)
        doc.recompute()
        shape = cls.build(doc, "Part", sheet, env)
        doc.recompute()
        ev = lambda e: value(sheet, expand(e, env))  # noqa: E731
        r = ev(radius)
        ray = lambda a: (r * math.cos(math.radians(a)), r * math.sin(math.radians(a)), 0.0)  # noqa: E731
        dims = [("top", "angle", (0.0, 0.0, 0.0), (ray(0), ray(ev(name))), at, name)
                for name, at in (("start_angle", 6), ("stop_angle", 3))]
        LETTERED.clear()
        svg = views_svg(shape.Shape, dims, letters=page_letters(cls), only=["top"])
        PAGE_LETTERED.update(LETTERED)
    finally:
        App.closeDocument(doc.Name)
    shown = ", ".join(f"<code>{n}</code> {esc(v)}" for n, v in values.items())
    return f"<h2>Sector</h2><figure>{svg}<figcaption>Top view at {shown}.</figcaption></figure>"


def approve(html, status, rec):
    """The title block's approval filled in: who approved the drawing and
    when, or that it isn't (or is no longer) approved."""
    m = re.search(r'<g class="approval" data-x="([\d.]+)" data-y="([\d.]+)"></g>', html)
    if not m:
        return html
    text = f"APPROVED {signoff.signed_as(rec)}".replace("\n", "; ") if status == "signed" else "NOT APPROVED"
    filled = f'<g class="approval">{_text(float(m[1]), float(m[2]), text, anchor="start", size=9)}</g>'
    return html[:m.start()] + filled + html[m.end():]


def signoff_section(key, fingerprints, development=False):
    """The page's sign-off: its document's and drawing's, from signoff.json
    (for a page in development, that it isn't ready)."""
    ledger = signoff.load()
    rows = []
    for item in signoff.ITEMS:
        status, rec = signoff.state(ledger, key, item, fingerprints.get(item))
        if status is not None:
            # A line for each signature.
            rows.append((item.capitalize(), esc(signoff.label(status, rec, development)).replace("\n", "<br>")))
    return "<h2>Sign-off</h2>" + table(("", "signed off"), rows)


def shape_section(cls, env, sheet, shape, plan=True):
    """Any other primitive: plan view and section of the built shape; with
    `plan` False, the section(s) alone."""

    groups = []                       # each solid's top face(s), filled
    for solid in shape.Solids:
        z_top = solid.BoundBox.ZMax
        groups.append([[(x, y) for x, y, _ in w.discretize(Deflection=0.01)]
                       for f in solid.Faces
                       if abs(f.BoundBox.ZMin - z_top) < 1e-6
                       and abs(f.BoundBox.ZMax - z_top) < 1e-6
                       for w in f.Wires])
    lines = []
    for e in shape.Edges:
        pts = [(x, y) for x, y, _ in _polyline(e)]
        span = max(abs(pts[0][0] - p[0]) + abs(pts[0][1] - p[1]) for p in pts)
        if span > 1e-6:
            lines.append(pts)

    # A cutaway on its own unless planes are asked for too.
    planes = cls.section_y or (() if cls.section_cutaway else (None,))
    if isinstance(planes, str):
        planes = (planes,)
    out = ["<h2>Shape</h2>",
           f"<figure>{shape_svg(groups, lines)}<figcaption>Plan view from "
           f"above at the defaults: each solid's top face, with every edge "
           f"below it drawn thin.</figcaption></figure>"] if plan else ["<h2>Section</h2>"]
    if cls.front_view:
        dims = [(axis, value(sheet, expand(lo, env)), value(sheet, expand(hi, env)), row)
                for axis, lo, hi, row in cls.front_dims]
        out.append(f"<p></p><figure>{front_svg(shape, dims)}<figcaption>Front view at "
                   f"the defaults, the whole shape seen from +x with y across and "
                   f"z up: hidden edges dashed"
                   f"{', main dimensions in mm' if dims else ''}.</figcaption></figure>")
    for plane in planes:
        y_cut = (value(sheet, expand(plane, env)) if plane
                 else shape.BoundBox.Center.y)
        cut = [[[(x, z) for x, _, z in w.discretize(Deflection=0.01)]
                for w in solid.slice(App.Vector(0, 1, 0), y_cut)]
               for solid in shape.Solids]
        out.append(f"<p></p><figure>{shape_svg([g for g in cut if g], [])}"
                   f"<figcaption>Section at y = {num(y_cut)}"
                   f"{f' (<code>{esc(plane)}</code>)' if plane else ''}, "
                   f"looking along +y.</figcaption></figure>")
    if cls.section_cutaway:
        out.append(cutaway_figure(cls, env, sheet, shape))
    return "".join(out)


def objects_note(cls, key):
    tag = f"tagged <code>PrimlibPrimitive = \"{key}\"</code>"
    if issubclass(cls, Revolved):
        made = ("a sketch <code>&lt;name&gt;_sketch</code> whose vertex <i>i</i> "
                "is held by constraints <code>r<i>i</i></code> and "
                "<code>z<i>i</i></code>, and the <code>Part::Revolution</code> "
                f"<code>&lt;name&gt;</code>, {tag}")
    else:
        made = (f"the hidden helper objects described above, and the result "
                f"<code>&lt;name&gt;</code>, {tag}")
    return (f"<p>Objects created: the spreadsheet rows, {made}. They are plain "
            "FreeCAD objects: the saved file does not need primlib.</p>")


def render(key, cls):
    doc = App.newDocument(f"docs_{key}")
    sheet = parameter_sheet(doc)
    env = cls.bind(sheet)
    doc.recompute()
    ev = lambda e: value(sheet, expand(e, env))  # noqa: E731

    desc = "".join(f"<p>{prose(par)}</p>"
                   for par in (cls.intro or inspect.getdoc(cls)).split("\n\n"))
    body = [f"<h1>{esc(cls.title)}</h1>",
            f"<p class=\"sub\"><code>primlib/primitives/{key}.py</code> · "
            f"class <code>{cls.__name__}</code> · "
            f"<a href=\"../../index.html\">all primitives</a></p>", desc]

    shape = None
    drawings = []   # (index in body, fingerprint) of each drawing
    PAGE_LETTERED.clear()
    if not issubclass(cls, Revolved) or cls.views or cls.variant_views:
        shape = cls.build(doc, "Part", sheet, env)
        doc.recompute()
        shape = shape.Shape
        if cls.views or cls.variant_views:
            body.append(iso_section(cls, env, sheet, shape))
            for title, names, iso, *side in cls.part_isos:
                body.append(part_iso_section(cls, env, sheet, shape, title, names, iso, *side))
        if cls.views:
            drawing_html, fp = views_section(cls, env, sheet, shape, key)
            drawings.append((len(body), fp))
            body.append(drawing_html)
        values_of = dict(cls.variants)
        for i, (label, views) in enumerate(cls.variant_views):
            vsheet = parameter_sheet(doc, f"Drawing{i}")
            venv = cls.bind(vsheet, **values_of[label])
            doc.recompute()
            vpart = cls.build(doc, f"Drawn{i}", vsheet, venv)
            doc.recompute()
            drawing_html, fp = views_section(cls, venv, vsheet, vpart.Shape, key, views, label)
            drawings.append((len(body), fp))
            body.append(drawing_html)
        if cls.detail_view:
            drawing_html, fp = detail_section(cls, key)
            drawings.append((len(body), fp))
            body.append(drawing_html)
        if cls.detail_iso:
            body.append(detail_iso_section(cls, key))
        if cls.sector_example:
            body.append(sector_section(cls, key))

    if cls.fixed:
        body.append("<h2>Fixed parameters</h2><p>These define the part. They aren't for "
                    "changing, and are read only on the sheet.</p>")
        body.append(table(("name", "value", "note"),
                          [(f"<code>{esc(n)}</code>", num(ev(n)), esc(note))
                           for n, _, note in cls.fixed], num_cols=(1,)))
        body.append("<h2>Variable parameters</h2>")
    else:
        body.append("<h2>Parameter reference</h2>")
    # Under "Variable parameters", a group called that needs no heading of its own.
    heading = {names[0]: h for h, names in cls.groups if not (cls.fixed and h == "Variable")}
    letters = page_letters(cls)

    def named(n):
        """A name as code, with its letter if a drawing labels it by that."""
        return f"<code>{esc(n)}</code>" + (f" ({letters[n]})" if n in PAGE_LETTERED else "")

    rows = []
    for p in cls.params:
        if p.name in heading:
            rows.append((f"<b>{esc(heading[p.name])}</b>", "", ""))
        rows.append((named(p.name), f"<code>{esc(p.default)}</code>",
                     esc(cls.page_notes.get(p.name, p.note))))
    body.append(table(("name", "default", "note"), rows))

    # The drawing straight after the parameters it shows.
    if issubclass(cls, Revolved):
        body.append(profile_section(cls, env, sheet))
        if cls.section_cutaway and shape is not None:
            body.append("<h2>Section</h2>" + cutaway_figure(cls, env, sheet, shape))
    else:
        if cls.shape_on_page:
            body.append(shape_section(cls, env, sheet, shape))
        elif cls.section_on_page:
            body.append(shape_section(cls, env, sheet, shape, plan=False))
        prims = available()
        for key_, note in cls.fits:
            body.append(slide_fit_section(cls, env, sheet, shape, key_, note, prims))

    if cls.derived and cls.derived_on_page:
        body.append("<h2>Derived values</h2><p>Expanded inline into the "
                    "object expressions; values shown at the defaults.</p>")
        body.append(table(("name", "expression", "value", "note"),
                          [(named(n), f"<code>{esc(e)}</code>", num(ev(n)),
                            esc(cls.page_notes.get(n, note)))
                           for n, e, note in cls.derived if n not in cls.page_hidden], num_cols=(2,)))

    if cls.checks:
        body.append("<h2>Valid range</h2><p>Checked when the primitive is "
                    "built; later edits to the sheet are not checked.</p>")
        body.append(table(("must be > 0", "otherwise"),
                          [(check_expr(e), esc(m)) for e, m in cls.checks]))

    name = cls.__name__
    args = ", ".join(f"{p.name}={p.default!r}" for p in cls.params[:2])
    aliases = ", ".join(f"{name}_{p.name}" for p in cls.params[:2])
    body.append("<h2>FreeCAD</h2>")
    body.append(f"""<pre><code>import primlib
# appended to the document's Params sheet under "{name}: {esc(cls.title)}",
# aliases {aliases}, ...
obj = primlib.make("{key}", doc, "{name}")
obj = primlib.make("{key}", doc, "{name}", {esc(args)})   # starting values

# into another sheet, or with plain shared aliases ({cls.params[0].name}, ...)
obj = primlib.make("{key}", doc, "{name}", sheet=sheet)
obj = primlib.make("{key}", doc, "{name}", prefix="")

# or drive params from expressions you already have
obj = primlib.make("{key}", doc, "{name}", sheet=sheet,
                 bind={{"{cls.params[0].name}": "MyAlias * 2"}})</code></pre>""")
    body.append(
        "<p>In the FreeCAD GUI: the <b>primlib</b> workbench has a button "
        f"for <b>{esc(cls.title)}</b>. Its parameters are appended to the "
        "document's <code>Params</code> sheet under a title row, or to the "
        "selected spreadsheet if one is selected.</p>"
        + objects_note(cls, key))
    body.append(prim_sections(key, cls, sheet, env, doc, shape))
    App.closeDocument(doc.Name)
    # Names as the page shows them (`page_names`), ahead of the code.
    for old, new in cls.page_names.items():
        word = re.compile(rf"(?<![A-Za-z0-9]){re.escape(old)}(?![A-Za-z0-9])")
        body = [word.sub(new, b) for b in body]
    # Notes from review, as written (after the renaming: they may name what's
    # to be renamed), just above the sign-off.
    if cls.review_notes:
        body.append("<h2>Notes</h2>" + "".join(f"<p>{prose(n)}</p>" for n in cls.review_notes))
    # Signed off as two: the document (the page but its drawings) and the
    # drawing (all of them, as one).
    at = {i for i, _ in drawings}
    drawing = (drawings[0][1] if len(drawings) == 1 else
               signoff.fingerprint("".join(fp for _, fp in drawings)) if drawings else None)
    fingerprints = {"document": signoff.fingerprint("".join(b for i, b in enumerate(body) if i not in at)),
                    "drawing": drawing}
    state = signoff.state(signoff.load(), key, "drawing", drawing)
    for i in at:
        body[i] = approve(body[i], *state)
    body.append(signoff_section(key, fingerprints, cls.in_development))
    return page(f"{cls.title} — primlib", signoff.mark(fingerprints, cls.in_development) + "".join(body))


def prim_value(cls, sheet, env, name):
    """A parameter's value at the defaults, as a .prim file writes it: a
    number, or text for a text parameter."""
    try:
        v = value(sheet, expand(name, env))
    except Exception:  # noqa: BLE001 -- a text cell isn't a number
        return json.dumps(str(value_str(sheet, expand(name, env))))
    return str(int(v)) if v == int(v) else num(v)


def plural(title):
    """A title's lower-case plural: boxes, pins."""
    t = title.lower()
    return t + ("es" if t.endswith(("s", "x", "z", "ch", "sh")) else "s")


def prim_sections(key, cls, sheet, env, doc, shape):
    """The part as a .prim file, and in a recipe file (docs/FORMAT.md).
    Nothing for a primitive that doesn't export."""
    try:
        prim_export(key, {})
    except Exception:  # noqa: BLE001 -- PrimError, or a definition it can't write
        return ""
    # A text default ('48) is text, whatever the spreadsheet makes of it.
    values = [(p.name, json.dumps(p.default[1:]) if p.default.startswith("'")
               else prim_value(cls, sheet, env, p.name)) for p in cls.params]
    params = ",\n".join(f'    "{n}": {v}' for n, v in values)
    # Two side by side, apart by the part's own length along x and a gap.
    if shape is None:
        made = [o.Shape for o in doc.Objects
                if getattr(o, "PrimlibPrimitive", None) == key and hasattr(o, "Shape")]
        shape = made[-1] if made else None
    box = shape.BoundBox if shape is not None and not shape.isNull() else None
    if box is not None and box.isValid():
        size = box.XLength
    elif issubclass(cls, Revolved):
        size = 2 * max(r for r, _ in numeric_profile(cls, sheet, env))
    else:
        size = 90
    spacing = int(math.ceil(size / 10) * 10 + 10)
    prim = (f'{{\n  "format": "primlib.prim",\n  "version": "0.1",\n  "primitive": "{key}",\n'
            f'  "title": {json.dumps(cls.title)},\n  "params": {{\n{params}\n  }}\n}}')
    recipe = (f'{{\n  "format": "primlib.prim",\n  "version": "0.1",\n  "kind": "assembly",\n'
              f'  "primitive": "{key}_pair",\n  "title": {json.dumps("Two " + plural(cls.title))},\n'
              f'  "params": {{\n{params},\n    "spacing": {spacing}\n  }},\n'
              f'  "parts": [\n    {{"name": "{key}", "primitive": "{key}"}}\n  ],\n'
              f'  "place": [\n'
              f'    {{"id": 0, "op": "instance", "name": "First", "part": "{key}", '
              f'"at": ["0", "0", "0"], "turn": []}},\n'
              f'    {{"id": 1, "op": "instance", "name": "Second", "part": "{key}", '
              f'"at": ["spacing", "0", "0"], "turn": []}},\n'
              f'    {{"id": 2, "op": "group", "name": "pair", "of": [0, 1]}}\n  ]\n}}')
    return ("<h2>prim format</h2>"
            f"<pre><code>{esc(prim)}</code></pre>"
            "<h2>In a recipe</h2>"
            f"<pre><code>{esc(recipe)}</code></pre>")


# ------------------------------------------------------------------ paths

PATH_G, PATH_E = "0.2", "0.5"   # the slot's clearance and the lead-in drawn on a path's page


def loops_svg(layers, window=None, width=640.0, notes=()):
    """Loops in (u, v), v up: `layers` of (loops, fill, stroke, dashed),
    drawn in order; a fill of "none" draws them as open lines. `window` (u0, u1, v0, v1) shows only
    that region, larger. `notes` are (u, v, text) labels."""
    pts = [p for loops, *_ in layers for loop in loops for p in loop]
    if window:
        u_lo, u_hi, v_lo, v_hi = window
    else:
        u_lo, u_hi = min(p[0] for p in pts), max(p[0] for p in pts)
        v_lo, v_hi = min(p[1] for p in pts), max(p[1] for p in pts)
    scale = min(width / (u_hi - u_lo), 0.8 * width / (v_hi - v_lo))
    pad = 16.0
    w, h = (u_hi - u_lo) * scale + 2 * pad, (v_hi - v_lo) * scale + 2 * pad

    def xy(p):
        return f"{pad + (p[0] - u_lo) * scale:.2f},{pad + (v_hi - p[1]) * scale:.2f}"

    clip = f"clip{next(_CLIPS)}"
    out = [f'<svg viewBox="0 0 {w:.0f} {h:.0f}" width="{w:.0f}" role="img">'
           f'<clipPath id="{clip}"><rect x="{pad / 2}" y="{pad / 2}" width="{w - pad:.2f}" '
           f'height="{h - pad:.2f}"/></clipPath><g clip-path="url(#{clip})">']
    for loops, fill, stroke, dashed in layers:
        end = "" if fill == "none" else " Z"
        d = " ".join("M " + " L ".join(xy(p) for p in loop) + end for loop in loops)
        dash = ' stroke-dasharray="4 3"' if dashed else ""
        out.append(f'<path d="{d}" fill="{fill}" fill-opacity="0.85" fill-rule="evenodd" '
                   f'stroke="{stroke}" stroke-width="1.3" stroke-linejoin="round"{dash}/>')
    for u, v, text in notes:
        x, y = (float(c) for c in xy((u, v)).split(","))
        out.append(f'<text x="{x:.2f}" y="{y:.2f}" font-size="11" fill="var(--fg)">'
                   f'{esc(text)}</text>')
    out.append("</g></svg>")
    return "".join(out)


def _section(shape, x=0.5):
    """The (y, z) loops of `shape` cut at x."""
    return [[(y, z) for _, y, z in w.discretize(Deflection=0.002)]
            for w in shape.slice(App.Vector(1, 0, 0), x)]


def path_probe(cls, groove=False):
    """A primitive drawing path `cls` three ways, 1 thick along x, for
    its page: the outline (`_tongue`), its slot, grown by g (`_slot`),
    and a lead-in, the dovetail shrunk by e with its base kept (`_lead`)."""
    from primlib.core import Builder, Param, Primitive

    d = cls.declare(groove=groove)
    on = {"groove": groove}

    class Probe(Primitive):
        title = cls.title
        params = d.params + (Param("slot_g", PATH_G, "the slot's offset"),
                             Param("lead_e", PATH_E, "the lead-in's offset"))
        derived = d.derived
        checks = d.checks

        @classmethod
        def build(cls_, doc, name, sheet, env):
            b = Builder(doc, name, sheet, env)
            span = ("0", "1")
            return (b.prism("tongue", cls.points(**on), "yz", span),
                    b.prism("lead", cls.points("-lead_e", "0", **on), "yz", span),
                    b.prism("slot", cls.points("slot_g", **on), "yz", span))

    return Probe


class PathMismatch(Exception):
    pass


def _boundary_points(shape, x=0.5):
    return [(y, z) for loop in _section(shape, x) for y, z in loop]


def _measure(tongue, slot, lead, ev, groove):
    """What the solids measure, checked against the parameters: raises
    PathMismatch, so the page isn't written, if they disagree."""
    out = {}
    below = Part.makeBox(1, 400, 200, App.Vector(0, -200, -200))
    tip = tongue.common(below)
    out["width"] = tip.BoundBox.YLength
    out["depth"] = -tip.BoundBox.ZMin
    above = tongue.common(Part.makeBox(1, 400, 200, App.Vector(0, -200, 0))).BoundBox
    out["base_width"], out["base_height"] = above.YLength, above.ZMax
    out["radii"] = sorted({round(e.Curve.Radius, 6) for e in tongue.Edges
                           if isinstance(e.Curve, Part.Circle)})
    g, e = ev("slot_g"), ev("lead_e")
    slot_edges = Part.Compound(slot.slice(App.Vector(1, 0, 0), 0.5))
    tongue_edges = Part.Compound(tongue.slice(App.Vector(1, 0, 0), 0.5))
    vertex = lambda y, z: Part.Vertex(App.Vector(0.5, y, z))  # noqa: E731
    gaps = [slot_edges.distToShape(vertex(y, z))[0] for y, z in _boundary_points(tongue)]
    leads = [tongue_edges.distToShape(vertex(y, z))[0]
             for y, z in _boundary_points(lead) if z < -1]
    out["gap"] = (min(gaps), max(gaps), sum(abs(x - g) < 1e-5 for x in gaps) / len(gaps))
    out["lead"] = (min(leads), max(leads), sum(abs(x - e) < 1e-5 for x in leads) / len(leads))

    wrong = []
    for n in ("width", "depth", "base_width", "base_height"):
        if abs(out[n] - ev(n)) > 1e-5:
            wrong.append(f"{n} measures {out[n]:.6f}, not {ev(n)}")
    for n in ("tip_radius", "root_radius"):
        if ev(n) > 0 and not any(abs(r - ev(n)) < 1e-5 for r in out["radii"]):
            wrong.append(f"no round of {n} {ev(n)}")
    # every face of the tongue is g from the slot; with a groove's sharp
    # corners, the slot is further off at a few points, never nearer
    lo, hi, share = out["gap"]
    if abs(lo - g) > 1e-5 or share < (0.9 if groove else 0.999) or (not groove and abs(hi - g) > 1e-5):
        wrong.append(f"the slot is {lo:.6f} to {hi:.6f} off the tongue, not {g}")
    lo, hi, share = out["lead"]
    if abs(lo - e) > 1e-5 or share < 0.9:
        wrong.append(f"the lead-in is {lo:.6f} to {hi:.6f} inside the tongue, not {e}")
    if wrong:
        raise PathMismatch("; ".join(wrong))
    return out


def _vertex_table(cls, groove):
    pts = cls.points("g", "f", "w", groove)
    labels = (["left root", "left tip"]
              + (["groove, left foot", "groove, left top", "groove, right top",
                  "groove, right foot"] if groove else [])
              + ["right tip", "right root", "base, right foot", "base, right top",
                 "base, left top", "base, left foot"])
    return table(("", "point", "u", "v", "round"),
                 [(str(i), esc(lab), f"<code>{esc(p[0])}</code>", f"<code>{esc(p[1])}</code>",
                   f"<code>{esc(p[2])}</code>" if len(p) > 2 else "sharp")
                  for i, (lab, p) in enumerate(zip(labels, pts))])


def render_path(key, cls):
    doc = App.newDocument(f"docs_path_{key}")
    sheet = parameter_sheet(doc)
    every = {o: True for o in cls.options}
    variants = {"plain": {}}
    if "groove" in cls.options:
        variants["groove"] = {"groove": True}
    shapes, env = {}, {}
    for v, on in variants.items():
        probe = path_probe(cls, **on)
        env[v] = probe.bind(sheet, prefix="" if v == "plain" else f"{v}_")
        doc.recompute()
        objs = probe.build(doc, v.capitalize(), sheet, env[v])
        doc.recompute()
        shapes[v] = [o.Shape.copy() for o in objs]
    ev = lambda e, v="plain": value(sheet, expand(e, env[v]))  # noqa: E731
    measured = {v: _measure(sh[0], sh[2], sh[1], (lambda e, v=v: ev(e, v)),
                            variants[v].get("groove", False))
                for v, sh in shapes.items()}
    d = cls.declare(**every)

    desc = "".join(f"<p>{prose(par)}</p>"
                   for par in (cls.intro or inspect.getdoc(cls)).split("\n\n"))
    users = [k for k, c in available().items()
             if f"primlib.paths.{key}" in open(inspect.getfile(c)).read()]
    status = (f"Used by {', '.join(f'<code>{u}</code>' for u in users)}." if users else
              "Designed: no primitive draws it yet. <code>tests/test_path.py</code> holds it, "
              "base included, to the outlines <code>rail15</code>, <code>topeak_rail</code> "
              "and their housings draw today, number for number, with lead-ins, offsets and "
              "clearances.")
    body = [f"<h1>{esc(cls.title)} path</h1>",
            f"<p class=\"sub\"><code>primlib/paths/{key}.py</code> · class "
            f"<code>{cls.__name__}</code> · <a href=\"../../index.html\">all primitives "
            f"and paths</a></p>", desc, f"<p><strong>Status:</strong> {status}</p>"]

    body.append("<h2>Parameters</h2><p>A primitive takes these into its own names: as "
                "its parameters, or as fixed parameters where they define the part. The "
                "profile's defaults are the 15 mm rail's.</p>")
    body.append(table(("name", "default", "note"),
                      [(f"<code>{esc(p.name)}</code>", f"<code>{esc(p.default)}</code>",
                        esc(p.note)) for p in cls.params]))
    for opt, (ps, _, _) in cls.options.items():
        body.append(f"<h3>Option <code>{esc(opt)}</code></h3>")
        body.append(table(("name", "default", "note"),
                          [(f"<code>{esc(p.name)}</code>", f"<code>{esc(p.default)}</code>",
                            esc(p.note)) for p in ps]))

    # The outline, dimensioned: a front view of the tongue, 1 thick.
    pt = lambda p, v="plain": tuple(ev(c, v) if isinstance(c, str) else c for c in p)  # noqa: E731
    dims = [("side", "u", pt(("0", "-width / 2", "tip_radius - depth")),
             pt(("0", "width / 2", "tip_radius - depth")), 1, "width"),
            ("side", "v", pt(("0", "-root_hw", "-depth")), pt(("0", "-root_hw", "0")), 1,
             "depth"),
            ("side", "angle", pt(("0", "-tip_hw", "-depth")),
             (pt(("0", "3 - tip_hw", "-depth")), pt(("0", "-root_hw", "0"))), 1.5, "angle"),
            ("side", "a", pt(("0", "width / 2 - tip_radius", "tip_radius - depth")),
             pt(("0", "width / 2", "tip_radius - depth")), 0, "tip_radius"),
            ("side", "a", pt(("0", "root_hw + t_root", "-root_radius")),
             pt(("0", "root_hw + t_root - root_radius", "-root_radius")), 0, "root_radius"),
            ("side", "u", pt(("0", "-base_width / 2", "base_height")),
             pt(("0", "base_width / 2", "base_height")), -1, "base_width"),
            ("side", "v", pt(("0", "base_width / 2", "0")),
             pt(("0", "base_width / 2", "base_height")), -1, "base_height")]
    tongue = shapes["plain"][0]
    m = measured["plain"]
    body.append("<h2>Outline</h2>")
    body.append(f"<figure>{views_svg(tongue, dims, max_height=420, only=('side',))}"
                "<figcaption>The outline at the defaults, seen along its normal: u across, "
                "v up, the root line at v = 0, the base above it. Dimensions in mm."
                "</figcaption></figure>")
    body.append(table(("measured on the solid", "value", "parameter"), [
        ("width, between vertical tangents to the tip rounds", num(m["width"]),
         f"<code>width</code> {num(ev('width'))}"),
        ("depth, root line to tip face", num(m["depth"]), f"<code>depth</code> {num(ev('depth'))}"),
        ("rounds", ", ".join(num(r) for r in m["radii"]),
         f"<code>tip_radius</code> {num(ev('tip_radius'))}, <code>root_radius</code> "
         f"{num(ev('root_radius'))}"),
        ("base width", num(m["base_width"]), f"<code>base_width</code> {num(ev('base_width'))}"),
        ("base height, up from the root line", num(m["base_height"]),
         f"<code>base_height</code> {num(ev('base_height'))}")], num_cols=(1,)))

    # Offsets: the tongue, its slot at g, its lead-in at -e.
    t, lead, slot = shapes["plain"]
    layers = [(_section(slot), "transparent", "var(--mate-edge)", False),
              (_section(t), "transparent", "var(--edge)", False),
              (_section(lead), "transparent", "var(--axis)", True)]
    x_r, v_t = ev("tip_hw"), -ev("depth")
    window = (ev("root_hw") - 1.6, ev("base_width / 2 + slot_g") + 0.5, v_t - 0.7,
              ev("base_height + slot_g") + 0.4)
    body.append("<h2>Offsets</h2><p>Each mate is the same outline offset: "
                "<code>points(grow, face)</code>. Drawn here: the tongue (blue, "
                "<code>grow</code> 0); its slot (orange), the tongue grown by a "
                f"clearance g = {num(ev('slot_g'))} normal to every face, base and all "
                "(<code>grow</code> = <code>face</code> = g); and a lead-in (red, dashed), "
                f"the dovetail shrunk by e = {num(ev('lead_e'))} with its base kept "
                "(<code>grow</code> = -e, <code>face</code> 0).</p>")
    lip = ev("root_radius - slot_g")
    body.append(f"<figure>{loops_svg(layers, width=640)}<figcaption>The three outlines, whole."
                f"</figcaption></figure><p></p><figure>"
                f"{loops_svg(layers, window=window, width=420)}<figcaption>The right side, "
                "larger: the slot's tip round is concentric with the tongue's, "
                "<code>tip_radius</code> + g; its root corner is <code>root_radius</code> "
                f"- g, {'here 0, so sharp' if lip <= 1e-9 else num(lip)}; its base is g "
                "further out and up.</figcaption></figure>")
    lo, hi, _ = m["gap"]
    llo, lhi, _ = m["lead"]
    body.append(table(("measured on the solids", "value", "should be"), [
        ("gap, tongue to slot, at every point of the tongue", f"{num(lo)} to {num(hi)}",
         f"g = {num(ev('slot_g'))}"),
        ("lead-in inside the tongue, flanks and tip face", f"{num(llo)} to {num(lhi)}",
         f"e = {num(ev('lead_e'))}")], num_cols=(1,)))

    if "groove" in cls.options:
        gdims = [("side", "u", pt(("0", "-groove_width / 2", "-depth"), "groove"),
                  pt(("0", "groove_width / 2", "-depth"), "groove"), 1, "groove_width"),
                 ("side", "v", pt(("0", "groove_width / 2", "-depth"), "groove"),
                  pt(("0", "groove_width / 2 - groove_depth / tan(groove_angle)",
                         "-depth + groove_depth"), "groove"), -1, "groove_depth"),
                 ("side", "angle", pt(("0", "groove_width / 2", "-depth"), "groove"),
                  (pt(("0", "groove_width / 2 - 2", "-depth"), "groove"),
                   pt(("0", "groove_width / 2 - groove_depth / tan(groove_angle)",
                       "-depth + groove_depth"), "groove")), 1, "groove_angle")]
        gt, glead, gslot = shapes["groove"]
        glo, ghi, _ = measured["groove"]["gap"]
        body.append("<h2>Option <code>groove</code></h2>")
        body.append(f"<figure>{views_svg(gt, gdims, max_height=420, only=('side',))}"
                    "<figcaption>With a centre groove in the tip face, at the defaults. "
                    "Dimensions in mm.</figcaption></figure>")
        gl = [(_section(gslot), "transparent", "var(--mate-edge)", False),
              (_section(gt), "transparent", "var(--edge)", False),
              (_section(glead), "transparent", "var(--axis)", "groove")]
        gw = ev("groove_width / 2", "groove")
        gwin = (-gw - 1.5, gw + 1.5, v_t - 0.8, v_t + ev("groove_depth", "groove") + 0.6)
        body.append(f"<p></p><figure>{loops_svg(gl, window=gwin, width=640)}"
                    "<figcaption>The groove offset with the rest: the slot's guide is the "
                    f"groove shrunk by g; measured {num(glo)} to {num(ghi)} from the tongue "
                    "(its sharp corners stand further off at a few points, never nearer)."
                    "</figcaption></figure>")

    body.append("<h2>The points</h2><p><code>points(grow=g, face=f, widen=w, "
                "groove=True)</code>, the closed outline from the left root corner "
                "anticlockwise. A round of 0 or less is a sharp corner. "
                "<code>face</code> left out is <code>grow</code>; <code>widen</code> is a "
                "printer's width offset, half each side, and leaves the groove alone.</p>")
    body.append(_vertex_table(cls, "groove" in cls.options))
    body.append("<h2>Derived values</h2><p>Worked in from the width; values at the "
                "defaults.</p>")
    body.append(table(("name", "expression", "value", "note"),
                      [(f"<code>{esc(n)}</code>", f"<code>{esc(e)}</code>", num(ev(n)),
                        esc(note)) for n, e, note in d.derived], num_cols=(2,)))
    body.append("<h2>Valid range</h2><p>A primitive drawing the path takes these checks "
                "into its own (an option's only with it on). Its offsets have "
                "limits of their own: a lead-in e must be less than <code>tip_radius</code>, "
                "and a slot's root round goes sharp once g reaches "
                "<code>root_radius</code>.</p>")
    body.append(table(("must be > 0", "otherwise"),
                      [(check_expr(e), esc(msg)) for e, msg in d.checks]))
    body.append("<h2>Use</h2>")
    body.append(f"""<pre><code>from primlib.core import Builder, Primitive
from primlib.paths.{key} import {cls.__name__}

D = {cls.__name__}.declare()           # or declare(groove=True)

class Rail(Primitive):
    params = D.params + (...)        # or fixed = ..., to hold them
    derived = D.derived + (...)
    checks = D.checks + (...)

    @classmethod
    def build(cls, doc, name, sheet, env):
        b = Builder(doc, name, sheet, env)
        pts = {cls.__name__}.points()                     # the tongue and its base
        # its slot: {cls.__name__}.points(grow="clearance")
        # lead-in sections: {cls.__name__}.points(grow="-end_taper", face="0")
        return b.finish(b.prism(None, pts, "yz", ("0", "length")))</code></pre>""")
    body.append("<p>A path makes no object of its own: the primitive's prism, loft or "
                "revolve sketch holds its points, bound to the sheet as any other.</p>")
    App.closeDocument(doc.Name)
    return page(f"{cls.title} path — primlib", "".join(body))

# The warning at the top of index.html, the site's front page.
CAUTION = ('<p style="border:2px solid #c0392b;border-radius:6px;background:#fdecea;color:#7b1d14;padding:0.8em 1em"><strong>All the code in this repository was generated by Claude, a'
           'n AI from Anthropic, and has not been checked by a person.</strong> It may have bugs or not do what it says. Read it before you rely on it, and use it at your own risk.</p>')


# The index's groups of primitives, in order; those in none come last.
GROUPS = (
    ("Simple Mathematical Models", ("box", "cylinder", "cone", "sphere", "obround")),
)


def render_index(prims, paths=None):
    ledger = signoff.load()

    def signed(key, item):
        status, rec = signoff.state(ledger, key, item, signoff.page_fingerprints(key).get(item))
        return esc(signoff.label(status, rec, signoff.in_development(key))).replace("\n", "<br>")

    def rows(keys):
        return [(f"<a href=\"primlib/primitives/{k}.html\">{esc(prims[k].title)}</a>",
                 f"<code>{k}</code>",
                 esc(" ".join(inspect.getdoc(prims[k]).split("\n\n")[0].split())),
                 signed(k, "document"), signed(k, "drawing"))
                for k in keys if k in prims]

    head = ("primitive", "key", "description", "document signed off", "drawing signed off")
    grouped = {k for _, keys in GROUPS for k in keys}
    out = ("<h1>primlib primitives</h1><p class=\"sub\">Spreadsheet-driven "
           "parametric primitives for FreeCAD.</p>" + CAUTION)
    for name, keys in GROUPS:
        out += f"<h2>{esc(name)}</h2>" + table(head, rows(keys))
    developing = [k for k in prims if prims[k].in_development]
    out += "<h2>Other primitives</h2>" + table(
        head, rows(k for k in prims if k not in grouped and k not in developing))
    if developing:
        out += ("<h2>In development</h2><p>Not yet printed or proven: not ready for "
                "sign-off.</p>" + table(head, rows(developing)))
    if paths:
        out += ("<h2>Paths</h2><p>Outlines that more than one primitive draws, "
                "declared once.</p>" + table(("path", "key", "description"), [
                    (f"<a href=\"primlib/paths/{k}.html\">{esc(c.title)}</a>",
                     f"<code>{k}</code>",
                     esc(" ".join(inspect.getdoc(c).split("\n\n")[0].split())))
                    for k, c in paths.items()]))
    return page("primlib primitives", out)


if __name__ == "__main__" or (len(sys.argv) > 1
                              and sys.argv[1].endswith("make_docs.py")):
    prims = available()
    from primlib.paths import available as available_paths
    paths = available_paths()
    # Pages named after the script, if any: only those are written.
    only = [a for a in sys.argv[1:] if not a.endswith("make_docs.py")]
    unknown = [k for k in only if k not in prims and k not in paths]
    if unknown:
        sys.exit(f"no primitive or path named {', '.join(unknown)}")
    for key, cls in prims.items():
        if only and key not in only:
            continue
        path = os.path.join(ROOT, "primlib", "primitives", f"{key}.html")
        with open(path, "w") as fh:
            fh.write(render(key, cls))
        print(f"wrote {path}")
    for key, cls in paths.items():
        if only and key not in only:
            continue
        path = os.path.join(ROOT, "primlib", "paths", f"{key}.html")
        with open(path, "w") as fh:
            fh.write(render_path(key, cls))
        print(f"wrote {path}")
    with open(os.path.join(ROOT, "index.html"), "w") as fh:
        fh.write(render_index(prims, paths))
    print(f"wrote {os.path.join(ROOT, 'index.html')}")
