<!-- Generated from support.html by `primlib markdown`: edit the generator, not this file. -->

# Support

`primlib/primitives/support.py` · class `Support` · [all primitives](../../index.md)

A print support under your own control: a wall `length` (x) by `width` (y) by `thickness` (z), its corner at the origin, pierced by a row of diamond holes. Put it between the bed (or a lower part) at z = 0 and the part it holds up at z = `thickness`; after printing, cut through the necks to separate them.

Sizes are in print units, from `line_w` and `layer_h`. Between the holes the wall is a row of hourglasses, narrowing at mid-height to a neck `neck_lines` lines wide -- the cut points. At 0 the hourglasses meet in lines, and the result is two solids, above and below the necks, touching only there. The holes are at least `gap_lines` lines wide at the necks: as many hourglasses as fit share `length` evenly. A skin of `skin_layers` layers along the bottom and top ties them into one wall and gives the part above a full face to print on.

The flanks are at 45 deg and meet at the neck, so a hole is a square diamond, as tall as it is wide; the wall is at least a hole and both skins tall, and the top skin takes whatever height is left, so the wall is exactly `thickness` tall.

Built as a box minus a fused Draft array of `count` + 1 diamond holes, each a sketch in the xz plane extruded along y; the first and last are centred on the ends, so the wall ends in half holes.

## Parameter reference

| name | default | note |
| --- | --- | --- |
| `length` | `30` | length of the wall, along x |
| `width` | `1.2` | width of the wall, along y |
| `thickness` | `1.4` | bed (or lower part) to the supported face, along z |
| `line_w` | `0.44` | print line width |
| `layer_h` | `0.2` | print layer height |
| `neck_lines` | `0` | neck width at mid-height, in line widths (where it is cut) |
| `gap_lines` | `2` | least hole width at mid-height, in line widths |
| `skin_layers` | `1` | bottom skin, and least top skin, in layers |

## Shape

![drawing](figures/support-1.svg)

*Plan view from above at the defaults: each solid's top face, with every edge below it drawn thin.*

![drawing](figures/support-2.svg)

*Section at y = 0.6, looking along +y.*

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `neck` | `neck_lines * line_w` | 0 | neck width |
| `skin` | `skin_layers * layer_h` | 0.2 | bottom skin thickness |
| `count` | `floor(length / (neck + gap_lines * line_w))` | 34 | number of hourglasses: as many as fit with the least gap |
| `pitch` | `length / count` | 0.882 | hourglass width and hole spacing |
| `half_w` | `(pitch - neck) / 2` | 0.441 | half width of a hole at mid-height |
| `hole_h` | `2 * half_w` | 0.882 | hole height, its flanks at 45 deg |
| `min_thickness` | `2 * skin + hole_h` | 1.282 | thinnest wall: a hole and both skins |
| `mid` | `skin + hole_h / 2` | 0.641 | height of the necks' middle |
| `hole_top` | `skin + hole_h` | 1.082 | top tip of the holes |
| `top_skin` | `thickness - hole_top` | 0.318 | top skin thickness |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `length` | length must be positive |
| `width` | width must be positive |
| `line_w` | line\_w must be positive |
| `layer_h` | layer\_h must be positive |
| `neck_lines + 0.000001` | neck\_lines must not be negative |
| `gap_lines` | gap\_lines must be positive |
| `skin_layers` | skin\_layers must be positive |
| `count` | length is too short for one neck and gap |
| `thickness - min_thickness + 0.000001` | thickness is less than a 45 deg hole and both skins (min\_thickness); make it thicker, or reduce gap\_lines or skin\_layers |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "Support: Support",
# aliases Support_length, Support_width, ...
obj = primlib.make("support", doc, "Support")
obj = primlib.make("support", doc, "Support", length='30', width='1.2')   # starting values

# into another sheet, or with plain shared aliases (length, ...)
obj = primlib.make("support", doc, "Support", sheet=sheet)
obj = primlib.make("support", doc, "Support", prefix="")

# or drive params from expressions you already have
obj = primlib.make("support", doc, "Support", sheet=sheet,
                 bind={"length": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Support**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "support"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "support",
  "title": "Support",
  "params": {
    "length": 30,
    "width": 1.2,
    "thickness": 1.4,
    "line_w": 0.44,
    "layer_h": 0.2,
    "neck_lines": 0,
    "gap_lines": 2,
    "skin_layers": 1
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "support_pair",
  "title": "Two supports",
  "params": {
    "length": 30,
    "width": 1.2,
    "thickness": 1.4,
    "line_w": 0.44,
    "layer_h": 0.2,
    "neck_lines": 0,
    "gap_lines": 2,
    "skin_layers": 1,
    "spacing": 40
  },
  "parts": [
    {"name": "support", "primitive": "support"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "support", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "support", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | not signed off |
