"""Scriptable CSG on top of primlib's engine.

Every object is a `Solid` that knows its own operations:

    from csg import box, cylinder, Model
    part = box(40, 30, 10) - cylinder(r=4, h=10, at=(20, 15, 0))
    part = part.turn("z", 30, about=(20, 15, 0)).move(z=5)
    Model("demo", part).save("out")      # out/demo.prim and out/demo.stl

Nothing is evaluated here. A script builds a graph of operations; `Model.save`
writes it as a primlib `.prim` file (JSON, primlib's docs/FORMAT.md) and runs
primlib's own `mesh` command, whose BSP CSG makes the closed mesh.

Sizes are plain numbers, or strings that are expressions over the model's
named parameters (`Model(params={"wall": 2})`, then `box("40 + 2 * wall", ...)`),
so a `.prim` opened in primcad can be changed there.

Frame and words as primlib's: x length (left to right), y width (front to
rear), z height (up); angles in degrees, positive anticlockwise by the
right-hand rule.
"""

from __future__ import annotations

import json
import math
import os
import struct
import subprocess
import sys
from pathlib import Path

PRIMLIB = os.environ.get("PRIMLIB", str(Path(__file__).resolve().parents[1] / "target/release/primlib"))
FONT = "/usr/share/fonts/liberation/LiberationSans-Bold.ttf"
AXES = "xyz"


def ex(v) -> str:
    """A number or an expression, as the file holds it."""
    if isinstance(v, str):
        return v
    if isinstance(v, bool):
        return "1" if v else "0"
    if isinstance(v, int):
        return str(v)
    if not math.isfinite(v):
        raise ValueError(f"not a finite number: {v}")
    s = f"{v:.9f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def _num(v, what="value"):
    """A size that has to be known here (to place a part, say): a number."""
    if isinstance(v, str):
        raise TypeError(f"{what} must be a number here, not the expression {v!r}")
    return v


def _axis(a: str) -> int:
    if a not in AXES:
        raise ValueError(f"axis {a!r}: x, y or z")
    return AXES.index(a)


class Solid:
    """One operation and the solids it is made from."""

    def __init__(self, op: str, **fields):
        self.op = op
        self.fields = fields
        self.name: str | None = None

    # -- naming ---------------------------------------------------------------

    def named(self, name: str) -> Solid:
        """This solid with a name: a piece of a compound is written under it."""
        self.name = name
        return self

    # -- booleans -------------------------------------------------------------

    def __add__(self, other: Solid) -> Solid:
        return union(self, other)

    def __sub__(self, other: Solid) -> Solid:
        return Solid("cut", base=self, tools=[other])

    def __and__(self, other: Solid) -> Solid:
        return intersection(self, other)

    def cut(self, *tools: Solid) -> Solid:
        """This less every tool (one boolean, faster than chained `-`)."""
        return Solid("cut", base=self, tools=list(tools))

    # -- placing --------------------------------------------------------------

    def move(self, x=None, y=None, z=None) -> Solid:
        """Moved by (x, y, z); a tuple works too: `.move((1, 2, 3))`."""
        if isinstance(x, (tuple, list)):
            x, y, z = x
        return Solid("move", base=self, by=[None if v is None else ex(v) for v in (x, y, z)])

    def turn(self, axis: str, angle, about=None) -> Solid:
        """Turned `angle` degrees about the fixed `axis`, through the origin or the point `about`."""
        _axis(axis)
        if about is None:
            return Solid("turn", base=self, axis=axis, angle=ex(angle))
        px, py, pz = (_num(v, "a turn's point") for v in about)
        return self.move(-px, -py, -pz).turn(axis, angle).move(px, py, pz)

    def rotate(self, x=0, y=0, z=0, about=None) -> Solid:
        """Turned about x, then y, then z (degrees)."""
        s = self
        for a, angle in zip(AXES, (x, y, z)):
            if angle not in (0, "0"):
                s = s.turn(a, angle, about)
        return s

    # -- patterns -------------------------------------------------------------

    def array(self, axis: str, count, step, start=0) -> Solid:
        """`count` copies along `axis`, `step` apart, the first moved by `start`, fused."""
        return self.grid((axis, count, step, start))

    def grid(self, *along) -> Solid:
        """Copies along several axes: each (axis, count, step[, start])."""
        spec = {}
        for a in along:
            axis, count, step, start = (*a, 0) if len(a) == 3 else a
            _axis(axis)
            spec[axis] = {"count": ex(count), "start": ex(start), "step": ex(step)}
        return Solid("array", base=self, along=spec)

    def polar(self, count, angle=360) -> Solid:
        """`count` copies turned about z through `angle` (all the way round: evenly)."""
        return Solid("polar", base=self, count=ex(count), angle=ex(angle))

    # -- flat to solid --------------------------------------------------------

    def extrude(self, length, z=None) -> Solid:
        """A text extruded `length` from its own z, moved up `z` first."""
        if self.op != "text":
            raise TypeError("only a text is extruded")
        return Solid("extrude", base=self, length=ex(length), z=None if z is None else ex(z))

    def __repr__(self) -> str:
        return f"Solid({self.op}{', ' + self.name if self.name else ''})"


# -- constructors -------------------------------------------------------------


def _span(lo, size, center):
    if center:
        if isinstance(size, str) or isinstance(lo, str):
            return [ex(f"({ex(lo)}) - ({ex(size)}) / 2"), ex(f"({ex(lo)}) + ({ex(size)}) / 2")]
        return [ex(lo - size / 2), ex(lo + size / 2)]
    if isinstance(size, str) or isinstance(lo, str):
        return [ex(lo), ex(f"({ex(lo)}) + ({ex(size)})")]
    return [ex(lo), ex(lo + size)]


def box(x, y, z, at=(0, 0, 0), center=False) -> Solid:
    """A box `x` by `y` by `z`, its low corner at `at` (its centre, with center=True)."""
    c = center if isinstance(center, (tuple, list)) else (center,) * 3
    return Solid(
        "box",
        x=_span(at[0], x, c[0]),
        y=_span(at[1], y, c[1]),
        z=_span(at[2], z, c[2]),
    )


def cube_between(lo, hi) -> Solid:
    """A box from corner `lo` to corner `hi`."""
    return Solid("box", x=[ex(lo[0]), ex(hi[0])], y=[ex(lo[1]), ex(hi[1])], z=[ex(lo[2]), ex(hi[2])])


def _round(op, axis, at, h, center, **radii) -> Solid:
    i = _axis(axis)
    centre = [ex(at[k]) for k in range(3) if k != i]
    return Solid(op, axis=axis, centre=centre, span=_span(at[i], h, center), **{k: ex(v) for k, v in radii.items()})


def cylinder(r, h, axis="z", at=(0, 0, 0), center=False) -> Solid:
    """A cylinder along `axis`: its axis through `at`, from `at` up `h` (centred on it, with center=True)."""
    return _round("cylinder", axis, at, h, center, r=r)


def cone(r1, r2, h, axis="z", at=(0, 0, 0), center=False) -> Solid:
    """A cone along `axis`: radius `r1` at its low end, `r2` at its high end (either 0)."""
    return _round("cone", axis, at, h, center, r1=r1, r2=r2)


def sphere(r, at=(0, 0, 0)) -> Solid:
    return Solid("sphere", centre=[ex(v) for v in at], r=ex(r))


def polygon(sides: int, r, h, at=(0, 0, 0), center=False) -> Solid:
    """A regular prism about z, its corners on radius `r`, one corner on +x."""
    s = Solid("polygon", sides=int(sides), r=ex(r), span=_span(0, h, center))
    return s if tuple(at) == (0, 0, 0) else s.move(at[0], at[1], at[2])


def hexagon(af, h, axis="z", at=(0, 0, 0), center=False, flat_on=None) -> Solid:
    """A hexagonal prism `af` across the flats, along `axis`.

    `flat_on` is the axis the flats face (for a hex along y lying flat: "z").
    """
    r = af / math.sqrt(3) if not isinstance(af, str) else f"({af}) / sqrt(3)"
    hx = polygon(6, r, h, center=center)  # along z, flats facing y
    if axis == "z":
        if flat_on == "x":
            hx = hx.turn("z", 90)
    elif axis == "y":
        hx = hx.turn("x", -90)  # z -> y; its flats now face z
        if flat_on == "x":
            hx = hx.turn("y", 90)
    elif axis == "x":
        hx = hx.turn("y", 90)  # z -> x; flats still face y
        if flat_on == "z":
            hx = hx.turn("x", 90)
    return hx.move(*at) if tuple(at) != (0, 0, 0) else hx


def slot(r, travel, h, axis="z", along="x", at=(0, 0, 0), center=False) -> Solid:
    """A stadium of radius `r`, its centres `travel` apart along `along`, extruded along `axis`."""
    i = _axis(axis)
    centre = [ex(at[k]) for k in range(3) if k != i]
    return Solid("slot", axis=axis, centre=centre, r=ex(r), along=along, travel=ex(travel), span=_span(at[i], h, center))


def _pts(points):
    return [[ex(v) for v in p] for p in points]


def prism(points, span, plane="xy") -> Solid:
    """A polygon in `plane` (xy, yz or zx), each point (a, b) or (a, b, round radius), over `span` along its normal."""
    return Solid("prism", points=_pts(points), plane=plane, span=[ex(span[0]), ex(span[1])])


def loft(sections, plane="xy") -> Solid:
    """A ruled loft through sections, each (points, height along the plane's normal)."""
    return Solid(
        "loft",
        plane=plane,
        ruled=True,
        sections=[{"points": _pts(p), "at": ex(at)} for p, at in sections],
    )


def revolve(points, angles=(0, 360)) -> Solid:
    """An (r, z) profile turned about z from angles[0] to angles[1] degrees."""
    return Solid("revolve", points=_pts(points), span=[ex(angles[0]), ex(angles[1])])


def beyond(normal, d, size=1000) -> Solid:
    """Everything beyond the plane normal . p = d (a cube `size` across): cut it off to trim."""
    return Solid("beyond", normal=[ex(v) for v in normal], d=ex(d), size=ex(size))


JUSTIFY = {
    "top left": 0, "top": 1, "top right": 2,
    "left": 3, "centre": 4, "center": 4, "right": 5,
    "base left": 6, "base": 7, "base right": 8,
}


def text(string: str, size, at=(0, 0, 0), justify="centre", font=FONT) -> Solid:
    """A line of text, flat at `at`'s z: `size` the capital height. `.extrude(h)` it."""
    j = JUSTIFY[justify] if isinstance(justify, str) and justify in JUSTIFY else justify
    s = string if string.startswith("'") else "'" + string
    return Solid("text", string=s, font="'" + font, size=ex(size), at=[ex(v) for v in at], justify=ex(j))


def union(*solids: Solid) -> Solid:
    return Solid("fuse", of=list(_flat(solids)))


def intersection(*solids: Solid) -> Solid:
    return Solid("common", of=list(_flat(solids)))


def choose(guard, then: Solid, otherwise: Solid) -> Solid:
    """`then` where `guard` comes out over 0, else `otherwise`: decided when the .prim is built."""
    return Solid("choose", guard=ex(guard), then=then, otherwise=otherwise)


def series(count, item: Solid, join: str = "fuse", index: str = "i") -> Solid:
    """`item` built once for each i = 0 .. count - 1 (count truncated), with `index` usable in
    its formulas, so each copy can differ: fused (`join="fuse"`) or kept apart ("compound")."""
    if join not in ("fuse", "compound"):
        raise ValueError(f"a series' join is fuse or compound, not {join!r}")
    return Solid("series", count=ex(count), index=index, item=item, join=join)


def compound(*solids: Solid) -> Solid:
    """Separate pieces, kept apart (each its own mesh): name them with `.named()`."""
    return Solid("compound", of=list(_flat(solids)))


def _flat(solids):
    for s in solids:
        if isinstance(s, (list, tuple)):
            yield from _flat(s)
        else:
            yield s


# -- the file -------------------------------------------------------------------


class Model:
    """A finished part: written as a .prim, meshed by primlib."""

    def __init__(self, key: str, result: Solid, title: str | None = None, params=None, checks=None, derived=None,
                 colours=None):
        self.key = key
        self.colours = dict(colours or {})  # piece name -> (r, g, b), 0 to 1: how primcad draws it
        self.result = result
        self.title = title or key.replace("_", " ").capitalize()
        self.params = params or {}
        self.checks = checks or []
        self.derived = derived or []   # (name, expression, note), in the order they are evaluated

    def document(self) -> dict:
        ops: list[dict] = []
        ids: dict[int, int] = {}

        def emit(s: Solid) -> int:
            if id(s) in ids:
                return ids[id(s)]
            fields = {}
            for k, v in s.fields.items():
                if isinstance(v, Solid):
                    fields[k] = emit(v)
                elif isinstance(v, list) and v and all(isinstance(t, Solid) for t in v):
                    fields[k] = [emit(t) for t in v]
                else:
                    fields[k] = v
            n = len(ops)
            ops.append({"id": n, "op": s.op, "name": s.name, **fields})
            ids[id(s)] = n
            return n

        # Iterative depth would be nicer; scripts' graphs are shallow enough for recursion.
        sys.setrecursionlimit(max(10000, sys.getrecursionlimit()))
        result = emit(self.result)
        params = [
            {"name": k, "default": ex(v) if not isinstance(v, tuple) else ex(v[0]),
             "note": v[1] if isinstance(v, tuple) else "", "group": None}
            for k, v in self.params.items()
        ]
        checks = [{"expr": e, "message": m} for e, m in self.checks]
        return {
            "format": "primlib.prim",
            "version": 1,
            "primitive": self.key,
            "title": self.title,
            "params": params,
            "fixed": [],
            "derived": [{"name": n, "expr": e, "note": note} for n, e, note in self.derived],
            "checks": checks,
            "result": result,
            "motion": [],
            "ops": ops,
            **({"colours": {n: list(c) for n, c in self.colours.items()}} if self.colours else {}),
        }

    def write_prim(self, path) -> Path:
        path = Path(path)
        path.parent.mkdir(parents=True, exist_ok=True)
        doc = self.document()
        head = {k: v for k, v in doc.items() if k != "ops"}
        lines = ["{"]
        for k, v in head.items():
            lines.append(f"  {json.dumps(k)}: {json.dumps(v)},")
        lines.append('  "ops": [')
        lines.append(",\n".join("    " + json.dumps(op) for op in doc["ops"]))
        lines.append("  ]")
        lines.append("}")
        path.write_text("\n".join(lines) + "\n")
        return path

    def save(self, folder="out", stl=True, threemf=False, values=None, quiet=False) -> Path:
        """Write `folder/key.prim`, and mesh it to `.stl` (and `.3mf`) with primlib."""
        prim = self.write_prim(Path(folder) / f"{self.key}.prim")
        sets = [a for k, v in (values or {}).items() for a in ("--set", f"{k}={ex(v)}")]
        for ext, want in (("stl", stl), ("3mf", threemf)):
            if want:
                out = prim.with_suffix("." + ext)
                run = subprocess.run(
                    [PRIMLIB, "mesh", str(prim), *sets, "-o", str(out)], capture_output=True, text=True
                )
                if run.returncode != 0:
                    raise RuntimeError(f"primlib mesh {prim}: {run.stderr.strip()}")
                if not quiet:
                    print(run.stderr.strip())
        return prim


def placed(solid: Solid, at=(0, 0, 0), rotate=(0, 0, 0)) -> Solid:
    """`solid` placed as primcad places an object: turned about the fixed x,
    then y, then z axes through the origin, then moved to `at`."""
    s = solid.rotate(*rotate)
    return s.move(*at) if tuple(at) != (0, 0, 0) else s


class Assembly:
    """Named parts, each its own file, placed together in a group.

        a = Assembly("ball_hex", "Ball Hex")              # the group; its parts "BH ..."
        a.add("case_bottom", base, label="Bottom")        # BH Bottom
        a.add("case_top", lid, at=(L, 0, H + t), rotate=(0, 180, 0), label="Top")
        a.layout("print", case_top=dict(at=(...), rotate=(0, 0, 180)))
        a.save("out")

    `save` writes each part as `key_part.prim` and `.stl` (as it is made: in
    the orientation it prints in), `key.pcad` with the parts placed, and a
    `key_NAME.pcad` for each layout (a part not named in it stays at its
    origin). In primcad a `.pcad` is a group named `title` holding a part
    each, called `short label` (`short`: the title's initials)."""

    def __init__(self, key: str, title: str | None = None, short: str | None = None):
        self.key = key
        self.title = title or key.replace("_", " ").title()
        words = self.title.split()
        self.short = short or ("".join(w[0] for w in words).upper() if len(words) > 1 else self.title)
        self.parts: dict[str, Solid] = {}
        self.labels: dict[str, str] = {}
        self.places: dict[str, dict] = {}
        self.layouts: dict[str, dict[str, dict]] = {}

    def add(self, name: str, solid: Solid, at=(0, 0, 0), rotate=(0, 0, 0), label: str | None = None) -> Assembly:
        if name in self.parts:
            raise ValueError(f"{self.key}: two parts called {name!r}")
        self.parts[name] = solid
        self.labels[name] = f"{self.short} {label or name.replace('_', ' ').title()}"
        self.places[name] = {"at": tuple(at), "rotate": tuple(rotate)}
        return self

    def layout(self, name: str, **places) -> Assembly:
        """Another arrangement, saved as `key_NAME.pcad`: part → dict(at=, rotate=)."""
        unknown = set(places) - set(self.parts)
        if unknown:
            raise ValueError(f"{self.key}: no part {', '.join(sorted(unknown))}")
        self.layouts[name] = {p: {"at": tuple(v.get("at", (0, 0, 0))), "rotate": tuple(v.get("rotate", (0, 0, 0)))}
                              for p, v in places.items()}
        return self

    def solid(self, layout: str | None = None) -> Solid:
        """Every part placed (as the assembly, or a layout), each a named piece."""
        where = self.places if layout is None else self.layouts[layout]
        origin = {"at": (0, 0, 0), "rotate": (0, 0, 0)}
        return compound(*(placed(s, **where.get(n, origin)).named(n) for n, s in self.parts.items()))

    def objects(self, where: dict[str, dict] | None = None, at=(0, 0, 0), folder: str = "") -> list[dict]:
        """primcad's objects: the group (at `at`), then its parts placed in it
        (as assembled, or `where`); their files named from `folder`."""
        where = self.places if where is None else where

        def num(v):
            return int(v) if float(v).is_integer() else round(v, 6)

        out = [{"name": self.title, "group": True, "at": [num(v) for v in at], "rotate": [0, 0, 0],
                "scale": [1, 1, 1]}]
        for name in self.parts:
            p = where.get(name, {"at": (0, 0, 0), "rotate": (0, 0, 0)})
            out.append({
                "name": self.labels[name],
                "primitive": f"{folder}{self.key}_{name}.prim",
                "values": {},
                "at": [num(v) for v in p["at"]],
                "rotate": [num(v) for v in p["rotate"]],
                "scale": [1, 1, 1],
                "parent": self.title,
            })
        return out

    def pcad(self, where: dict[str, dict] | None = None) -> str:
        return pcad_text(self.objects(where))

    def save(self, folder="out", stl=True) -> Path:
        folder = Path(folder)
        for name, solid in self.parts.items():
            Model(f"{self.key}_{name}", solid, title=f"{self.title}: {name}").save(folder, stl=stl)
        main = folder / f"{self.key}.pcad"
        main.write_text(self.pcad(self.places))
        for lname, where in self.layouts.items():
            (folder / f"{self.key}_{lname}.pcad").write_text(self.pcad(where))
            if stl:
                # The layout as one STL too (a print plate), its own file only.
                import shutil
                import tempfile

                with tempfile.TemporaryDirectory() as d:
                    Model(f"{self.key}_{lname}", self.solid(lname)).save(d, quiet=True)
                    shutil.move(Path(d) / f"{self.key}_{lname}.stl", folder / f"{self.key}_{lname}.stl")
        return main


def pcad_text(objects: list[dict]) -> str:
    """A primcad document of `objects`, one a line."""
    body = ",\n".join("    " + json.dumps(o) for o in objects)
    return f'{{\n  "format": "primcad",\n  "version": 1,\n  "objects": [\n{body}\n  ]\n}}\n'


def stl_volume(path) -> float:
    """The volume a binary STL's triangles enclose (mm³)."""
    data = Path(path).read_bytes()
    n = struct.unpack_from("<I", data, 80)[0]
    vol = 0.0
    for k in range(n):
        v = struct.unpack_from("<12f", data, 84 + 50 * k)
        a, b, c = v[3:6], v[6:9], v[9:12]
        vol += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6
    return vol


if __name__ == "__main__":
    # Self-test: a block less a hole, turned and moved; its volume against the sum.
    import tempfile

    block = box(20, 20, 10)
    hole = cylinder(r=5, h=10, at=(10, 10, 0))
    part = (block - hole).turn("z", 90, about=(10, 10, 0)).move(z=5)
    with tempfile.TemporaryDirectory() as d:
        Model("selftest", part).save(d)
        got = stl_volume(Path(d) / "selftest.stl")
    want = 20 * 20 * 10 - math.pi * 25 * 10
    print(f"volume {got:.2f}, expected {want:.2f}")
    assert abs(got - want) / want < 0.002, "volume differs"
    print("ok")
