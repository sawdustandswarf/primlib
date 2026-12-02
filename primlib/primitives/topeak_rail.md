<!-- Generated from topeak_rail.html by `primlib markdown`: edit the generator, not this file. -->

# Topeak rail

`primlib/primitives/topeak_rail.py` · class `TopeakRail` · [all primitives](../../index.md)

The tongue that slides in a Topeak rack. Eight fixed parameters define its shape, and aren't for changing. Its variable parameters are `length`, `base_depth`, `base_width`, `end_taper` and `printer_width_offset`. The rail has no tolerance. The full dimensioned specification, with the working, is `topeak_rail_spec.html`.

**The width is 61.40, what the print should measure.** A PETG piece modelled at 61.6 printed at 61.4 and fits a real rack, a whisker tight. So the default `printer_width_offset` is 0.2, and the default model is 61.6.

The width is measured where calipers measure it, between vertical tangents to the tip radii, and everything else is worked from it.

The rail runs along x from 0 to `length`, centred on y = 0, its root at z = 0, its tip at z = -`depth`, and its support above the root. A `topeak_rail_housing` built at the same origin sits around it, mated.

The root radius always runs its full turn, into the support's underside, so the support can't be left out: `base_depth` must be more than 0. With `base_width` -1 the support is as wide as the root including its radius, so the radius ends exactly at the support's edge. Otherwise `base_width` must be wider than that. Whether `base_width` is negative is fixed when the part is built: rebuild after changing its sign.

`end_taper` is an option, 0 (off) by default: lead-ins at both ends. Over the last `end_taper` of its length the tongue shrinks by `end_taper`, normal to its faces, so at 45 degrees along x, the groove opening with it and the tip radius going down to match. The support doesn't change. The choice of on or off is fixed when the part is built: rebuild after changing it.

`printer_width_offset` is added to the width in the model, half to each side, across y only, so the depth, angle and radii stay exact. The groove doesn't move. For another printer or filament, print at 0, measure the width, and use `width` - measured.

## Isometric View

![isometric view](figures/topeak_rail-1.svg)

*Isometric view at the defaults, from the front, right and above: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/topeak_rail-2.svg)

## Fixed parameters

These define the part. They aren't for changing, and are read only on the sheet.

| name | value | note |
| --- | ---: | --- |
| `width` | 61.4 | the outside width, between vertical tangents to the tip radii, what calipers read on the print |
| `angle` | 60 | the slope of the sides, flank to the tip face, deg |
| `depth` | 6.35 | the depth of the tongue, root to tip (1/4", set by the rack) |
| `tip_radius` | 0.7 | the radius of the two tip corners |
| `root_radius` | 1 | the radius of the two root corners |
| `groove_width` | 19.95 | the width of the centre groove at the tip face |
| `groove_depth` | 1.2 | the depth of the centre groove, up from the tip face |
| `groove_angle` | 45 | the slope of the groove's sides to the tip face, deg |

## Variable parameters

| name | default | note |
| --- | --- | --- |
| `length` | `20` | along x |
| `base_depth` (C) | `2` | the depth of the support on the root, up from it |
| `base_width` | `-1` | the width of the support; -1 (any negative): as wide as the root including its radius |
| `end_taper` | `0` | lead-ins at both ends: 0 none; otherwise how far the profile changes at the very end, normal to its faces, over the same length along x, so at 45 deg |
| `printer_width_offset` | `0.2` | added to the width in the model, half to each side, so that the part prints at its design width; 0.2 is PETG on the test printer, standing on end; not part of the fit |
| **Screws** |  |  |
| `screws` | `0` | 1 for two rows of countersunk holes up through the tongue, heads in the tip face, to screw it to a panel; 0 for none |
| `screw_y` | `18.4` | each row's line off the centre line, along y |
| `drill_inset` | `6` | the rows' first and last holes from the ends, along x |
| `nominal_spacing` | `30` | the longest pitch along a row |
| `min_spacing` | `7` | under this between the end holes, a single middle hole |
| `screw_r` | `1.4` | screw hole radius |
| `head_r` | `2.75` | countersink radius at the tip face |
| `head_h` | `2.7` | countersink depth, up from the tip face |

## Shape

![drawing](figures/topeak_rail-3.svg)

*Plan view from above at the defaults: each solid's top face, with every edge below it drawn thin.*

![drawing](figures/topeak_rail-4.svg)

*Section at y = 0, looking along +y.*

## Fit with Topeak rail housing

The rail slid into a housing built at the same origin: the [topeak rail housing](topeak_rail_housing.md) takes this part's values of `length`, `end_taper`, `printer_width_offset`; its own parameters keep their defaults. Both are cut across at x = 10, halfway along.

![section through the axis](figures/topeak_rail-5.svg)

*Topeak rail (blue) with topeak rail housing (orange) at the defaults, looking along -x (y across, z up).*

Check of the two sections: no interference. Minimum clearance **0.3 mm**, at e10.

The mate's faces within 1 mm of this part, numbered e0, e1, … round the mate's section:

| mate face | kind | from → to (y, z) | closest point on mate (y, z) | clearance (mm) |
| --- | --- | ---: | ---: | ---: |
| e0 | arc r 0.7 | -29.378, -0.3 → -28.772, -1.35 | -29.378, -0.3 | 0.3 |
| e1 | line | -40, -0.3 → -29.378, -0.3 | -29.378, -0.3 | 0.3 |
| e5 | line | 29.378, -0.3 → 40, -0.3 | 29.378, -0.3 | 0.3 |
| e6 | arc r 0.7 | 28.772, -1.35 → 29.378, -0.3 | 28.772, -1.35 | 0.3 |
| e7 | line | 30.966, -5.15 → 28.772, -1.35 | 30.966, -5.15 | 0.3 |
| e8 | arc r 1 | 30.966, -5.15 → 30.1, -6.65 | 30.966, -5.15 | 0.3 |
| e9 | line | 9.851, -6.65 → 30.1, -6.65 | 30.1, -6.65 | 0.3 |
| e10 | line | 8.651, -5.45 → 9.851, -6.65 | 8.651, -5.45 | 0.3 |
| e11 | line | -8.651, -5.45 → 8.651, -5.45 | -8.651, -5.45 | 0.3 |
| e12 | line | -9.851, -6.65 → -8.651, -5.45 | -8.651, -5.45 | 0.3 |
| e13 | line | -30.1, -6.65 → -9.851, -6.65 | -30.1, -6.65 | 0.3 |
| e14 | arc r 1 | -30.1, -6.65 → -30.966, -5.15 | -30.1, -6.65 | 0.3 |
| e15 | line | -28.772, -1.35 → -30.966, -5.15 | -28.772, -1.35 | 0.3 |

![section through the axis](figures/topeak_rail-6.svg)

*Detail at the minimum clearance (e10), 3.6 mm square.*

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
| `tip_hw - t_tip - groove_width / 2 - end_taper` | the groove and the tip radii leave no tip face between them |
| `base_depth` | base\_depth must be more than 0: the root radius needs the support |
| `base_width < base_width * 0 ? 1 : base_width / 2 - root_hw - t_root` | base\_width is narrower than the root and its radius |
| `screw_y - head_r - groove_width / 2` | the screw heads break into the groove (screw\_y) |
| `tip_hw - t_tip - screw_y - head_r` | the screw heads break out of the tip face (screw\_y) |
| `root_hw - screw_y - screw_r` | the screw holes break out of the tongue's flanks (screw\_y) |
| `head_r - screw_r` | head\_r must be more than screw\_r |
| `depth - head_h` | the countersink is deeper than the tongue |
| `span` | length is too short for drill\_inset |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "TopeakRail: Topeak rail",
# aliases TopeakRail_length, TopeakRail_base_depth, ...
obj = primlib.make("topeak_rail", doc, "TopeakRail")
obj = primlib.make("topeak_rail", doc, "TopeakRail", length='20', base_depth='2')   # starting values

# into another sheet, or with plain shared aliases (length, ...)
obj = primlib.make("topeak_rail", doc, "TopeakRail", sheet=sheet)
obj = primlib.make("topeak_rail", doc, "TopeakRail", prefix="")

# or drive params from expressions you already have
obj = primlib.make("topeak_rail", doc, "TopeakRail", sheet=sheet,
                 bind={"length": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Topeak rail**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "topeak_rail"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "topeak_rail",
  "title": "Topeak rail",
  "params": {
    "length": 20,
    "base_depth": 2,
    "base_width": -1,
    "end_taper": 0,
    "printer_width_offset": 0.2,
    "screws": 0,
    "screw_y": 18.4,
    "drill_inset": 6,
    "nominal_spacing": 30,
    "min_spacing": 7,
    "screw_r": 1.4,
    "head_r": 2.75,
    "head_h": 2.7
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "topeak_rail_pair",
  "title": "Two topeak rails",
  "params": {
    "length": 20,
    "base_depth": 2,
    "base_width": -1,
    "end_taper": 0,
    "printer_width_offset": 0.2,
    "screws": 0,
    "screw_y": 18.4,
    "drill_inset": 6,
    "nominal_spacing": 30,
    "min_spacing": 7,
    "screw_r": 1.4,
    "head_r": 2.75,
    "head_h": 2.7,
    "spacing": 30
  },
  "parts": [
    {"name": "topeak_rail", "primitive": "topeak_rail"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "topeak_rail", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "topeak_rail", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | not signed off |
| Drawing | not signed off |
