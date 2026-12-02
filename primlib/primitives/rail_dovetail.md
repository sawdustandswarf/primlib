<!-- Generated from rail_dovetail.html by `primlib markdown`: edit the generator, not this file. -->

# Dovetail rail

`primlib/primitives/rail_dovetail.py` · class `RailDovetail` · [all primitives](../../index.md)

A sliding dovetail rail: the `rail15` profile with its `width` free, `length` long and `depth` deep (15 by 20 by 4 at the defaults). Use `rail15` where the 15.00 rail is meant, and this one where a design needs another width, such as `rail_catch`'s narrower rails side by side. At `width` 15 it is `rail15`, solid for solid. Not yet printed on its own.

**Frame:** the rail runs along x from 0 to `length`, centred on y = 0, its root at z = 0, its tip face at z = -`depth`, and its support above the root, up to z = `base_depth`. A `rail_dovetail_housing` of the same width, built at the same origin, sits around it, mated.

**Profile:** `rail15`'s, fixed: the flanks at `angle` 60 to the tip face, the tip corners rounded `tip_radius` 1 and the root corners `root_radius` 0.2. The `width` is measured as `rail15`'s is, between vertical tangents to the tip radii, what calipers read. The flanks' slope and the corners don't change with it, so each side's overhang is `depth` / tan(`angle`) whatever the width, the tip face's flat is `width` - 2 x `tip_radius`, and the root narrows as the width does: `depth` must leave a root (the checks say so).

**Support:** `base_depth` above the root. The root radius runs its full turn into the support's underside, so `base_depth` must be more than 0. With `base_width` -1 the support is as wide as the root and its radius; otherwise `base_width` must be wider than that (rebuild after changing its sign).

**Lead-ins:** `end_taper`, 0 (off) by default: over the last `end_taper` of each end the profile shrinks by `end_taper`, normal to its faces, so at 45 deg along x; the support doesn't change (rebuild after turning it on or off). `printer_width_offset` is added to the width in the model, half to each side, across y only; it isn't part of the fit.

**Print:** on its support, the tip face up: the flanks lean out 30 deg from the vertical, so it needs no supports.

## Isometric View

![isometric view](figures/rail_dovetail-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/rail_dovetail-2.svg)

## Fixed parameters

These define the part. They aren't for changing, and are read only on the sheet.

| name | value | note |
| --- | ---: | --- |
| `angle` | 60 | the slope of the sides, flank to the tip face, deg |
| `tip_radius` | 1 | the radius of the two tip corners |
| `root_radius` | 0.2 | the radius of the two root corners |

## Variable parameters

| name | default | note |
| --- | --- | --- |
| `width` | `15` | the outside width, between vertical tangents to the tip radii, what calipers read |
| `length` | `20` | along x |
| `depth` (C) | `4` | the depth of the tapered part, root to tip |
| `base_depth` (D) | `1` | the depth of the support on the root, up from it |
| `base_width` | `-1` | the width of the support; -1 (any negative): as wide as the root including its radius |
| `end_taper` | `0` | lead-ins at both ends: 0 none; otherwise how far the profile changes at the very end, normal to its faces, over the same length along x, so at 45 deg |
| `printer_width_offset` | `0` | added to the width in the model, half to each side, so that the part prints at its design width; not part of the fit |

## Fit with Dovetail rail housing

The rail slid into a housing of the same width, built at the same origin: the [dovetail rail housing](rail_dovetail_housing.md) takes this part's values of `width`, `length`, `depth`, `end_taper`, `printer_width_offset`; its own parameters keep their defaults. Both are cut across at x = 10, halfway along.

![section through the axis](figures/rail_dovetail-3.svg)

*Dovetail rail (blue) with dovetail rail housing (orange) at the defaults, looking along -x (y across, z up).*

Check of the two sections: no interference. Minimum clearance **0.2 mm**, at e5.

The mate's faces within 1 mm of this part, numbered e0, e1, … round the mate's section:

| mate face | kind | from → to (y, z) | closest point on mate (y, z) | clearance (mm) |
| --- | --- | ---: | ---: | ---: |
| e0 | line | -6.269, -0.2 → -7.539, -2.4 | -6.269, -0.2 | 0.2 |
| e1 | line | -12.5, -0.2 → -6.269, -0.2 | -6.269, -0.2 | 0.2 |
| e5 | line | 6.269, -0.2 → 12.5, -0.2 | 6.269, -0.2 | 0.2 |
| e6 | line | 7.539, -2.4 → 6.269, -0.2 | 7.539, -2.4 | 0.2 |
| e7 | arc r 1.2 | 7.539, -2.4 → 6.5, -4.2 | 7.539, -2.4 | 0.2 |
| e8 | line | -6.5, -4.2 → 6.5, -4.2 | -6.5, -4.2 | 0.2 |
| e9 | arc r 1.2 | -6.5, -4.2 → -7.539, -2.4 | -6.5, -4.2 | 0.2 |

![section through the axis](figures/rail_dovetail-4.svg)

*Detail at the minimum clearance (e5), 2.4 mm square.*

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `t_tip` | `tip_radius / tan(angle / 2)` | 1.732 | tip radius's tangent length |
| `t_root` | `root_radius / tan(angle / 2)` | 0.346 | root radius's tangent length, into a base wider than the root |
| `tip_hw` | `width / 2 + t_tip - tip_radius` | 8.232 | tip half-width, sharp |
| `root_hw` | `tip_hw - depth / tan(angle)` | 5.923 | root half-width, sharp |
| `width_check` | `2 * (tip_hw - t_tip + tip_radius)` | 15 | the width, worked back from the sharp corners |
| `base_hw` | `base_width < base_width * 0 ? root_hw + t_root : base_width / 2` | 6.269 | the support's half-width |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `length` | length must be positive |
| `0.000001 - abs(width_check - width)` | the tip radii don't come to the width |
| `root_hw + printer_width_offset / 2` | depth leaves no root |
| `end_taper >= end_taper * 0 ? 1 : 0` | end\_taper can't be negative |
| `tip_radius - end_taper` | end\_taper must be less than the tip radius |
| `length - 2 * end_taper` | length is too short for its two tapered ends |
| <details><summary>expression</summary><code>(depth - end_taper) / sin(angle) - (tip_radius - end_taper) / tan(angle / 2) - t_root</code></details> | depth is too small for end\_taper: the flanks are too short for their radii |
| `depth / sin(angle) - t_tip - t_root` | depth is too small: the flanks are too short for their radii |
| `base_depth` | base\_depth must be more than 0: the root radius needs the support |
| `base_width < base_width * 0 ? 1 : base_width / 2 - root_hw - t_root` | base\_width is narrower than the root and its radius |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "RailDovetail: Dovetail rail",
# aliases RailDovetail_width, RailDovetail_length, ...
obj = primlib.make("rail_dovetail", doc, "RailDovetail")
obj = primlib.make("rail_dovetail", doc, "RailDovetail", width='15', length='20')   # starting values

# into another sheet, or with plain shared aliases (width, ...)
obj = primlib.make("rail_dovetail", doc, "RailDovetail", sheet=sheet)
obj = primlib.make("rail_dovetail", doc, "RailDovetail", prefix="")

# or drive params from expressions you already have
obj = primlib.make("rail_dovetail", doc, "RailDovetail", sheet=sheet,
                 bind={"width": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Dovetail rail**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "rail_dovetail"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "rail_dovetail",
  "title": "Dovetail rail",
  "params": {
    "width": 15,
    "length": 20,
    "depth": 4,
    "base_depth": 1,
    "base_width": -1,
    "end_taper": 0,
    "printer_width_offset": 0
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "rail_dovetail_pair",
  "title": "Two dovetail rails",
  "params": {
    "width": 15,
    "length": 20,
    "depth": 4,
    "base_depth": 1,
    "base_width": -1,
    "end_taper": 0,
    "printer_width_offset": 0,
    "spacing": 30
  },
  "parts": [
    {"name": "rail_dovetail", "primitive": "rail_dovetail"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "rail_dovetail", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "rail_dovetail", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | not signed off |
| Drawing | not signed off |
