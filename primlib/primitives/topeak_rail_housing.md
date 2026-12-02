<!-- Generated from topeak_rail_housing.html by `primlib markdown`: edit the generator, not this file. -->

# Topeak rail housing

`primlib/primitives/topeak_rail_housing.py` · class `TopeakRailHousing` · [all primitives](../../index.md)

The receiver for a `topeak_rail`: a block `block_width` (y) by `block_depth` (z) by `length` (x) with the slot cut along it, through both ends, and the centre guide left standing in it. It shares the rail's eight fixed parameters. The full dimensioned specification, with the working, is `topeak_rail_spec.html`. A real Topeak rack is not made to this part's numbers: this is the printed mate, for testing and for parts of our own.

The rail has no tolerance, so the fit is all here: the slot is the rail grown by `clearance`, normal to every flat face, and the guide is the rail's groove shrunk by it. At the floor the radius is `tip_radius` + `clearance`, concentric with the rail's, so the slot's widest point is `width` + 2 x `clearance`.

The mouth's lip has radius `root_radius` - `clearance`, concentric with the rail's root radius. It's rounded below a clearance of 1 and sharp from there up, chosen when the part is built. Either way the gap stays `clearance`: rebuild after moving the clearance across 1.

**The frame is the rail's, not the block's:** the housing is centred on y = 0 and runs along x from 0 to `length`, with the rail's root at z = 0, so its mating face is at z = -`clearance` and its floor at z = -`depth` - `clearance`. A `topeak_rail` built at the same origin sits in it, mated, whatever the clearance.

`end_taper` is an option, 0 (off) by default: lead-ins at both ends of the slot. Over the last `end_taper` of its length the slot grows by `end_taper`, normal to its faces, so at 45 degrees along x, and the guide shrinks by it; the mating face stays where it is. The choice of on or off is fixed when the part is built: rebuild after changing it.

`printer_width_offset` is added to the slot's width, half to each side, across y only, and is the housing's own value. The guide and the block's outside don't change. With different offsets the two models don't show the printed gap, and may overlap as models.

For an assembly, `body()` returns the block and, as a cut tool, the slot, reaching 1 above the face and past both ends.

## Isometric View

![isometric view](figures/topeak_rail_housing-1.svg)

*Isometric view at the defaults, from the front, right and above: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/topeak_rail_housing-2.svg)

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
| `clearance` | `0.30` | the gap between the printed rail and housing, normal to every face, per side |
| `length` | `20` | along x |
| `block_width` | `80` | across, y |
| `block_depth` (C) | `10` | down from the mating face, z |
| `end_taper` | `0` | lead-ins at both ends: 0 none; otherwise how far the profile changes at the very end, normal to its faces, over the same length along x, so at 45 deg |
| `printer_width_offset` | `0` | added to the slot's width in the model, half to each side, so that the slot prints at its design width; the housing's own value, not part of the fit |

## Shape

![drawing](figures/topeak_rail_housing-3.svg)

*Plan view from above at the defaults: each solid's top face, with every edge below it drawn thin.*

![drawing](figures/topeak_rail_housing-4.svg)

*Section at y = 0, looking along +y.*

## Fit with Topeak rail

A rail slid in, built at the same origin: the [topeak rail](topeak_rail.md) takes this part's values of `length`, `end_taper`, `printer_width_offset`; its own parameters keep their defaults. Both are cut across at x = 10, halfway along.

![section through the axis](figures/topeak_rail_housing-5.svg)

*Topeak rail housing (blue) with topeak rail (orange) at the defaults, looking along -x (y across, z up).*

Check of the two sections: no interference. Minimum clearance **0.3 mm**, at e6.

The mate's faces within 1 mm of this part, numbered e0, e1, … round the mate's section:

| mate face | kind | from → to (y, z) | closest point on mate (y, z) | clearance (mm) |
| --- | --- | ---: | ---: | ---: |
| e0 | arc r 1 | -29.278, 0 → -28.412, -1.5 | -29.278, 0 | 0.3 |
| e1 | line | -28.412, -1.5 → -30.606, -5.3 | -28.412, -1.5 | 0.3 |
| e2 | arc r 0.7 | -30, -6.35 → -30.606, -5.3 | -30, -6.35 | 0.3 |
| e3 | line | -30, -6.35 → -9.975, -6.35 | -30, -6.35 | 0.3 |
| e4 | line | -9.975, -6.35 → -8.775, -5.15 | -9.975, -6.35 | 0.3 |
| e5 | line | -8.775, -5.15 → 8.775, -5.15 | 8.651, -5.15 | 0.3 |
| e6 | line | 8.775, -5.15 → 9.975, -6.35 | 9.975, -6.35 | 0.3 |
| e7 | line | 9.975, -6.35 → 30, -6.35 | 30, -6.35 | 0.3 |
| e8 | arc r 0.7 | 30.606, -5.3 → 30, -6.35 | 30.606, -5.3 | 0.3 |
| e9 | line | 30.606, -5.3 → 28.412, -1.5 | 30.606, -5.3 | 0.3 |
| e10 | arc r 1 | 28.412, -1.5 → 29.278, 0 | 28.412, -1.5 | 0.3 |
| e11 | line | 29.278, 2 → 29.278, 0 | 29.278, 0 | 0.3 |
| e13 | line | -29.278, 2 → -29.278, 0 | -29.278, 0 | 0.3 |

![section through the axis](figures/topeak_rail_housing-6.svg)

*Detail at the minimum clearance (e6), 3.6 mm square.*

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
| `clearance` | clearance must be positive |
| `block_depth - depth - end_taper` | block\_depth leaves no floor under the lead-ins |
| <details><summary>expression</summary><code>block_width / 2 - floor_hw - end_taper / tan(angle / 2) - printer_width_offset / 2</code></details> | block\_width leaves no wall beside the slot |
| `groove_depth - clearance - end_taper` | the guide is too low for its gap and lead-ins |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "TopeakRailHousing: Topeak rail housing",
# aliases TopeakRailHousing_clearance, TopeakRailHousing_length, ...
obj = primlib.make("topeak_rail_housing", doc, "TopeakRailHousing")
obj = primlib.make("topeak_rail_housing", doc, "TopeakRailHousing", clearance='0.30', length='20')   # starting values

# into another sheet, or with plain shared aliases (clearance, ...)
obj = primlib.make("topeak_rail_housing", doc, "TopeakRailHousing", sheet=sheet)
obj = primlib.make("topeak_rail_housing", doc, "TopeakRailHousing", prefix="")

# or drive params from expressions you already have
obj = primlib.make("topeak_rail_housing", doc, "TopeakRailHousing", sheet=sheet,
                 bind={"clearance": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Topeak rail housing**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "topeak_rail_housing"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "topeak_rail_housing",
  "title": "Topeak rail housing",
  "params": {
    "clearance": 0.3,
    "length": 20,
    "block_width": 80,
    "block_depth": 10,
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
  "primitive": "topeak_rail_housing_pair",
  "title": "Two topeak rail housings",
  "params": {
    "clearance": 0.3,
    "length": 20,
    "block_width": 80,
    "block_depth": 10,
    "end_taper": 0,
    "printer_width_offset": 0,
    "spacing": 30
  },
  "parts": [
    {"name": "topeak_rail_housing", "primitive": "topeak_rail_housing"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "topeak_rail_housing", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "topeak_rail_housing", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | not signed off |
| Drawing | not signed off |
