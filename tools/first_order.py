"""The values a check tries for each first order parameter of a recipe or
assembly (docs/PLAN.md, C2): FreeCAD's file, its cells changed to them and
recomputed, must lay out as the layout does.

    python3 tools/first_order.py hybrid_case     # print them

Each value is tried alone, the rest at their defaults:

- **a key** (text): each letter its rows take, alone; then keys of 2 letters
  up to the rows' `slots`, the letters taken in turn, so a long key falls
  back or fails a check where the recipe says it does;
- **an on / off** (a default of 0 or 1): the other;
- **an angle** (named `*_angle`): 45 and 90;
- **any other number** (a default worked out at the defaults): 0.75 and 1.25
  times it.

STRUCTURE adds, by hand, the values where what is placed changes for a
reason the sweep can't see (a width either side of where the rail drops).

Plain Python: no FreeCAD needed.
"""

import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, ROOT)

from primlib.recipe import recipe_names  # noqa: E402

# Values where what is placed changes, found from the recipe's derived names.
STRUCTURE = {
    "hybrid_case": [
        # rail_dropped flips at a width of about 202.6 (the notch no longer fits).
        {"width": "205"}, {"width": "200"},
        # rail_show: too narrow even for the dropped rail's plain pieces.
        {"width": "150"}, {"width": "120", "rail_on": "0"},
        # The lid open with the rail off: the joint over what the choice leaves.
        {"open_angle": "90", "rail_on": "0"},
    ],
}


def _letters(doc, name, seen=None):
    """The letters the rows that `name` reaches take: a row in a part whose
    bind is `name` (followed into recipes by the name it is bound to)."""
    seen = seen if seen is not None else set()
    if (id(doc), name) in seen:
        return ""
    seen.add((id(doc), name))
    out = ""
    if name in {p["name"] for p in doc["params"]}:
        for node in doc.get("place", []):
            if node.get("op") == "row":
                out += "".join(node["pieces"])
    for part in doc.get("parts", []):
        used = doc["uses"][part["primitive"]]
        if "place" not in used:
            continue
        for inner, expr in part["bind"].items():
            if expr.strip() == name:
                out += _letters(used, inner, seen)
    return "".join(dict.fromkeys(out))


def _slots(doc, name):
    """The `slots` of the recipe whose row `name` reaches (the inner one)."""
    best = None
    for part in doc.get("parts", []):
        used = doc["uses"][part["primitive"]]
        if "place" in used and any(e.strip() == name for e in part["bind"].values()):
            inner = [k for k, e in part["bind"].items() if e.strip() == name][0]
            s = _slots(used, inner) or used.get("slots")
            best = s if best is None else min(best, s)
    return best


def _number(text):
    return float(text) if isinstance(text, (int, float)) else float(str(text).lstrip("="))


def variants(doc):
    """[{name: value}, ...]: each first order parameter's values to try."""
    env = recipe_names(doc)
    out = []
    for p in doc["params"]:
        if not p.get("first_order"):
            continue
        name, default = p["name"], str(p["default"])
        if default.startswith("'"):
            letters = _letters(doc, name) or default[1:]
            slots = _slots(doc, name) or doc.get("slots", 1)
            keys = list(letters) + ["".join(letters[i % len(letters)] for i in range(n)) for n in range(2, slots + 1)]
            out += [{name: "'" + k} for k in keys if "'" + k != default]
            continue
        v = env[name]
        if name.endswith("_angle"):
            tries = [45, 90]
        elif v in (0, 1) and not default.startswith("="):
            tries = [1 - v]
        else:
            tries = [v * 0.75, v * 1.25]
        out += [{name: f"{t:g}"} for t in tries]
    return out + STRUCTURE.get(doc["primitive"], [])


if __name__ == "__main__":
    from primlib.prim import export

    for key in sys.argv[1:]:
        for v in variants(export(key)):
            print(key, v)
