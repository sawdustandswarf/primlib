<!-- Generated from rail_end.html by `primlib markdown`: edit the generator, not this file. -->

# Rail end

`primlib/primitives/rail_end.py` · class `RailEnd` · [all primitives](../../index.md)

The end of the hybrid case's Topeak rail: the bottom Y edge over the rail's width (a box\_edge, notched by `notch` underneath to clear the rack, no screws through its lower wall) fused to a topeak\_rail tongue that runs from the case's outside face in under the bottom panel, so the rail's end is one piece with the edge above it.

**The drop-on entry:** the edges' 45 degree bevel is carried down through the support and tongue; from its foot on the tip, over `drop_on`, the tongue's flanks are cut back to a straight key (its tip edges chamfered by `drop_chamfer`, `drop_clear` inside the neck each side) that drops into the rack; over `taper` the cut narrows to nothing.

The tongue is `end_length` long: the corner's size, or what the entry needs if longer. Its two screw rows run up into the bottom panel, the first and last holes `end_inset` from its ends, past the bevel's foot by a head and 1 mm; they are cut again after the fuse, as the edge's wall lies over them.

**Frame:** x from the left panel's inside face (the outside face at -(panel\_t + skin)), y = 0 on the rail's centre line, z = 0 the inside floor: the case's left end. The right end is the same turned half round about z. As the original hybrid case model builds it.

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
| **Edge** |  |  |
| `size` | `27` | the edge's section, each way, from the outside face |
| `panel_t` | `6.5` | the panels' thickness |
| `skin` | `5` | the wall over the panels' outsides |
| `panel_gap` | `3` | the web's width |
| `bevel` | `15` | the 45 degree bevel across each outside edge |
| `chamfer` | `0.5` | on the outward square edges |
| `glue` | `0` | the glue line's pockets behind the ridges; 0 for none |
| `glue_ridge` | `0.6` | the ridges the panels sit on |
| `notch` | `3.85` | the edge's underside cut back by this over the rail's width, to clear the rack (box\_edge's relief) |
| `corner_size` | `40` | the case's corner across each wall: the end piece is at least this long |
| **Screws** |  |  |
| `drill_inset` | `6` | the edge's screw row from the inside corner, past the web |
| `nominal_spacing` | `30` | the longest pitch along a row |
| `min_spacing` | `7` | under this between the end holes, a single middle hole |
| `screw_r` | `1.4` | the screw hole |
| `head_r` | `2.75` | the countersink at the outside face |
| `head_h` | `2.7` | the countersink's depth |
| `screw_len` | `20` | the edge's holes' length from the outside face |
| `screws` | `1` | 1 for the tongue's two rows of screws up into the bottom panel; 0 none |
| **Rail** |  |  |
| `base_depth` | `2` | the rail's support, against the bottom panel |
| `printer_width_offset` | `0.2` | topeak\_rail's: added to its width in the model |
| `drop_on` | `15` | after the bevel: the tongue cut back to a straight key that drops into the rack |
| `taper` | `10` | after the drop-on: the tongue widens back to full size |
| `drop_clear` | `0.5` | the key inside the tongue's neck, each side |
| `drop_chamfer` | `1` | 45 degrees on the key's tip edges |

## Shape

![drawing](figures/rail_end-1.svg)

*Plan view from above at the defaults: each solid's top face, with every edge below it drawn thin.*

![drawing](figures/rail_end-2.svg)

*Section at y = 0, looking along +y.*

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `notch >= 0 ? 1 : 0` | notch must not be negative |
| `end_span` | the tongue is too short for its screw rows |
| `drop_on` | drop\_on must be positive |
| `taper` | taper must be positive |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "RailEnd: Rail end",
# aliases RailEnd_size, RailEnd_panel_t, ...
obj = primlib.make("rail_end", doc, "RailEnd")
obj = primlib.make("rail_end", doc, "RailEnd", size='27', panel_t='6.5')   # starting values

# into another sheet, or with plain shared aliases (size, ...)
obj = primlib.make("rail_end", doc, "RailEnd", sheet=sheet)
obj = primlib.make("rail_end", doc, "RailEnd", prefix="")

# or drive params from expressions you already have
obj = primlib.make("rail_end", doc, "RailEnd", sheet=sheet,
                 bind={"size": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Rail end**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "rail_end"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "rail_end",
  "title": "Rail end",
  "params": {
    "size": 27,
    "panel_t": 6.5,
    "skin": 5,
    "panel_gap": 3,
    "bevel": 15,
    "chamfer": 0.5,
    "glue": 0,
    "glue_ridge": 0.6,
    "notch": 3.85,
    "corner_size": 40,
    "drill_inset": 6,
    "nominal_spacing": 30,
    "min_spacing": 7,
    "screw_r": 1.4,
    "head_r": 2.75,
    "head_h": 2.7,
    "screw_len": 20,
    "screws": 1,
    "base_depth": 2,
    "printer_width_offset": 0.2,
    "drop_on": 15,
    "taper": 10,
    "drop_clear": 0.5,
    "drop_chamfer": 1
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "rail_end_pair",
  "title": "Two rail ends",
  "params": {
    "size": 27,
    "panel_t": 6.5,
    "skin": 5,
    "panel_gap": 3,
    "bevel": 15,
    "chamfer": 0.5,
    "glue": 0,
    "glue_ridge": 0.6,
    "notch": 3.85,
    "corner_size": 40,
    "drill_inset": 6,
    "nominal_spacing": 30,
    "min_spacing": 7,
    "screw_r": 1.4,
    "head_r": 2.75,
    "head_h": 2.7,
    "screw_len": 20,
    "screws": 1,
    "base_depth": 2,
    "printer_width_offset": 0.2,
    "drop_on": 15,
    "taper": 10,
    "drop_clear": 0.5,
    "drop_chamfer": 1,
    "spacing": 60
  },
  "parts": [
    {"name": "rail_end", "primitive": "rail_end"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "rail_end", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "rail_end", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | not signed off |
