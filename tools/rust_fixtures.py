"""Test data for the Rust Builder (prim/src/record.rs): a test-only primitive
that makes every operation the Builder has, nested parts included, written
as .prim by the Python's record target. prim/tests/builder.rs declares the
same primitive in Rust and must write the same file, byte for byte.

    python3 tools/rust_fixtures.py prim/tests/builder

Writes DIR/everything.prim; DIR/export.json, `python3 -m primlib export` at
some values, each case's (key, [[name, value], ..], file text), which the
`primlib` binary must write the same; and DIR/dovetail.json: the dovetail path's
declarations with each option, and its outline at several offsets:

    {"declare": {"": {params, derived, checks}, "groove": {..}},
     "points": [[{grow, face, widen, groove}, [[u, v(, r)], ..]], ..]}

Plain Python: no FreeCAD needed.
"""

import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, ROOT)

from primlib.core import Builder, Param, Primitive, Revolved, grouped  # noqa: E402
from primlib.paths.dovetail import Dovetail  # noqa: E402
from primlib.prim import dumps, export  # noqa: E402
from primlib.targets.record import record  # noqa: E402


class Collar(Revolved):
    """A ring, revolved: nested in Everything (twice, bound two ways)."""

    title = "Collar"
    params = (
        Param("bore", "4", "inside radius"),
        Param("wall", "2", "wall"),
        Param("tall", "5", "height"),
    )
    derived = (
        ("outer", "bore + wall", "outside radius"),
        ("lip", "tall > 4 ? 1 : 0.5", "lip, a choice"),
    )
    checks = (
        ("wall", "wall must be positive"),
        ("tall - lip", "too short for the lip"),
    )

    @staticmethod
    def walls(x):
        outer = [(x.outer, "0"), (x.outer, f"{x.tall} - {x.lip}"), (f"{x.outer} - {x.lip}", x.tall)]
        inner = [(x.bore, "0"), (x.bore, x.tall)]
        return outer, inner


class Everything(Primitive):
    """Every operation of the Builder."""

    title = "Everything"
    params, groups = grouped(
        ("Main", (Param("length", "40", "along x"), Param("width", "=length / 2", "along y"))),
        ("More", (Param("height", "10", "along z"), Param("n", "3", "how many"),
                  Param("label", "'A", "text"), Param("wall", "2", "a wall"))),
    )
    fixed = (("pitch", "8", "fixed pitch"),)
    derived = (
        ("half", "length / 2", "half the length"),
        ("pick", "n > 2 ? half : width", "a choice"),
    )
    checks = (("length - wall", "too short"),)

    @classmethod
    def build(cls, doc, name, sheet, env):
        b = Builder(doc, name, sheet, env)
        base = b.box("base", ("0", "length"), ("-width / 2", "width / 2"), ("0", "height"))
        cyl = b.cylinder("cyl", "z", ("half", "0"), "wall", ("0", "height + 1"))
        cone = b.cone("cone", "x", ("0", "height / 2"), "wall", "0", ("-1", "length + 1"))
        slot = b.slot("slot", "z", ("half", "0"), "wall / 2", "x", "pitch", ("0", "height"))
        sector = b.sector("sector", "wall * 3", ("0", "height"), "-45", "90")
        poly = b.polygon("poly", 6, "wall", ("0", "height"))
        ball = b.sphere("ball", ("0", "0", "height"), "wall")
        prism = b.prism("prism", [("0", "0"), ("width", "0", "wall / 4"), ("0", "height")], "yz", ("0", "length"))
        loft = b.loft("loft", [([("0", "0"), ("wall", "0"), ("0", "wall")], "0"),
                               ([("0", "0"), ("wall / 2", "0"), ("0", "wall / 2")], "height")], "xy")
        rev = b.revolve("rev", [("0", "0"), ("wall", "0"), ("wall", "height")], ("0", "180"))
        about = b.loft_about("about", [([("1", "0"), ("2", "0"), ("1", "1")], "0"),
                                       ([("1", "0"), ("3", "0"), ("1", "2")], "90")])
        text = b.shapestring("text", "label", "'sans", "height / 2", ("0", "0"))
        ext = b.extrude("ext", text, "wall", "height")
        flat = b.extrude("flat", text, "wall")
        row = b.array("row", cyl, "x", "n", "0", "pitch")
        grid = b.grid("grid", poly, {"x": ("n", "0", "pitch"), "y": ("2", "-pitch / 2", "pitch")})
        ring = b.polar("ring", ball, "n + 1", "360")
        chosen = b.choose("n > 2", lambda: b.box("big", ("0", "1"), ("0", "1"), ("0", "pick")),
                          lambda: b.sphere("small", ("0", "0", "0"), "pick"))
        studs = b.series("stud", "n", lambda i: b.cylinder("stud", "z", (f"{i} * pitch", "0"), "1", ("0", "1")))
        moved = b.move(chosen, ("half", None, "-height"))
        turned = b.turn(moved, "z", "90")
        xmin, xmax = b.extent(base, "x")
        mark = b.box("mark", (xmin, xmax), ("0", "1"), ("0", "1"))
        cut_plane = b.beyond("plane", (0.7071067811865475, 0.0, -0.7071067811865475), "(length - wall) * 0.7071067811", "1000")
        cut_low = b.beyond("low", (0, 0, -1), "0")
        collar = b.part(Collar, "collar", {"bore": "wall", "wall": "wall / 2", "tall": "height"})
        same = b.part(Collar, "same", {"bore": "half", "wall": "wall", "tall": "pick"})
        both = b.common("both", [base, b.fuse(None, [cone, slot])])
        body = b.fuse("body", [both, sector, prism, loft, rev, about, ext, flat, row, grid, ring,
                               studs, turned, mark, collar, same])
        cut = b.cut("cut", body, [cut_plane, cut_low])
        return b.finish(b.compound(None, [cut]))


def main(out):
    os.makedirs(out, exist_ok=True)
    Everything.__module__ = "everything"  # its key
    with open(os.path.join(out, "everything.prim"), "w", encoding="utf-8") as f:
        f.write(dumps(record(Everything)))
    print(f"wrote {out}/everything.prim")

    def decl(d):
        return {"params": [list(p) for p in d.params], "derived": [list(x) for x in d.derived],
                "checks": [list(c) for c in d.checks]}

    offsets = [
        {},
        {"grow": "c"},
        {"grow": "c", "face": "0"},
        {"grow": "-e", "face": "0", "widen": "printer_width_offset"},
        {"grow": "c + e", "face": "c", "groove": True},
        {"grow": "-(a - b)", "face": "-c", "widen": "w", "groove": True},
        {"grow": "0", "face": "0", "groove": True},
    ]
    cases = {
        "declare": {"": decl(Dovetail.declare()), "groove": decl(Dovetail.declare(groove=True))},
        "points": [[o, [list(p) for p in Dovetail.points(**o)]] for o in offsets],
    }
    with open(os.path.join(out, "dovetail.json"), "w", encoding="utf-8") as f:
        json.dump(cases, f, indent=1)
    print(f"wrote {out}/dovetail.json")

    exports = []
    for key, values in EXPORTS:
        exports.append([key, values, dumps(export(key, dict(values)))])
    with open(os.path.join(out, "export.json"), "w", encoding="utf-8") as f:
        json.dump(exports, f, indent=1, ensure_ascii=False)
    print(f"wrote {out}/export.json")


# Exports at values: a primitive, a recipe, an assembly, a text value.
EXPORTS = [
    ("pin", [["height", "12"]]),
    ("hinge", [["length", "40"], ["rings", "5"]]),
    ("edge_run", [["key", "'SFS"], ["run", "250"]]),
    ("support_pair", [["split", "1"]]),
    ("hybrid_case", [["length", "400"], ["rail_on", "0"], ["key_x", "'SFS"]]),
]


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "prim", "tests", "builder"))
