<!-- Generated from hole.html by `primlib markdown`: edit the generator, not this file. -->

# Screw hole

`primlib/primitives/hole.py` · class `Hole` · [all primitives](../../index.md)

These are parts typically used to cut screw holes from CSG objects: a hole `depth` deep, plain, countersunk or counterbored, as `hole_type` says (0 none, 1 plain, 2 countersunk, 3 counterbored). Type 0 is the plain shape.

Its axis is z, the screw head at the top. The origin is on the axis where the head seats: at the top face for none, plain and countersunk, where the head sits flush, and on the counterbore's floor for counterbored, where the underside of the head rests. The hole is `depth` deep, down from the top face. The tool runs `over` past both faces: `over` is a kludge for cleaner cutting in CSG tools, putting its ends past the faces, never on them, so the cut is always valid.

Every face stands `tolerance` off the screw's: the shank and counterbore radii are `tolerance` larger, the countersink's flank stands `tolerance` off the head's, and the counterbore floor is `tolerance` deeper than `head_height`.

The object it cuts prints with the head side up, so the countersink or counterbore opens upwards, with no overhang.

## Isometric View

![isometric view](figures/hole-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View: plain

![third angle projection](figures/hole-2.svg)

## 3rd Angle View: countersunk

![third angle projection](figures/hole-3.svg)

## 3rd Angle View: counterbored

![third angle projection](figures/hole-4.svg)

## Parameter reference

| name | default | note |
| --- | --- | --- |
| `hole_type` | `2` | 0 none, 1 plain, 2 countersunk, 3 counterbored |
| `depth` | `5` | how deep the hole goes, through the object it's cut from |
| `screw_diam` | `3` | screw shank diameter |
| `head_diam` | `6` | screw head diameter |
| `head_angle` (F) | `90 deg` | countersink included angle |
| `head_height` | `3` | counterbore depth (screw head height) |
| `tolerance` | `0.1` | clearance, normal to every face |

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `over` (D) | `0.5` | 0.5 | a kludge for cleaner cutting in CSG tools: the ends reach past both faces, never on them, so the cut is always valid; the extra length cuts nothing |
| `r_s` (B) | `screw_diam / 2 + tolerance` | 1.6 | shank hole radius |
| `alpha` | `90 deg - head_angle / 2` | 45 | countersink flank to the face |
| `cs_r` | `head_diam / 2 + tolerance / sin(alpha)` | 3.141 | countersink radius at the top face |
| `cs_depth` (E) | `(cs_r - r_s) * tan(alpha)` | 1.541 | countersink depth |
| `cb_r` | `head_diam / 2 + tolerance` | 3.1 | counterbore radius |
| `cb_depth` | `head_height + tolerance` | 3.1 | counterbore depth |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `hole_type < 0 ? 0 : (hole_type > 3 ? 0 : 1)` | hole\_type must be 0, 1, 2 or 3 |
| `depth` | depth must be positive |
| `screw_diam` | screw\_diam must be positive |
| `head_diam - screw_diam` | head\_diam must exceed screw\_diam |
| `hole_type == 2 ? depth - cs_depth : 1` | the countersink is deeper than the plate |
| `hole_type == 3 ? depth - cb_depth : 1` | the counterbore is deeper than the plate |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "Hole: Screw hole",
# aliases Hole_hole_type, Hole_depth, ...
obj = primlib.make("hole", doc, "Hole")
obj = primlib.make("hole", doc, "Hole", hole_type='2', depth='5')   # starting values

# into another sheet, or with plain shared aliases (hole_type, ...)
obj = primlib.make("hole", doc, "Hole", sheet=sheet)
obj = primlib.make("hole", doc, "Hole", prefix="")

# or drive params from expressions you already have
obj = primlib.make("hole", doc, "Hole", sheet=sheet,
                 bind={"hole_type": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Screw hole**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, a sketch `<name>_sketch` whose vertex *i* is held by constraints `ri` and `zi`, and the `Part::Revolution` `<name>`, tagged `PrimlibPrimitive = "hole"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "hole",
  "title": "Screw hole",
  "params": {
    "hole_type": 2,
    "depth": 5,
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
  "primitive": "hole_pair",
  "title": "Two screw holes",
  "params": {
    "hole_type": 2,
    "depth": 5,
    "screw_diam": 3,
    "head_diam": 6,
    "head_angle": 90,
    "head_height": 3,
    "tolerance": 0.1,
    "spacing": 20
  },
  "parts": [
    {"name": "hole", "primitive": "hole"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "hole", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "hole", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | changed since v0.1.1 RB 2026-11-25 |
| Drawing | changed since v0.1.1 RB 2026-11-25 |
