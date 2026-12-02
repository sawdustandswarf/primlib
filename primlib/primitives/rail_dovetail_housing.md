<!-- Generated from rail_dovetail_housing.html by `primlib markdown`: edit the generator, not this file. -->

# Dovetail rail housing

`primlib/primitives/rail_dovetail_housing.py` · class `RailDovetailHousing` · [all primitives](../../index.md)

The receiver for a `rail_dovetail`: a block `block_width` across, `block_depth` deep and `length` long with the slot the rail slides in, the rail grown by `clearance` (25 by 6 by 20 at the defaults). It is `rail15_housing` with the rail's `width` free, and at `width` 15 it is `rail15_housing`, solid for solid. Its `width` and `depth` must match the rail's. Not yet printed on its own.

**Frame:** the rail's: the slot runs along x from 0 to `length`, centred on y = 0; the mating face, `clearance` off the rail's root, at z = -`clearance`, and the block below it, down to z = -`clearance` - `block_depth`.

**Slot:** the rail's profile grown by `clearance` normal to every face, so its widest point is `width` + 2 x `clearance` and the rounds stay concentric; the lip is sharp from a clearance of 0.20 up. `end_taper` lead-ins open the mouth at both ends, and the housing's own `printer_width_offset` widens the slot in the model, half to each side.

**In an assembly:** `body()` returns the block and, as a cut tool, the slot, reaching 1 above the face and past both ends: to put several slots side by side, cut each slot tool from one block (`rail_catch` does).

**Print:** on its back, the slot up: the slot's flanks lean in 30 deg from the vertical, so it needs no supports.

## Isometric View

![isometric view](figures/rail_dovetail_housing-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/rail_dovetail_housing-2.svg)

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
| `clearance` | `0.20` | the gap between the printed rail and housing, normal to every face, per side |
| `length` | `20` | along x |
| `depth` (D) | `4` | the depth of the tapered part, root to tip |
| `block_width` | `25` | across, y |
| `block_depth` (C) | `6` | down from the mating face, z |
| `end_taper` | `0` | lead-ins at both ends: 0 none; otherwise how far the profile changes at the very end, normal to its faces, over the same length along x, so at 45 deg |
| `printer_width_offset` | `0` | added to the slot's width in the model, half to each side, so that the slot prints at its design width; the housing's own value, not part of the fit |

## Fit with Dovetail rail

A rail of the same width slid in, built at the same origin: the [dovetail rail](rail_dovetail.md) takes this part's values of `width`, `length`, `depth`, `end_taper`, `printer_width_offset`; its own parameters keep their defaults. Both are cut across at x = 10, halfway along.

![section through the axis](figures/rail_dovetail_housing-3.svg)

*Dovetail rail housing (blue) with dovetail rail (orange) at the defaults, looking along -x (y across, z up).*

Check of the two sections: no interference. Minimum clearance **0.2 mm**, at e5.

The mate's faces within 1 mm of this part, numbered e0, e1, … round the mate's section:

| mate face | kind | from → to (y, z) | closest point on mate (y, z) | clearance (mm) |
| --- | --- | ---: | ---: | ---: |
| e0 | arc r 0.2 | -6.269, 0 → -6.096, -0.3 | -6.269, 0 | 0.2 |
| e1 | line | -6.096, -0.3 → -7.366, -2.5 | -6.096, -0.3 | 0.2 |
| e2 | arc r 1 | -6.5, -4 → -7.366, -2.5 | -6.5, -4 | 0.2 |
| e3 | line | -6.5, -4 → 6.5, -4 | -6.5, -4 | 0.2 |
| e4 | arc r 1 | 7.366, -2.5 → 6.5, -4 | 7.366, -2.5 | 0.2 |
| e5 | line | 7.366, -2.5 → 6.096, -0.3 | 7.366, -2.5 | 0.2 |
| e6 | arc r 0.2 | 6.096, -0.3 → 6.269, 0 | 6.096, -0.3 | 0.2 |
| e7 | line | 6.269, 1 → 6.269, 0 | 6.269, 0 | 0.2 |
| e9 | line | -6.269, 1 → -6.269, 0 | -6.269, 0 | 0.2 |

![section through the axis](figures/rail_dovetail_housing-4.svg)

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
| `grow` | `clearance / tan(angle / 2)` | 0.346 | how far clearance moves the sharp corners |
| `floor_hw` | `tip_hw + grow` | 8.578 | slot floor half-width, sharp |
| `mouth_hw` | `root_hw + grow` | 6.269 | slot mouth half-width, sharp |
| `lip_end` | `mouth_hw + t_root + 3` | 9.615 | past the lip, over the mating face |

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
| `clearance` | clearance must be positive |
| `block_depth - depth - end_taper` | block\_depth leaves no floor under the lead-ins |
| `depth / sin(angle) - t_tip - t_root` | depth is too small: the flanks are too short for their radii |
| <details><summary>expression</summary><code>block_width / 2 - floor_hw - end_taper / tan(angle / 2) - printer_width_offset / 2</code></details> | block\_width leaves no wall beside the slot |
| `block_depth - depth` | block\_depth leaves no floor under the slot |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "RailDovetailHousing: Dovetail rail housing",
# aliases RailDovetailHousing_width, RailDovetailHousing_clearance, ...
obj = primlib.make("rail_dovetail_housing", doc, "RailDovetailHousing")
obj = primlib.make("rail_dovetail_housing", doc, "RailDovetailHousing", width='15', clearance='0.20')   # starting values

# into another sheet, or with plain shared aliases (width, ...)
obj = primlib.make("rail_dovetail_housing", doc, "RailDovetailHousing", sheet=sheet)
obj = primlib.make("rail_dovetail_housing", doc, "RailDovetailHousing", prefix="")

# or drive params from expressions you already have
obj = primlib.make("rail_dovetail_housing", doc, "RailDovetailHousing", sheet=sheet,
                 bind={"width": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Dovetail rail housing**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "rail_dovetail_housing"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "rail_dovetail_housing",
  "title": "Dovetail rail housing",
  "params": {
    "width": 15,
    "clearance": 0.2,
    "length": 20,
    "depth": 4,
    "block_width": 25,
    "block_depth": 6,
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
  "primitive": "rail_dovetail_housing_pair",
  "title": "Two dovetail rail housings",
  "params": {
    "width": 15,
    "clearance": 0.2,
    "length": 20,
    "depth": 4,
    "block_width": 25,
    "block_depth": 6,
    "end_taper": 0,
    "printer_width_offset": 0,
    "spacing": 30
  },
  "parts": [
    {"name": "rail_dovetail_housing", "primitive": "rail_dovetail_housing"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "rail_dovetail_housing", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "rail_dovetail_housing", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | not signed off |
| Drawing | not signed off |
