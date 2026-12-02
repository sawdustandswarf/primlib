<!-- Generated from rail15.html by `primlib markdown`: edit the generator, not this file. -->

# 15 mm rail

`primlib/primitives/rail15.py` · class `Rail15` · [all primitives](../../index.md)

Four fixed parameters define its shape, and aren't for changing: `width` 15, `angle` 60, `tip_radius` 1 and `root_radius` 0.2. Its variable parameters are `length`, `depth`, `base_depth`, `base_width` and `printer_width_offset`. The rail has no tolerance. The full dimensioned specification, with the working, is `rail15_spec.html`.

**The width is 15.00 by design:** everything else is worked from it, and it is measured where calipers measure it, between vertical tangents to the tip radii. It doesn't depend on `depth` or on the root.

The rail runs along x from 0 to `length`, centred on y = 0, its root at z = 0, its tip at z = -`depth`, and its support above the root. A `rail15_housing` built at the same origin sits around it, mated.

The root radius is always there and always runs its full turn, into the support's underside, so the support can't be left out: `base_depth` must be more than 0. With `base_width` -1 the support is as wide as the root including its radius, so the radius ends exactly at the support's edge. Otherwise `base_width` must be wider than that. Whether `base_width` is negative is fixed when the part is built: rebuild after changing its sign.

`end_taper` is an option, 0 (off) by default: lead-ins at both ends, so the rail finds its way into a housing. Over the last `end_taper` of its length the tapered part shrinks by `end_taper`, normal to its faces, so at 45 degrees along x, the tip radius going down to match. The support doesn't change. Between the lead-ins the profile is exact, and that's where to measure the width. The choice of on or off is fixed when the part is built: rebuild after changing it.

`printer_width_offset` is added to the width in the model, half to each side, across y only, so the depth, angle and radii stay exact. It isn't part of the fit. To set it, print at 0, measure the width, and use 15 - measured.

## Isometric View

![isometric view](figures/rail15-1.svg)

*Isometric view at the defaults, from the front, right and above: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/rail15-2.svg)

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
| `length` | `20` | along x |
| `depth` (B) | `4` | the depth of the tapered part, root to tip |
| `base_depth` (C) | `1` | the depth of the support on the root, up from it |
| `base_width` | `-1` | the width of the support; -1 (any negative): as wide as the root including its radius |
| `end_taper` | `0` | lead-ins at both ends: 0 none; otherwise how far the profile changes at the very end, normal to its faces, over the same length along x, so at 45 deg |
| `printer_width_offset` | `0` | added to the width in the model, half to each side, so that the part prints at its design width; not part of the fit |

## Shape

![drawing](figures/rail15-3.svg)

*Plan view from above at the defaults: each solid's top face, with every edge below it drawn thin.*

![drawing](figures/rail15-4.svg)

*Section at y = 0, looking along +y.*

## Fit with 15 mm rail housing

The rail slid into a housing built at the same origin: the [15 mm rail housing](rail15_housing.md) takes this part's values of `length`, `depth`, `end_taper`, `printer_width_offset`; its own parameters keep their defaults. Both are cut across at x = 10, halfway along.

![section through the axis](figures/rail15-5.svg)

*15 mm rail (blue) with 15 mm rail housing (orange) at the defaults, looking along -x (y across, z up).*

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

![section through the axis](figures/rail15-6.svg)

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
| <details><summary>expression</summary><code>(depth - end_taper) / sin(angle) - (tip_radius - end_taper) / tan(angle / 2) - t_root</code></details> | depth is too small for end\_taper: the flanks are too short for their radii |
| `depth / sin(angle) - t_tip - t_root` | depth is too small: the flanks are too short for their radii |
| `base_depth` | base\_depth must be more than 0: the root radius needs the support |
| `base_width < base_width * 0 ? 1 : base_width / 2 - root_hw - t_root` | base\_width is narrower than the root and its radius |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "Rail15: 15 mm rail",
# aliases Rail15_length, Rail15_depth, ...
obj = primlib.make("rail15", doc, "Rail15")
obj = primlib.make("rail15", doc, "Rail15", length='20', depth='4')   # starting values

# into another sheet, or with plain shared aliases (length, ...)
obj = primlib.make("rail15", doc, "Rail15", sheet=sheet)
obj = primlib.make("rail15", doc, "Rail15", prefix="")

# or drive params from expressions you already have
obj = primlib.make("rail15", doc, "Rail15", sheet=sheet,
                 bind={"length": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **15 mm rail**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "rail15"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "rail15",
  "title": "15 mm rail",
  "params": {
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
  "primitive": "rail15_pair",
  "title": "Two 15 mm rails",
  "params": {
    "length": 20,
    "depth": 4,
    "base_depth": 1,
    "base_width": -1,
    "end_taper": 0,
    "printer_width_offset": 0,
    "spacing": 30
  },
  "parts": [
    {"name": "rail15", "primitive": "rail15"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "rail15", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "rail15", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | not signed off |
| Drawing | not signed off |
