<!-- Generated from plate.html by `primlib markdown`: edit the generator, not this file. -->

# Plate

`primlib/primitives/plate.py` · class `Plate` · [all primitives](../../index.md)

A flat plate with a grid of screw holes, to screw down as a mount or a base: `length` by `width`, `thickness` thick, with `screws_x` by `screws_y` holes.

**Frame:** the origin is the plate's front left bottom corner. x runs along `length`, y along `width` and z up through `thickness`; the screw heads are at the top face, z = `thickness`.

**Holes:** spread evenly between the edge margins, `pitch_x` and `pitch_y` apart: the outer hole centres sit `edge_margin` in from each edge, and a count of 1 centres the holes in that direction. Each is the screw hole primitive, with its parameters: `hole_type` 0 none, 1 plain, 2 countersunk, 3 counterbored, so a sheet edit switches the hole type, counts or sizes. Every hole face stands `tolerance` off the screw's.

**Build:** a box minus a Draft array of one hole tool; the array is moved clear of the plate when `hole_type` is 0.

**Print:** flat on the bed, the heads' side up: the countersinks and counterbores open upwards and the holes run straight up, so nothing overhangs.

## Isometric View

![isometric view](figures/plate-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/plate-2.svg)

## Parameter reference

| name | default | note |
| --- | --- | --- |
| **Plate** |  |  |
| `length` | `40` | size along x |
| `width` | `20` | size along y |
| `thickness` (C) | `5` | size along z |
| **Screws** |  |  |
| `screws_x` | `3` | number of screws along x |
| `screws_y` | `2` | number of screws along y |
| `edge_margin` (D) | `5` | plate edge to the nearest screw centre |
| **Holes** |  |  |
| `hole_type` | `2` | 0 none, 1 plain, 2 countersunk, 3 counterbored |
| `screw_diam` | `3` | screw shank diameter |
| `head_diam` | `6` | screw head diameter |
| `head_angle` | `90 deg` | countersink included angle |
| `head_height` | `3` | counterbore depth (screw head height) |
| `tolerance` | `0.1` | clearance, normal to every face |

## Section

![isometric view](figures/plate-3.svg)

*Isometric view at the defaults, from the front, right and above, enlarged, the front right quarter (x > 20, y &lt; 5) cut away: the cut faces hatched, the origin marked, the local x, y and z axes beside it.*

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `over` | `0.5` | 0.5 | overshoot past each plate face |
| `r_s` (H) | `screw_diam / 2 + tolerance` | 1.6 | shank hole radius |
| `alpha` | `90 deg - head_angle / 2` | 45 | countersink flank to the face |
| `cs_r` (G) | `head_diam / 2 + tolerance / sin(alpha)` | 3.141 | countersink radius at the top face |
| `cs_depth` | `(cs_r - r_s) * tan(alpha)` | 1.541 | countersink depth |
| `cb_r` | `head_diam / 2 + tolerance` | 3.1 | counterbore radius |
| `cb_depth` | `head_height + tolerance` | 3.1 | counterbore depth |
| `pitch_x` | `screws_x > 1 ? (length - 2 * edge_margin) / (screws_x - 1) : 0` | 15 | screw spacing along x |
| `pitch_y` | `screws_y > 1 ? (width - 2 * edge_margin) / (screws_y - 1) : 0` | 10 | screw spacing along y |
| `x0` | `screws_x > 1 ? edge_margin : length / 2` | 5 | first screw centre, x |
| `y0` | `screws_y > 1 ? edge_margin : width / 2` | 5 | first screw centre, y |
| `drop` | `hole_type == 0 ? -(3 * thickness + 10) : 0` | 0 | moves the holes clear of the plate for hole\_type 0 |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `hole_type < 0 ? 0 : (hole_type > 3 ? 0 : 1)` | hole\_type must be 0, 1, 2 or 3 |
| `thickness` | thickness must be positive |
| `screw_diam` | screw\_diam must be positive |
| `head_diam - screw_diam` | head\_diam must exceed screw\_diam |
| `hole_type == 2 ? thickness - cs_depth : 1` | the countersink is deeper than the plate |
| `hole_type == 3 ? thickness - cb_depth : 1` | the counterbore is deeper than the plate |
| `screws_x` | screws\_x must be at least 1 |
| `screws_y` | screws\_y must be at least 1 |
| `length - 2 * edge_margin` | length leaves no room inside the edge margins |
| `width - 2 * edge_margin` | width leaves no room inside the edge margins |
| `hole_type == 0 ? 1 : edge_margin - r_b` | edge\_margin is too small: the holes break out of the plate edge |
| `hole_type == 0 ? 1 : (screws_x > 1 ? pitch_x - 2 * r_b : 1)` | screws\_x is too many: the holes overlap |
| `hole_type == 0 ? 1 : (screws_y > 1 ? pitch_y - 2 * r_b : 1)` | screws\_y is too many: the holes overlap |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "Plate: Plate",
# aliases Plate_length, Plate_width, ...
obj = primlib.make("plate", doc, "Plate")
obj = primlib.make("plate", doc, "Plate", length='40', width='20')   # starting values

# into another sheet, or with plain shared aliases (length, ...)
obj = primlib.make("plate", doc, "Plate", sheet=sheet)
obj = primlib.make("plate", doc, "Plate", prefix="")

# or drive params from expressions you already have
obj = primlib.make("plate", doc, "Plate", sheet=sheet,
                 bind={"length": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Plate**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "plate"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "plate",
  "title": "Plate",
  "params": {
    "length": 40,
    "width": 20,
    "thickness": 5,
    "screws_x": 3,
    "screws_y": 2,
    "edge_margin": 5,
    "hole_type": 2,
    "screw_diam": 3,
    "head_diam": 6,
    "head_angle": 90,
    "head_height": 3,
    "tolerance": 0.1
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "plate_pair",
  "title": "Two plates",
  "params": {
    "length": 40,
    "width": 20,
    "thickness": 5,
    "screws_x": 3,
    "screws_y": 2,
    "edge_margin": 5,
    "hole_type": 2,
    "screw_diam": 3,
    "head_diam": 6,
    "head_angle": 90,
    "head_height": 3,
    "tolerance": 0.1,
    "spacing": 50
  },
  "parts": [
    {"name": "plate", "primitive": "plate"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "plate", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "plate", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | v0.1 RB 2026-11-28 |
| Drawing | v0.1 RB 2026-11-28 |
