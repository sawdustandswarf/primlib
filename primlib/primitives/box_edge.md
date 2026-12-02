<!-- Generated from box_edge.html by `primlib markdown`: edit the generator, not this file. -->

# Box edge

`primlib/primitives/box_edge.py` · class `BoxEdge` · [all primitives](../../index.md)

One length of the edge along which two panels of a box meet. The section is an L: a `skin` over each panel's outside, a web `panel_gap` wide between the panels' edges, and a `bevel` across the outside corner. The panels drop into the two rebates and are screwed through the skin.

**Frame:** the inside corner at the origin, the walls towards -x and -y, the edge along +z from 0 to `length`. Each panel's inner face is on x = 0 or y = 0.

**Screws:** two rows of countersunk holes go through the skins, one per panel, on the line `inset` (`panel_gap` + `drill_inset`) from the inside corner, from `drill_inset` from one end to `drill_inset` from the other, at no more than `nominal_spacing`. `holes_x` and `holes_y` turn either row off (0), for a wall left too thin for the countersinks, say.

**Chamfer:** the small `chamfer` is part of the shape, not a feature picked from its edges, so nothing can lose it when a size changes. Its faces are on every outward square edge along the section and all round both ends.

**Glue line:** with `glue` above 0, the faces that hold the panels are cut back by `glue`, leaving two ridges `glue_ridge` wide on each face, along the edge. The panels sit on the ridges, exactly where they sit with no glue, so no other size changes, and the pockets between them are the glue line. They're open at both ends, so glue and air can get out. Their sides are at 45 degrees.

**Relief:** with `relief` above 0, the -x wall's outside face is cut back by `relief` over the whole section and length, for something to pass beneath it, with the small chamfers carried round the new face.

## Isometric View

![isometric view](figures/box_edge-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/box_edge-2.svg)

## Top View, Enlarged

![third angle projection](figures/box_edge-3.svg)

*The section, from above, at `glue` 0.4: the panels in place, broken off, in phantom lines.*

## Modified Isometric View, Enlarged

![isometric view](figures/box_edge-4.svg)

*Modified isometric view at `length` 12, `glue` 0.4, `holes_x` 0, `holes_y` 0, from +x, +y and above, seen from 25° above the horizontal rather than isometric's 35.26°: the origin marked, the local x, y and z axes beside it. Modified so that the chamfers at the bottom end show as faces, as those at the top do: seen isometrically, they're edge on, and every glue ridge and pocket ends on one line.*

## Parameter reference

| name | default | note |
| --- | --- | --- |
| **Length** |  |  |
| `length` | `100` | along the edge |
| **Section** |  |  |
| `panel_t` (D) | `6.5` | the panels' thickness |
| `skin` (C) | `5` | the wall over the panels' outsides |
| `panel_gap` (E) | `3` | the web's width: how far the panels stop short of the inside corner |
| `size` (B) | `27` | across the section, each way, from the outside face |
| `bevel` (F) | `15` | the width of the big 45 degree bevel across the outside corner |
| `chamfer` (P) | `0.5` | the small 45 degree chamfer on the outward square edges |
| `glue` (N) | `0` | the glue line's thickness: how deep the pockets are behind the ridges; 0 for none |
| `glue_ridge` (Q) | `0.6` | the width of the ridges that hold a panel off the pockets' floor |
| `relief` | `0` | the -x wall's outside face cut back by this, across the whole section, its small chamfers carried round; 0 for none |
| **Screws** |  |  |
| `drill_inset` (G) | `6` | the screw rows' first and last holes from the ends, and the rows' line from the panel's edge |
| `nominal_spacing` | `30` | the longest pitch along a row |
| `min_spacing` | `7` | under this between the end holes, a single middle hole |
| `screw_r` | `1.4` | screw hole radius |
| `head_r` (K) | `2.75` | countersink radius at the outside face |
| `head_h` (L) | `2.7` | countersink depth |
| `screw_len` (M) | `20` | the hole tool's length from the outside face |
| `holes_x` | `1` | 1 for the row through the -x wall, 0 for none |
| `holes_y` | `1` | 1 for the row through the -y wall, 0 for none |

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `reach` | `size - (panel_t + skin)` | 15.5 | the walls' length from the inside corner |
| `inset` (J) | `panel_gap + drill_inset` | 9 | the screw rows' line from the inside corner |
| `span` | `length - 2 * drill_inset` | 88 | between the end holes |
| `holes` | `span < min_spacing ? 1 : ceil(span / nominal_spacing) + 1` | 4 | holes per row |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `length - 2 * chamfer` | length is too short for its chamfers |
| `chamfer` | chamfer must be positive |
| `skin - 2 * chamfer` | skin is too thin for its chamfers |
| `panel_gap - 2 * chamfer` | panel\_gap is too small for its chamfers |
| `reach - panel_gap - 2 * chamfer` | size is too small to leave a rebate |
| `reach - inset - head_r` | the screw heads break out of the skin's edge |
| `2 * (panel_t + skin) - bevel / 1.4142135624 - 2 * chamfer` | bevel is too wide |
| `glue >= 0 ? 1 : 0` | glue must not be negative |
| `glue_ridge` | glue\_ridge must be positive |
| `skin - glue - 2 * chamfer` | glue leaves the skin too thin |
| `panel_gap - glue - 2 * chamfer` | glue leaves the web too thin |
| `panel_t - chamfer - 2 * glue_ridge - 2 * glue` | the panel's edge is too thin for its ridges |
| `relief >= 0 ? 1 : 0` | relief must not be negative |
| `skin - relief - 2 * chamfer` | relief leaves the -x wall too thin |
| `bevel / 1.4142135624 - relief - chamfer` | relief reaches past the bevel |
| `reach - chamfer - panel_gap - 2 * glue_ridge - 2 * glue` | the rebate is too narrow for its ridges |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "BoxEdge: Box edge",
# aliases BoxEdge_length, BoxEdge_panel_t, ...
obj = primlib.make("box_edge", doc, "BoxEdge")
obj = primlib.make("box_edge", doc, "BoxEdge", length='100', panel_t='6.5')   # starting values

# into another sheet, or with plain shared aliases (length, ...)
obj = primlib.make("box_edge", doc, "BoxEdge", sheet=sheet)
obj = primlib.make("box_edge", doc, "BoxEdge", prefix="")

# or drive params from expressions you already have
obj = primlib.make("box_edge", doc, "BoxEdge", sheet=sheet,
                 bind={"length": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Box edge**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "box_edge"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "box_edge",
  "title": "Box edge",
  "params": {
    "length": 100,
    "panel_t": 6.5,
    "skin": 5,
    "panel_gap": 3,
    "size": 27,
    "bevel": 15,
    "chamfer": 0.5,
    "glue": 0,
    "glue_ridge": 0.6,
    "relief": 0,
    "drill_inset": 6,
    "nominal_spacing": 30,
    "min_spacing": 7,
    "screw_r": 1.4,
    "head_r": 2.75,
    "head_h": 2.7,
    "screw_len": 20,
    "holes_x": 1,
    "holes_y": 1
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "box_edge_pair",
  "title": "Two box edges",
  "params": {
    "length": 100,
    "panel_t": 6.5,
    "skin": 5,
    "panel_gap": 3,
    "size": 27,
    "bevel": 15,
    "chamfer": 0.5,
    "glue": 0,
    "glue_ridge": 0.6,
    "relief": 0,
    "drill_inset": 6,
    "nominal_spacing": 30,
    "min_spacing": 7,
    "screw_r": 1.4,
    "head_r": 2.75,
    "head_h": 2.7,
    "screw_len": 20,
    "holes_x": 1,
    "holes_y": 1,
    "spacing": 40
  },
  "parts": [
    {"name": "box_edge", "primitive": "box_edge"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "box_edge", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "box_edge", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | v0.1 RB (all except the derived parameters' equations) 2026-11-26<br>v0.1 claude (the derived parameters' equations) 2026-11-26 |
| Drawing | v0.1 RB 2026-11-26 |
