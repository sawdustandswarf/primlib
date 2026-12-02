<!-- Generated from rail_mount_plate.html by `primlib markdown`: edit the generator, not this file. -->

# Rail mount plate

`primlib/primitives/rail_mount_plate.py` · class `RailMountPlate` · [all primitives](../../index.md)

The mate to a `topeak_rail`, made to fix to a bike rack: a `topeak_rail_housing` block `block_width` wide on a plate `plate_width` wide and `length` long (140 by 150 at the defaults), screwed or tied to the rack. A box with the rail slides on along x. Not yet printed.

**Frame:** the rail's: centred on y = 0, x from 0 to `length`, the rail's root at z = 0, so the top face is at z = -`clearance`. A `topeak_rail` built at the same origin sits in it, mated.

**Plate:** the block carries the housing's slot and guide, with `plate_thickness` under the slot's floor; the flanges either side are `flange_thickness` thick and level with the top face.

**Step:** beyond `step_width` (the middle, across y) the flanges can step down by `step_drop`, keeping their thickness, to clear deeper parts of the box that pass over them as it slides on; by default there's no step. A 45 degree gusset under each step keeps the section through it the full depth, and another, `step_fillet` across, fills the step's top corner. If the fixings reach beyond the step, every screw head or tie channel is sunk by `step_drop` as well.

**Fixings:** `rows` rows along x, `row_spacing` apart across y, centred, each with as many fixings as fit `hole_spacing` apart, centred. Each fixing has a boss under the flange: `boss_width` across at its foot, at least `boss_depth` down from the top face, deeper where the fixing needs it (a screw head and 1 mm, or the tie channel, the bar's groove and 1 mm, below any step), its sides at 45 degrees up to the flange. `fixing` switches live between screws (0) and cable ties (1). `fixing`, `hole_type` and `bar_type` switch by arithmetic (0 or 1, and 0, 1 or 2), not conditionals, so a saved file switches the same way.

**Screws** (`fixing` 0) go down through the bosses into the rack, their heads `head_sink` under the top face so the rail slides over them: `hole_type` 0 none, 1 countersunk (90 degrees, `head_r`), 2 counterbored (`bore_r`, `bore_depth`).

**Cable ties** (`fixing` 1, no screw holes): each row sits on a bar of the rack, in a groove along x under the bosses, round or square (`bar_type`), `bar_size` across less `bar_squeeze` per side so it grips, sunk `bar_depth` into it (two thirds of its radius by default). Above the groove the boss keeps at least `plate_thickness` under the tie channel: if the bar sits deeper, the bosses grow deeper. At each fixing two slots go down beside the bar, `tie_gap` off it, and a channel `tie_channel` deep crosses the top face between them, so the tie stays clear of the rail.

**Print:** standing on its x = 0 end, so the slot prints as the housing does. Everything is cut to print that way without supports: the bosses are cones, the holes are teardrops pointing up (+x), the tie slots peak at 45 degrees, and the tie channel's upper side slopes at 45.

## Isometric View

![isometric view](figures/rail_mount_plate-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/rail_mount_plate-2.svg)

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
| **Plate** |  |  |
| `clearance` | `0.30` | the gap between the printed rail and the slot, normal to every face, per side |
| `length` | `150` | along x, the rail's direction |
| `plate_width` | `140` | across, y: the flanges reach out to this |
| `block_width` | `80` | the slot's block, across y, as thick as the slot needs |
| `plate_thickness` | `3` | the attachment plate's thickness under the slot's floor |
| `flange_thickness` (F) | `5` | the flanges either side of the block, down from the top face |
| `step_width` | `=plate_width` | across y, the middle that stays at the top face; beyond it the flanges step down (the default: no step) |
| `step_drop` | `0` | how far the flanges beyond step\_width step down, the same thickness, to clear what passes over them |
| `step_fillet` | `=step_drop` | the 45 degree gusset in the step's top corner, across (at most step\_drop); one goes under the step as well, step\_drop across |
| `end_taper` | `0` | lead-ins at both ends: 0 none; otherwise how far the profile changes at the very end, normal to its faces, over the same length along x, so at 45 deg |
| `printer_width_offset` | `0` | added to the slot's width in the model, half to each side; not part of the fit |
| **Fixings** |  |  |
| `fixing` | `0` | 0 screws, 1 cable ties; switches live |
| `rows` | `2` | rows of fixings along x, centred across y |
| `row_spacing` | `120` | between the rows, across y |
| `hole_spacing` (C) | `50` | along each row: as many as fit, centred |
| `boss_width` | `20` | each boss's foot, across: the boss widens from it at 45 deg up to the flange |
| `boss_depth` | `=depth + plate_thickness` | the least material at each fixing, down from the top face (the default is level with the block's underside); a boss grows deeper where its screw head, or its tie channel and bar groove, need it |
| **Screws** |  |  |
| `hole_type` | `1` | 0 none, 1 countersunk, 2 counterbored; switches live |
| `screw_r` | `2.2` | the hole's radius (M4) |
| `head_r` | `4.2` | the countersink's radius at the top |
| `bore_r` | `4.2` | the counterbore's radius |
| `bore_depth` | `4.5` | the counterbore's depth, down from the top face |
| `head_sink` | `0.5` | the head's top below the top face, so the rail slides over it |
| **Cable ties** |  |  |
| `bar_type` | `0` | the rack's bars: 0 round, 1 square; switches live |
| `bar_size` | `10` | the bar's diameter, or its width across |
| `bar_depth` | `=bar_size / 3` | how deep the bar sits in its groove: two thirds of its radius by default |
| `bar_squeeze` | `0.2` | the bar's groove is this much under the bar, per side, so it grips |
| `tie_width` | `5` | the tie slots along x (a 4.8 mm tie) |
| `tie_thickness` | `2` | the tie slots across y |
| `tie_gap` | `1` | between the bar's side and each tie slot |
| `tie_channel` | `1.5` | the tie's channel across the top face, deep |

## Section

![isometric view](figures/rail_mount_plate-3.svg)

*Isometric view at the defaults, from the front, right and above, enlarged, the front right quarter (x > 25, y &lt; 140) cut away: the cut faces hatched, the origin marked, the local x, y and z axes beside it.*

## Fit with Topeak rail

A rail slid in, built at the same origin: the [topeak rail](topeak_rail.md) takes this part's values of `length`, `end_taper`, `printer_width_offset`, `screw_r`, `head_r`; its own parameters keep their defaults. Both are cut across at x = 75, halfway along.

![section through the axis](figures/rail_mount_plate-4.svg)

*Rail mount plate (blue) with topeak rail (orange) at the defaults, looking along -x (y across, z up).*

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

![section through the axis](figures/rail_mount_plate-5.svg)

*Detail at the minimum clearance (e6), 3.6 mm square.*

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `block_depth` | `depth + plate_thickness` | 9.35 | the block, down from the top face |
| `top` | `-clearance` | -0.3 | the top face |
| `per_row` | `max(1; floor((length - boss_width) / hole_spacing) + 1)` | 3 | fixings per row |
| `first_x` | `length / 2 - (per_row - 1) * hole_spacing / 2` | 25 | the first fixing along x |
| `first_y` | `-(rows - 1) * row_spacing / 2` | -60 | the first row across y |
| `inner_y` | `mod(rows; 2) > 0 ? 0 : row_spacing / 2` | 60 | the innermost row off the centre |
| `tie_y` | `bar_size / 2 + tie_gap + tie_thickness / 2` | 7 | each tie slot's centre off its row |
| `reach` | `fixing > 0 ? tie_y + tie_thickness / 2 : (hole_type == 2 ? bore_r : head_r)` | 4.2 | a fixing's cut, half across y |
| `bar_r` | `bar_size / 2 - bar_squeeze` | 4.8 | the bar groove's half-width |
| `sunk` | `(rows - 1) * row_spacing / 2 + reach > step_width / 2 ? step_drop : 0` | 0 | the fixings' seats below the top face: the step's drop if any reach past it |
| `seat` | `top - sunk` | -0.3 | the face the screw heads and ties sit under |
| `screw_need` | `max(head_sink + head_r - screw_r; bore_depth) + 1` | 5.5 | under a seat: a head and 1 mm |
| `tie_need` | `tie_channel + plate_thickness + bar_depth` | 7.833 | under a seat: the tie's channel, plate\_thickness, and the bar's groove |
| `boss_reach` | `max(boss_depth; max(sunk + fixing * tie_need + (1 - fixing) * screw_need; step_drop + flange_thickness + 0.5))` | 9.35 | the bosses' depth from the top face: boss\_depth, or deeper where the fixing needs it |
| `foot` | `-clearance - boss_reach` | -9.65 | the bosses' feet |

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
| `plate_width - block_width` | plate\_width must be more than block\_width |
| `flange_thickness` | flange\_thickness must be positive |
| `block_depth - flange_thickness` | the flanges are thicker than the block |
| `boss_depth - flange_thickness` | boss\_depth must be more than flange\_thickness |
| `rows` | rows must be at least 1 |
| `hole_spacing` | hole\_spacing must be positive |
| `length - boss_width` | length must be more than boss\_width |
| `inner_y - reach - mouth_hw - 1` | the innermost row cuts into the slot: raise row\_spacing, or use an even number of rows |
| `plate_width / 2 - (rows - 1) * row_spacing / 2 - reach - 1` | the outer rows' holes or tie slots leave under 1 mm to the plate's edge |
| `head_r - screw_r` | head\_r must be more than screw\_r |
| `bore_r - screw_r` | bore\_r must be more than screw\_r |
| `fixing > 0 ? flange_thickness - tie_channel - 1 : 1` | the tie channel is too deep |
| `bar_r` | bar\_squeeze leaves no groove |
| `bar_depth` | bar\_depth must be positive |
| `bar_r - bar_depth + 0.000001` | bar\_depth must be no more than the bar's radius |
| `fixing * (1 - fixing) == 0 ? 1 : 0` | fixing must be 0 or 1 |
| `bar_type * (1 - bar_type) == 0 ? 1 : 0` | bar\_type must be 0 or 1 |
| `hole_type * (1 - hole_type) * (2 - hole_type) == 0 ? 1 : 0` | hole\_type must be 0, 1 or 2 |
| `step_width - block_width` | step\_width must be at least block\_width |
| `plate_width - step_width + 0.000001` | step\_width must be no more than plate\_width |
| `step_drop + 0.000001` | step\_drop can't be negative |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "RailMountPlate: Rail mount plate",
# aliases RailMountPlate_clearance, RailMountPlate_length, ...
obj = primlib.make("rail_mount_plate", doc, "RailMountPlate")
obj = primlib.make("rail_mount_plate", doc, "RailMountPlate", clearance='0.30', length='150')   # starting values

# into another sheet, or with plain shared aliases (clearance, ...)
obj = primlib.make("rail_mount_plate", doc, "RailMountPlate", sheet=sheet)
obj = primlib.make("rail_mount_plate", doc, "RailMountPlate", prefix="")

# or drive params from expressions you already have
obj = primlib.make("rail_mount_plate", doc, "RailMountPlate", sheet=sheet,
                 bind={"clearance": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Rail mount plate**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "rail_mount_plate"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "rail_mount_plate",
  "title": "Rail mount plate",
  "params": {
    "clearance": 0.3,
    "length": 150,
    "plate_width": 140,
    "block_width": 80,
    "plate_thickness": 3,
    "flange_thickness": 5,
    "step_width": 140,
    "step_drop": 0,
    "step_fillet": 0,
    "end_taper": 0,
    "printer_width_offset": 0,
    "fixing": 0,
    "rows": 2,
    "row_spacing": 120,
    "hole_spacing": 50,
    "boss_width": 20,
    "boss_depth": 9.35,
    "hole_type": 1,
    "screw_r": 2.2,
    "head_r": 4.2,
    "bore_r": 4.2,
    "bore_depth": 4.5,
    "head_sink": 0.5,
    "bar_type": 0,
    "bar_size": 10,
    "bar_depth": 3.333,
    "bar_squeeze": 0.2,
    "tie_width": 5,
    "tie_thickness": 2,
    "tie_gap": 1,
    "tie_channel": 1.5
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "rail_mount_plate_pair",
  "title": "Two rail mount plates",
  "params": {
    "clearance": 0.3,
    "length": 150,
    "plate_width": 140,
    "block_width": 80,
    "plate_thickness": 3,
    "flange_thickness": 5,
    "step_width": 140,
    "step_drop": 0,
    "step_fillet": 0,
    "end_taper": 0,
    "printer_width_offset": 0,
    "fixing": 0,
    "rows": 2,
    "row_spacing": 120,
    "hole_spacing": 50,
    "boss_width": 20,
    "boss_depth": 9.35,
    "hole_type": 1,
    "screw_r": 2.2,
    "head_r": 4.2,
    "bore_r": 4.2,
    "bore_depth": 4.5,
    "head_sink": 0.5,
    "bar_type": 0,
    "bar_size": 10,
    "bar_depth": 3.333,
    "bar_squeeze": 0.2,
    "tie_width": 5,
    "tie_thickness": 2,
    "tie_gap": 1,
    "tie_channel": 1.5,
    "spacing": 160
  },
  "parts": [
    {"name": "rail_mount_plate", "primitive": "rail_mount_plate"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "rail_mount_plate", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "rail_mount_plate", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | not signed off |
| Drawing | not signed off |
