"""Every recipe and assembly built in FreeCAD (primlib/recipe_freecad.py)
against primlib/recipe.py's layout, its reference: the links shown (in a
joint's App::Part too), their masters and places, the Status cell and the
print list.

    tools/run.sh tools/recipe_check.py [--first-order] [KEY ...]

For each recipe: built at its defaults, then its sheet cells changed to
other values (tools/view4d_fixtures.py's RECIPE_VARIANTS) and recomputed,
without building again: the layout must follow. Then saved, opened again
and checked once more (FreeCAD has dropped parentheses on saving).

`--first-order` also tries every first order parameter's values
(tools/first_order.py: each key's letters and lengths, the other side of an
on / off, a number smaller and larger) and the values where what is placed
changes: FreeCAD's file must stay parametric in all of them (docs/PLAN.md,
C2). KEY limits it to those recipes and assemblies. `--shard=K/N` tries
only every Nth of the changed values from the Kth (and saves and reopens only
in shard 1), so N runs side by side share a slow recipe's values.
"""

import os
import sys
import tempfile

import FreeCAD as App

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, ROOT)

from primlib.core import document_sheet  # noqa: E402
from primlib.expr import freecad  # noqa: E402
from primlib.prim import export  # noqa: E402
from primlib.assemblies import available as assemblies  # noqa: E402
from primlib.recipe import layout, leaf_parts, recipe_checks  # noqa: E402
from primlib.recipe_freecad import make_recipe, placed, print_list  # noqa: E402
from primlib.recipes import available  # noqa: E402
from tools.first_order import variants as first_order_variants  # noqa: E402
from tools.view4d_fixtures import RECIPE_VARIANTS  # noqa: E402


def close(a, b):
    return abs(a - b) <= 1e-6 * max(1.0, abs(a), abs(b))


def beyond_target(status):
    """A Status that is the FreeCAD target's own limit (a key or a series
    past `slots`), which layout() doesn't have (docs/FORMAT.md, What the
    FreeCAD target accepts): the file refuses values Rust accepts, as it
    should."""
    return isinstance(status, str) and (": the key is longer than " in status or ": more than " in status)


def compare(tree, name, doc, values):
    """Differences between FreeCAD's links and layout() at `values`; and,
    at values the layout accepts, any object that didn't recompute, shown or
    hidden (a hidden master is bound to its defaults so that it still
    builds)."""
    sheet = document_sheet(doc)
    group = doc.getObject(name)
    failed = recipe_checks(tree, values)
    status = sheet.get(f"{name}_Status")
    if failed:
        return [] if status == failed[0] else [f"Status {status!r}, want {failed[0]!r}"]
    if status != "OK":
        if beyond_target(status):
            return []
        return [f"Status {status!r}, want 'OK'"]
    # Valid values: everything recomputes, hidden masters too.
    broken = sorted(o.Label for o in doc.Objects if "Invalid" in o.State or "Error" in o.State)
    if broken:
        more = f" and {len(broken) - 6} more" if len(broken) > 6 else ""
        return [f"didn't recompute: {', '.join(broken[:6])}{more}"]
    leaves = leaf_parts(tree, values)
    master = {k: f"{name} {k}" + (" mirrored" if v["mirror"] else "") for k, v in leaves.items()}
    want = [(p.name, master[p.part], p.rotation, p.at) for p in layout(tree, values)]
    got = placed(group)
    out = []
    # A part that prints as other pieces (`prints`) is on the list as those.
    printed = sorted(f"{name} {k} (as printed)" if v.get("prints") else master[k]
                     for k, v in leaves.items() if v["print"])
    if print_list(doc, name) != printed:
        out.append(f"print list {print_list(doc, name)}, want {printed}")
    if [w[:2] for w in want] != [g[:2] for g in got]:
        return [f"links {[g[:2] for g in got]}, want {[w[:2] for w in want]}"]
    for (label, _, wr, wa), (_, _, gr, ga) in zip(want, got):
        if not all(close(a, b) for a, b in zip(sum(wr, ()), sum(gr, ()))) or not all(
                close(a, b) for a, b in zip(wa, ga)):
            out.append(f"{label}: {gr} {ga}, want {wr} {wa}")
    return out


def set_values(tree, name, doc, values):
    """The recipe's cells changed to `values` (the rest back to defaults).
    A formula (`=length / 3`) is over the recipe's names, written as their
    cells' aliases, as `make_recipe` writes it."""
    sheet = document_sheet(doc)
    aliases = {p["name"]: f"{name}_{p['name']}" for p in tree["params"]}
    for p in tree["params"]:
        v = str(values.get(p["name"], p["default"]))
        cell = sheet.getCellFromAlias(aliases[p["name"]])
        if not v.startswith("'"):
            v = "=" + freecad(v.lstrip("="), tree["slots"], aliases)
        sheet.set(cell, v)
    doc.recompute()


args = sys.argv[1:]
sweep = "--first-order" in args
shard = next((a.split("=", 1)[1] for a in args if a.startswith("--shard=")), None)
k_of, n_of = map(int, shard.split("/")) if shard else (1, 1)
only = [a for a in args if not a.startswith("--")]
lines, bad, n = [], 0, 0
tmp = tempfile.mkdtemp()
for key in list(available()) + list(assemblies()):
    if only and key not in only:
        continue
    tree = export(key)
    name = "".join(w.title() for w in key.split("_"))
    doc = App.newDocument(f"recipe_{key}")
    make_recipe(tree, doc, name)
    changed = RECIPE_VARIANTS.get(key, []) + (first_order_variants(tree) if sweep else [])
    runs = [{}] + changed[k_of - 1::n_of] + [{}]
    for values in runs:
        set_values(tree, name, doc, values)
        try:
            diff = compare(tree, name, doc, values)
        except Exception as e:  # the layout itself refusing: say so, and go on
            diff = [f"layout: {type(e).__name__}: {e}"]
        n += 1
        bad += bool(diff)
        lines += [f"  {key} {values}: {d}" for d in diff]
        if sweep:
            os.write(2, f"{key} {values}: {'ok' if not diff else 'DIFFERS'}\n".encode())
            for d in diff:
                os.write(2, f"    {d[:2000]}\n".encode())
    if k_of != 1:
        App.closeDocument(doc.Name)
        continue
    path = os.path.join(tmp, f"{key}.FCStd")
    doc.saveAs(path)
    App.closeDocument(doc.Name)
    doc = App.openDocument(path)
    doc.recompute()
    for values in runs[1:2] + [{}]:
        set_values(tree, name, doc, values)
        diff = compare(tree, name, doc, values)
        n += 1
        bad += bool(diff)
        lines += [f"  {key} {values}, reopened: {d}" for d in diff]
    App.closeDocument(doc.Name)
    os.remove(path)
os.rmdir(tmp)
lines.insert(0, f"{n} layouts compared, {bad} differ")
os.write(1, ("\n".join(lines) + "\n").encode())
