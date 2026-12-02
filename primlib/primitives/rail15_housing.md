<!-- Generated from rail15_housing.html by `primlib markdown`: edit the generator, not this file. -->

# 15 mm rail housing

`primlib/primitives/rail15_housing.py` · class `Rail15Housing` · [all primitives](../../index.md)

The receiver for a `rail15`: a block `block_width` (y) by `block_depth` (z) by `length` (x) with the slot cut along it, through both ends. It shares the rail's four fixed parameters, and its `depth` must match the rail's. The full dimensioned specification, with the working, is `rail15_spec.html`.

The rail has no tolerance, so the fit is all here: the slot is the rail grown by `clearance`, normal to every flat face. At the floor the radius is `tip_radius` + `clearance`, concentric with the rail's. The slot's widest point is therefore 15 + 2 x `clearance`.

**The mouth's lip is sharp at the default clearance.** Its radius is `root_radius` - `clearance`, concentric with the rail's root radius, which is 0 at a clearance of 0.20 and can't be less. So from 0.20 up the lip is a sharp corner, chosen when the part is built; below that it's rounded. Either way the gap stays `clearance`: rebuild after moving the clearance across 0.20.

**The frame is the rail's, not the block's:** the housing is centred on y = 0 and runs along x from 0 to `length`, with the rail's root at z = 0, so its mating face is at z = -`clearance` and its floor at z = -`depth` - `clearance`. A `rail15` built at the same origin sits in it, mated, whatever the clearance.

`end_taper` is an option, 0 (off) by default: lead-ins at both ends of the slot. Over the last `end_taper` of its length the slot grows by `end_taper`, normal to its faces, so at 45 degrees along x; the mating face stays where it is. Between the lead-ins the profile is exact, and that's where to measure the mouth. The choice of on or off is fixed when the part is built: rebuild after changing it.

`printer_width_offset` is added to the slot's width, half to each side, across y only, and is the housing's own value: a printer needn't move a slot as it moves a rail. The block's outside doesn't change. With different offsets the two models don't show the printed gap, and may overlap as models.

For an assembly, `body()` returns the block and, as a cut tool, the slot, reaching 1 above the face and past both ends.

## Isometric View

![isometric view](figures/rail15_housing-1.svg)

*Isometric view at the defaults, from the front, right and above: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/rail15_housing-2.svg)

## Fixed parameters

These define the part. They aren't for changing, and are read only on the sheet.

| name | value | note |
| --- | ---: | --- |
| `width` | 15 | the outside width, between vertical tangents to the tip radii, what calipers read |
| `angle` | 60 | the slope of the sides, flank to the tip face, deg |
| `tip_radius` | 1 | the radius of the two tip corners |
| `root_radius` | 0.2 | the radius of the two root corners |

## Variable parameters

| name | default | note |
| --- | --- | --- |
| `clearance` | `0.20` | the gap between the printed rail and housing, normal to every face, per side |
| `length` | `20` | along x |
| `depth` (B) | `4` | the depth of the tapered part, root to tip |
| `block_width` | `25` | across, y |
| `block_depth` (C) | `6` | down from the mating face, z |
| `end_taper` | `0` | lead-ins at both ends: 0 none; otherwise how far the profile changes at the very end, normal to its faces, over the same length along x, so at 45 deg |
| `printer_width_offset` | `0` | added to the slot's width in the model, half to each side, so that the slot prints at its design width; the housing's own value, not part of the fit |

## Shape

![drawing](figures/rail15_housing-3.svg)

*Plan view from above at the defaults: each solid's top face, with every edge below it drawn thin.*

![drawing](figures/rail15_housing-4.svg)

*Section at y = 0, looking along +y.*

## Fit with 15 mm rail

A rail slid in, built at the same origin: the [15 mm rail](rail15.md) takes this part's values of `length`, `depth`, `end_taper`, `printer_width_offset`; its own parameters keep their defaults. Both are cut across at x = 10, halfway along.

![section through the axis](figures/rail15_housing-5.svg)

*15 mm rail housing (blue) with 15 mm rail (orange) at the defaults, looking along -x (y across, z up).*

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

![section through the axis](figures/rail15_housing-6.svg)

*Detail at the minimum clearance (e5), 2.4 mm square.*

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
# appended to the document's Params sheet under "Rail15Housing: 15 mm rail housing",
# aliases Rail15Housing_clearance, Rail15Housing_length, ...
obj = primlib.make("rail15_housing", doc, "Rail15Housing")
obj = primlib.make("rail15_housing", doc, "Rail15Housing", clearance='0.20', length='20')   # starting values

# into another sheet, or with plain shared aliases (clearance, ...)
obj = primlib.make("rail15_housing", doc, "Rail15Housing", sheet=sheet)
obj = primlib.make("rail15_housing", doc, "Rail15Housing", prefix="")

# or drive params from expressions you already have
obj = primlib.make("rail15_housing", doc, "Rail15Housing", sheet=sheet,
                 bind={"clearance": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **15 mm rail housing**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "rail15_housing"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "rail15_housing",
  "title": "15 mm rail housing",
  "params": {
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
  "primitive": "rail15_housing_pair",
  "title": "Two 15 mm rail housings",
  "params": {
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
    {"name": "rail15_housing", "primitive": "rail15_housing"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "rail15_housing", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "rail15_housing", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | not signed off |
| Drawing | not signed off |
