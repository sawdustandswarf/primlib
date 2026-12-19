<!-- Generated from hinge.html by `primlib markdown`: edit the generator, not this file. -->

# Hinge

`primlib/primitives/hinge.py` · class `Hinge` · [all primitives](../../index.md)

The library's hinge: VerticalHinge3 (and 3b, the same hinge 13 long with 2 rings and 7.5 side plates), the hinge printed and confirmed for the hybrid case. Print in place, standing on end: two sides of interleaved rings on a pin, each side with a leaf to screw to a panel.

**Frame:** the axis along z from 0 to `length`. Side A's leaf runs along +x and side B's along -x; their mounting faces are at +y, `face` (`r_out` + `backset`) from the axis.

**Rings and pin:** the rings are `pitch` (`length / rings`) apart, side A's the first and every other one, `ring_gap` between them. The pin is a stack of flared slices, one per ring, `pin_gap` from the rings' bores and `pin_gap / √2` across the 45 degree flares: the tightest clearance printed in place. Each leaf is cut clear of the other side's rings over half a turn, so the hinge rolls from folded flat to open flat.

**Screws:** one countersunk hole per ring on each leaf, at z = `pitch / 2` and every `pitch` on, in the middle of the side plate (`plate / 2 + side_a / 2` from the axis on side A), countersunk from the leaf's face away from the panel.

**Chamfer:** the leaves' square edges carry a 45 degree `chamfer`, cut flat into the box, so it holds as the hinge resizes.

**Sides:** `side_b` defaults to `side_a`; set it shorter where side B's leaf has to clear something (the T hinge under a corner). The result is a compound of three solids, `{name}_side_a`, `{name}_side_b` and the pins (labelled `{name}_pins`), so a project can place the sides apart.

**Dual:** `axis_spacing` over 0 makes it two of these hinges joined in the middle, each leaf turning on its own axis: axis 1 at x = `-axis_spacing / 2` and axis 2 at `+axis_spacing / 2`. Side B's leaf turns on axis 1 and side A's on axis 2, each the single hinge's leaf about its own axis; between them a `link` carries the first ring and every other on axis 1 and the rest on axis 2, and turns on both. The result is then a compound of four solids, the sides, the pins (both stacks, labelled `{name}_pins`) and `{name}_link`. 0, the default, is the single hinge. Each axis turns its full 180 degrees on its own from `flip_spacing` (the longer leaf's reach past its axis, plus the far axis's rings and `pin_gap`) up; closer, a leaf folded right over meets the far axis's rings, and the flip is shared between the two axes.

## Isometric View

![isometric view](figures/hinge-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/hinge-2.svg)

## 3rd Angle View: dual

![third angle projection](figures/hinge-3.svg)

## Parameter reference

| name | default | note |
| --- | --- | --- |
| **Main** |  |  |
| `length` | `40` | along the axis |
| `rings` | `4` | rings, side A's the first and every other; at least 2 |
| `side_a` (C) | `18` | side A's side plate, beyond the tab (VerticalHinge3 18, 3b 7.5) |
| `side_b` (D) | `=side_a` | side B's side plate: shorter to clear something on that side |
| `axis_spacing` | `0` | 0 for one axis; else two axes this far apart along x, joined by a link |
| **Rings and pin** |  |  |
| `pin_d` (H) | `6` | pin shaft diameter |
| `pin_gap` | `0.5` | pin to ring, radial; pin\_gap / √2 across the pin's 45 degree flares |
| `ring_wall` (J) | `3` | ring wall |
| `ring_gap` | `0.1` | between rings, along the axis |
| `shear` | `0.05` | width of a ring's pointed end |
| **Leaves and screws** |  |  |
| `plate` (B) | `14` | the two tabs' width together, across the axis |
| `plate_t` (F) | `5` | leaf thickness |
| `plate_gap` (E) | `1` | between the two leaves' tabs |
| `backset` (G) | `1` | added to the rings' outside radius: the axis to the mounting face |
| `chamfer` | `0.5` | 45 degree chamfer on the leaves' square edges |
| `head_r` (L) | `3.05` | countersink radius and depth, at the leaf's face away from the panel |
| `screw_r` | `1.7` | screw hole radius |
| `screw_len` | `20` | screw hole tool's length |

## Section

![isometric view](figures/hinge-4.svg)

*Isometric view at the defaults, from the front, right and above, enlarged, the front right quarter (x > 0, y &lt; 0) cut away: each part in its own colour (side A blue, side B orange, the pins red), the cut faces hatched, the origin marked, the local x, y and z axes beside it.*

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `pitch` (K) | `length / rings` | 10 | ring pitch |
| `r_pin` | `pin_d / 2` | 3 | pin radius |
| `r_in` | `pin_d / 2 + pin_gap` | 3.5 | ring bore radius |
| `r_out` | `pin_d / 2 + pin_gap + ring_wall` | 6.5 | ring outside radius |
| `face` | `pin_d / 2 + pin_gap + ring_wall + backset` | 7.5 | axis to the mounting faces |
| `flip_spacing` | `plate / 2 + max(side_a; side_b) + pin_d / 2 + pin_gap + ring_wall + pin_gap` | 32 | the least axis\_spacing at which each axis turns its full 180 degrees on its own |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `rings - 1.5` | a hinge needs at least two rings |
| `length / rings - ring_gap - ring_wall` | the rings are too short for their wall |
| `plate / 2 - plate_gap / 2 + side_a - 2 * chamfer` | side A's leaf is too short |
| `plate / 2 - plate_gap / 2 + side_b - 2 * chamfer` | side B's leaf is too short |
| `plate_t - 2 * chamfer` | the leaves are too thin for their chamfer |
| `plate_t - head_r` | the countersinks are deeper than the leaves |
| `side_a / 2 - head_r - chamfer` | side A's countersinks break out of its leaf's end |
| `side_b / 2 - head_r - chamfer` | side B's countersinks break out of its leaf's end |
| `length / rings - 2 * head_r` | the countersinks run into each other |
| <details><summary>expression</summary><code>+(axis_spacing &gt; 0 ? axis_spacing - 2 * (pin_d / 2 + pin_gap + ring_wall + pin_gap) : 1)</code></details> | the two axes are too close: their rings need axis\_spacing over 2 \* (r\_out + pin\_gap) |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "Hinge: Hinge",
# aliases Hinge_length, Hinge_rings, ...
obj = primlib.make("hinge", doc, "Hinge")
obj = primlib.make("hinge", doc, "Hinge", length='40', rings='4')   # starting values

# into another sheet, or with plain shared aliases (length, ...)
obj = primlib.make("hinge", doc, "Hinge", sheet=sheet)
obj = primlib.make("hinge", doc, "Hinge", prefix="")

# or drive params from expressions you already have
obj = primlib.make("hinge", doc, "Hinge", sheet=sheet,
                 bind={"length": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Hinge**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "hinge"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "hinge",
  "title": "Hinge",
  "params": {
    "length": 40,
    "rings": 4,
    "side_a": 18,
    "side_b": 18,
    "axis_spacing": 0,
    "pin_d": 6,
    "pin_gap": 0.5,
    "ring_wall": 3,
    "ring_gap": 0.1,
    "shear": 0.05,
    "plate": 14,
    "plate_t": 5,
    "plate_gap": 1,
    "backset": 1,
    "chamfer": 0.5,
    "head_r": 3.05,
    "screw_r": 1.7,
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
  "primitive": "hinge_pair",
  "title": "Two hinges",
  "params": {
    "length": 40,
    "rings": 4,
    "side_a": 18,
    "side_b": 18,
    "axis_spacing": 0,
    "pin_d": 6,
    "pin_gap": 0.5,
    "ring_wall": 3,
    "ring_gap": 0.1,
    "shear": 0.05,
    "plate": 14,
    "plate_t": 5,
    "plate_gap": 1,
    "backset": 1,
    "chamfer": 0.5,
    "head_r": 3.05,
    "screw_r": 1.7,
    "screw_len": 20,
    "spacing": 60
  },
  "parts": [
    {"name": "hinge", "primitive": "hinge"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "hinge", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "hinge", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Notes

`plate` is to be renamed: the name is relevant to internal processes only.

## Sign-off

|  | signed off |
| --- | --- |
| Document | changed since v0.1 RB 2026-11-26 |
| Drawing | changed since v0.1 RB 2026-11-26 |
