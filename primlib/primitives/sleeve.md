<!-- Generated from sleeve.html by `primlib markdown`: edit the generator, not this file. -->

# Sleeve

`primlib/primitives/sleeve.py` · class `Sleeve` · [all primitives](../../index.md)

A hollow barrel that rides a retained pin with a uniform running clearance: the bore is the pin's clearance envelope, every pin face offset by `tolerance` along its own normal, so the gap measured normal to the faces is `tolerance` everywhere -- flanks and shaft alike.

**Frame:** the axis along z, the pin segment it rides from z = 0 to `height`; the origin is the centre of its bottom end.

**Bore:** the envelope's flank cones, at the pin's flank `angle`, open from the ridge ring down into the throat (diam / 2 + tolerance). A pin flare cannot pass the throat, which is what retains the sleeve on the pin.

**Outside:** a cylinder `diam_outer` whose ends are 45-degree W flanks, `rim_h` high, rising from the ridge ring, where the bore flank meets the end face. Two stacked sleeves meet only along that ring.

**End gap:** `end_gap` shortens the sleeve by end\_gap / 2 at each end, so sleeves stacked on pin segments of the same `height` stand `end_gap` apart at their ridge rings (needed for print-in-place). The bore is still the pin's envelope, so the ridge ring moves in to where that envelope crosses the shortened end face.

## Isometric View

![isometric view](figures/sleeve-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/sleeve-2.svg)

## Parameter reference

| name | default | note |
| --- | --- | --- |
| `height` | `10` | sleeve height, one pin segment |
| `diam` | `6` | pin shaft diameter |
| `diam_end` | `10` | pin flare diameter |
| `angle` | `45 deg` | pin flare flank angle to the end face |
| `diam_outer` | `13` | sleeve outside diameter |
| `tolerance` | `0.1` | running clearance, normal to every pin face |
| `end_gap` | `0` | gap to the next stacked sleeve (half at each end) |

## Fit with Retained pin

The retained pin the sleeve rides, one segment long. Its parameters follow this part's; the rest keep the [retained pin](pin.md) defaults.

| pin param | bound to |
| --- | --- |
| `height` | `height` |
| `diam` | `diam` |
| `diam_end` | `diam_end` |
| `angle` | `angle` |

![section through the axis](figures/sleeve-3.svg)

*Sleeve (blue) with retained pin (orange) at the defaults. Mate vertices are numbered p0, p1, …*

Check of the two sections: no interference. Minimum clearance **0.1 mm**, at p3–p4.

| mate face | closest point on mate (r, z) | closest point on this part (r, z) | clearance (mm) |
| --- | ---: | ---: | ---: |
| p0–p1 | 5, 0 | 5.071, 0.071 | 0.1 |
| p1–p2 | 5, 0 | 5.071, 0.071 | 0.1 |
| p2–p3 | 3, 7.959 | 3.1, 7.959 | 0.1 |
| p3–p4 | 5, 10 | 5.071, 9.929 | 0.1 |
| p4–p5 | 5, 10 | 5.071, 9.929 | 0.1 |

![section through the axis](figures/sleeve-4.svg)

*Detail at the minimum clearance (p3–p4), 1.2 mm square.*

![section through the axis](figures/sleeve-5.svg)

*Detail at p2, flare cone meets the shaft: clearance 0.108 mm, 1.299 mm square.*

## Section

![isometric view](figures/sleeve-6.svg)

*Isometric view at the defaults, from the front, right and above, enlarged, the front right quarter (x > 0, y &lt; 0) cut away: the cut faces hatched, the origin marked, the local x, y and z axes beside it.*

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `outer_r` | `diam_outer / 2` | 6.5 | outside radius |
| `throat_r` | `diam / 2 + tolerance` | 3.1 | bore radius at the waist |
| `flare_r` | `diam_end / 2 + tolerance / tan(angle / 2)` | 5.241 | envelope flare radius (at z = -tolerance) |
| `bottom` | `end_gap / 2` | 0 | lowest point (bottom ridge ring) |
| `top` | `height - end_gap / 2` | 10 | highest point (top ridge ring) |
| `ridge_r` | `flare_r - (tolerance + bottom) / tan(angle)` | 5.141 | ridge ring: envelope flank at the end face |
| `valley_z` | `(ridge_r - throat_r) * tan(angle)` | 2.041 | height of each bore flank cone |
| `rim_h` (C) | `outer_r - ridge_r` | 1.359 | height of each outer flank |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `diam_end - diam` | diam\_end must exceed diam |
| `outer_r - ridge_r` | diam\_outer leaves no wall around the pin flare |
| `end_gap < 0 ? 0 : 1` | end\_gap must not be negative |
| `valley_z` | end\_gap is too large: the end face misses the bore flank |
| `top - bottom - 2 * rim_h` | height is too small for the outer flanks |
| `top - bottom - 2 * valley_z` | height is too small for the bore flanks |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "Sleeve: Sleeve",
# aliases Sleeve_height, Sleeve_diam, ...
obj = primlib.make("sleeve", doc, "Sleeve")
obj = primlib.make("sleeve", doc, "Sleeve", height='10', diam='6')   # starting values

# into another sheet, or with plain shared aliases (height, ...)
obj = primlib.make("sleeve", doc, "Sleeve", sheet=sheet)
obj = primlib.make("sleeve", doc, "Sleeve", prefix="")

# or drive params from expressions you already have
obj = primlib.make("sleeve", doc, "Sleeve", sheet=sheet,
                 bind={"height": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Sleeve**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, a sketch `<name>_sketch` whose vertex *i* is held by constraints `ri` and `zi`, and the `Part::Revolution` `<name>`, tagged `PrimlibPrimitive = "sleeve"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "sleeve",
  "title": "Sleeve",
  "params": {
    "height": 10,
    "diam": 6,
    "diam_end": 10,
    "angle": 45,
    "diam_outer": 13,
    "tolerance": 0.1,
    "end_gap": 0
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "sleeve_pair",
  "title": "Two sleeves",
  "params": {
    "height": 10,
    "diam": 6,
    "diam_end": 10,
    "angle": 45,
    "diam_outer": 13,
    "tolerance": 0.1,
    "end_gap": 0,
    "spacing": 30
  },
  "parts": [
    {"name": "sleeve", "primitive": "sleeve"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "sleeve", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "sleeve", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | changed since v0.1 RB 2026-11-26 |
| Drawing | v0.1 RB 2026-11-26 |
