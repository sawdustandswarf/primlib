"""The Rust FreeCAD writer (`primlib fcstd`) against the Python's FreeCAD
target: for each primitive the writer takes (all of them, or the KEYs
given), and for each .prim FILE given, the .FCStd it writes is opened in
FreeCAD and recomputed. A primitive must agree with make(), a FILE with
replay(): every object valid, the part valid, the same solids, volume and
bounding box, and the same sheet (each cell's content and alias); then
again after the first number parameter's cell is changed in both (a whole
number by 1, any other by 5%), so the sizes are live expressions, not numbers.

    tools/run.sh tools/fcstd_check.py [KEY|FILE.prim ...]
"""

import os
import subprocess
import sys
import tempfile

import FreeCAD as App

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, ROOT)

import primlib as lib  # noqa: E402
from primlib.prim import replay  # noqa: E402

BIN = os.path.join(ROOT, "target", "release", "primlib")


def measure(doc, obj):
    if obj is None or obj.Shape.isNull():
        return {"built": False, "broken": [o.Name for o in doc.Objects if "Invalid" in o.State]}
    s, bb = obj.Shape, obj.Shape.BoundBox
    cells = {}
    sheet = doc.getObject("Params")
    for a in sheet.getUsedCells():
        cells[a] = (sheet.getContents(a), sheet.getAlias(a))
    broken = [o.Name for o in doc.Objects if "Invalid" in o.State or "Error" in o.State]
    return {"valid": s.isValid(), "solids": len(s.Solids), "volume": s.Volume,
            "box": [bb.XMin, bb.YMin, bb.ZMin, bb.XMax, bb.YMax, bb.ZMax],
            "cells": cells, "broken": broken}


def same(a, b):
    if a.get("built", True) != b.get("built", True):
        return ["built"] + [f"broken {b['broken']}"] * bool(b.get("broken"))
    if "volume" not in a:
        return []
    out = [k for k in ("valid", "solids", "cells") if a[k] != b[k]]
    if abs(a["volume"] - b["volume"]) > 1e-6 * max(1, abs(a["volume"])):
        out.append("volume")
    if any(abs(x - y) > 1e-6 for x, y in zip(a["box"], b["box"])):
        out.append("box")
    if b["broken"]:
        out.append(f"broken {b['broken']}")
    return out


def written(target, path, name):
    r = subprocess.run([BIN, "fcstd", target, "--name", name, "-o", path], capture_output=True, text=True)
    return r.returncode == 0, r.stderr.strip()


def edited(doc, obj):
    """The part measured now, and after the first number parameter's cell
    grows (a whole number by 1, any other by 5%)."""
    before = measure(doc, obj)
    if obj is None:
        return before, before
    sheet = doc.getObject("Params")
    for a in sorted(sheet.getUsedCells(), key=lambda c: (int(c[1:]), c[0])):
        content = sheet.getContents(a)
        if a.startswith("B") and sheet.getAlias(a) and content.replace(".", "", 1).isdigit() and float(content):
            sheet.set(a, str(int(content) + 1) if content.isdigit() else repr(float(content) * 1.05))
            doc.recompute()
            return before, measure(doc, obj)
    return before, before


def opened(path):
    doc = App.openDocument(path)
    doc.recompute()
    obj = next((o for o in doc.Objects if hasattr(o, "PrimlibPrimitive")), None)
    try:
        return edited(doc, obj)
    finally:
        App.closeDocument(doc.Name)


def reference(make):
    doc = App.newDocument("ref")
    try:
        obj = make(doc)
        doc.recompute()
        return edited(doc, obj)
    finally:
        App.closeDocument(doc.Name)


def reference_of(target, key, name):
    if target.endswith(".prim"):
        return reference(lambda doc: replay(target, doc, name))
    return reference(lambda doc: lib.make(key, doc, name))


targets = sys.argv[1:] or [k for k in lib.available()]
lines, bad, skipped = [], 0, []
with tempfile.TemporaryDirectory() as tmp:
    for target in targets:
        key = os.path.splitext(os.path.basename(target))[0]
        name = "".join(w.capitalize() for w in key.split("_")) or "P"
        path = os.path.join(tmp, f"{key}.FCStd")
        ok, err = written(target, path, name)
        if not ok:
            skipped.append(f"{key} ({err.removeprefix('primlib: ')})")
            continue
        (want, want_edit), (got, got_edit) = reference_of(target, key, name), opened(path)
        differ = same(want, got) + [f"edited: {d}" for d in same(want_edit, got_edit) if d != "cells"]
        if want_edit.get("volume") == want.get("volume") and "volume" in want:
            differ.append("the edit changed nothing")
        if differ:
            bad += 1
            lines.append(f"  DIFFER {key}: {', '.join(differ)}")
            for k in ("volume", "solids", "valid", "box"):
                lines.append(f"      {k}: python {want.get(k)}, rust {got.get(k)}")
            if "cells" in differ:
                for a in sorted(set(want["cells"]) | set(got["cells"])):
                    if want["cells"].get(a) != got["cells"].get(a):
                        lines.append(f"      {a}: python {want['cells'].get(a)}, rust {got['cells'].get(a)}")
        else:
            lines.append(f"  same   {key}: volume {want.get('volume', 0):.4f}")
lines.insert(0, f"{len(targets) - len(skipped)} written and compared, {bad} differ")
lines += [f"  not written: {s}" for s in skipped]
os.write(1, ("\n".join(lines) + "\n").encode())
