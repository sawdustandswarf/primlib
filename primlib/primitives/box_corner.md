<!-- Generated from box_corner.html by `primlib markdown`: edit the generator, not this file. -->

# Box corner

`primlib/primitives/box_corner.py` · class `BoxCorner` · [all primitives](../../index.md)

The corner where three panels of a box meet: three walls, each the `box_edge` section carried on, with a `skin` over each panel's outside, a web `panel_gap` wide where two panels' edges meet, and a `bevel` across each of the three outside edges, with a flat triangular facet where the bevels meet. `size` here is the corner's own outside width, usually more than the edges'. The panels drop into the three rebates and are screwed through the skin.

**Frame:** the inside corner at the origin, the walls towards -x, -y and -z, each panel's inner face on x = 0, y = 0 or z = 0. The eight corners of a box are this part, mirrored.

**Screws:** each panel has `drill_rows` by `drill_rows` countersunk holes through its skin, a square grid from `inset` (`panel_gap` + `drill_inset`) from the inside corner each way, `drill_spacing` apart.

**Chamfer:** the small `chamfer` is part of the shape, not a feature picked from its edges, so nothing can lose it when a size changes. The corner is built as three edge sections swept along x, y and z, their far ends chamfered all round; then the three bevels are cut across the whole, and the facet where they meet.

**Glue line:** with `glue` above 0, each panel's three faces here are cut back by `glue`, leaving ridges `glue_ridge` wide, as on `box_edge`. The panels sit on the ridges, exactly where they sit with no glue. Each pocket is open at the corner's far end, so glue and air can get out. Its sides are at 45 degrees.

## Isometric View

![isometric view](figures/box_corner-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/box_corner-2.svg)

## Parameter reference

| name | default | note |
| --- | --- | --- |
| **Section** |  |  |
| `panel_t` (C) | `6.5` | the panels' thickness |
| `skin` (B) | `5` | the wall over the panels' outsides |
| `panel_gap` (D) | `3` | the web's width: how far the panels stop short of the inside corner |
| `size` | `40` | across the section, each way, from the outside face |
| `bevel` (E) | `15` | the width of the big 45 degree bevel across the outside corner |
| `chamfer` | `0.5` | the small 45 degree chamfer on the outward square edges |
| `glue` | `0` | the glue line's thickness: how deep the pockets are behind the ridges; 0 for none |
| `glue_ridge` | `0.6` | the width of the ridges that hold a panel off the pockets' floor |
| **Screws** |  |  |
| `drill_inset` | `6` | the screw rows' first and last holes from the ends, and the rows' line from the panel's edge |
| `drill_spacing` (G) | `12` | between the holes, each way |
| `drill_rows` | `2` | rows of holes each way, on each of the three faces |
| `screw_r` | `1.4` | screw hole radius |
| `head_r` (H) | `2.75` | countersink radius at the outside face |
| `head_h` (J) | `2.7` | countersink depth |
| `screw_len` (K) | `20` | the hole tool's length from the outside face |

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `reach` | `size - (panel_t + skin)` | 28.5 | the walls' length from the inside corner |
| `inset` (F) | `panel_gap + drill_inset` | 9 | the first hole from the inside corner |
| `leg` | `bevel / 1.4142135624` | 10.607 | the bevel's width along each face |
| `facet` | `-3 * (panel_t + skin) + 2 * leg` | -13.287 | the facet's plane, x + y + z, through the points where the bevels' edges meet the outside faces |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `chamfer` | chamfer must be positive |
| `skin - 2 * chamfer` | skin is too thin for its chamfers |
| `panel_gap - 2 * chamfer` | panel\_gap is too small for its chamfers |
| `reach - inset - (drill_rows - 1) * drill_spacing - head_r` | the screw heads break out of the corner's edge |
| `drill_spacing - 2 * head_r` | the screw heads run into each other |
| `2 * (panel_t + skin) - leg - 2 * chamfer` | bevel is too wide |
| `glue >= 0 ? 1 : 0` | glue must not be negative |
| `glue_ridge` | glue\_ridge must be positive |
| `skin - glue - 2 * chamfer` | glue leaves the skin too thin |
| `panel_gap - glue - 2 * chamfer` | glue leaves the web too thin |
| `panel_t - chamfer - 2 * glue_ridge - 2 * glue` | the panel's edge is too thin for its ridges |
| `reach - chamfer - panel_gap - 2 * glue_ridge - 2 * glue` | the rebate is too narrow for its ridges |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "BoxCorner: Box corner",
# aliases BoxCorner_panel_t, BoxCorner_skin, ...
obj = primlib.make("box_corner", doc, "BoxCorner")
obj = primlib.make("box_corner", doc, "BoxCorner", panel_t='6.5', skin='5')   # starting values

# into another sheet, or with plain shared aliases (panel_t, ...)
obj = primlib.make("box_corner", doc, "BoxCorner", sheet=sheet)
obj = primlib.make("box_corner", doc, "BoxCorner", prefix="")

# or drive params from expressions you already have
obj = primlib.make("box_corner", doc, "BoxCorner", sheet=sheet,
                 bind={"panel_t": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Box corner**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "box_corner"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "box_corner",
  "title": "Box corner",
  "params": {
    "panel_t": 6.5,
    "skin": 5,
    "panel_gap": 3,
    "size": 40,
    "bevel": 15,
    "chamfer": 0.5,
    "glue": 0,
    "glue_ridge": 0.6,
    "drill_inset": 6,
    "drill_spacing": 12,
    "drill_rows": 2,
    "screw_r": 1.4,
    "head_r": 2.75,
    "head_h": 2.7,
    "screw_len": 20
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "box_corner_pair",
  "title": "Two box corners",
  "params": {
    "panel_t": 6.5,
    "skin": 5,
    "panel_gap": 3,
    "size": 40,
    "bevel": 15,
    "chamfer": 0.5,
    "glue": 0,
    "glue_ridge": 0.6,
    "drill_inset": 6,
    "drill_spacing": 12,
    "drill_rows": 2,
    "screw_r": 1.4,
    "head_r": 2.75,
    "head_h": 2.7,
    "screw_len": 20,
    "spacing": 50
  },
  "parts": [
    {"name": "box_corner", "primitive": "box_corner"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "box_corner", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "box_corner", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | v0.1 RB 2026-11-26 |
| Drawing | v0.1 RB 2026-11-26 |
