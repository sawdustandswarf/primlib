<!-- Generated from support_rect.html by `primlib markdown`: edit the generator, not this file. -->

# Rectangle support

`primlib/primitives/support_rect.py` · class `SupportRect` · [all primitives](../../index.md)

A print support under your own control, filling a rectangle `length` (x) by `width` (y), its corner at the origin, from the face below at z = 0 to the face it holds up at z = `height`.

Concentric rectangular walls, each `wall_lines` lines wide with `gap_lines` lines between them, stand between two interface layers, one `layer_h` layer each. As many rings as fit the short side are laid in from the outside, the innermost leaving at least a gap across the middle; when the middle is wider than a gap and a line, a middle line runs along the long side, so no span is much wider than a gap.

Each interface layer is single-line strips across the short side, `interface_density` of the area (0.33: a line in every three), laid in from both ends, with a middle strip when the middle gap is wider than the strip spacing, and a line round the outside joining the strips' ends. The top layer stops `interface_gap` under the supported face, and the bottom layer starts `bottom_gap` above z = 0 (0 on the bed), so the support breaks away after printing.

Built from the rings' sides, mitred at the corners: a Draft array of stripes in from each end, kept where that end is the nearest side of the rectangle (two triangles per direction), plus the middle line, which lies on the innermost ring when there is none; the interface strips are Draft arrays in from each end the same way.

## Parameter reference

| name | default | note |
| --- | --- | --- |
| `length` | `20` | length of the support, along x |
| `width` | `10` | width of the support, along y |
| `height` | `3` | face below (z = 0) to the supported face, along z |
| `line_w` | `0.44` | print line width |
| `layer_h` | `0.2` | print layer height: each interface layer's thickness |
| `wall_lines` | `1` | wall width, in line widths |
| `gap_lines` | `4` | gap between walls, in line widths |
| `interface_density` | `0.33` | interface layers' strips, as a share of their area |
| `interface_gap` | `0.1` | top interface layer to the supported face |
| `bottom_gap` | `=interface_gap` | face below to the bottom interface layer (0 on the bed) |

## Shape

![drawing](figures/support_rect-1.svg)

*Plan view from above at the defaults: each solid's top face, with every edge below it drawn thin.*

![drawing](figures/support_rect-2.svg)

*Section at y = 5, looking along +y.*

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `wall` | `wall_lines * line_w` | 0.44 | wall width |
| `gap` | `gap_lines * line_w` | 1.76 | gap between walls |
| `pitch` | `wall + gap` | 2.2 | ring spacing |
| `long_x` | `(length >= width ? 1 : 0)` | 1 | 1 if the long side is along x |
| `short` | `(long_x > 0 ? width : length)` | 10 | short side |
| `long` | `(long_x > 0 ? length : width)` | 20 | long side |
| `rings` | `max(1; floor((short / 2 - wall - gap / 2) / pitch) + 1)` | 2 | number of rings: as many as leave a gap across the middle |
| `inset` | `(rings - 1) * pitch` | 2.2 | innermost ring in from the outside |
| `hollow` | `short - 2 * (inset + wall)` | 4.72 | middle, across the short side |
| `middle` | `(hollow > gap + wall ? 1 : 0)` | 1 | 1 if there is a middle line |
| `mid_lo` | `(middle > 0 ? (short - wall) / 2 : inset)` | 4.78 | middle line's side, across the short side |
| `wall_lo` | `bottom_gap + layer_h` | 0.3 | walls' bottom, on the bottom interface layer |
| `wall_hi` | `height - interface_gap - layer_h` | 2.7 | walls' top, under the top interface layer |
| `strip_pitch` | `line_w / interface_density` | 1.333 | interface strip spacing |
| `strip_gap` | `strip_pitch - line_w` | 0.893 | gap between interface strips |
| `strips` | `max(1; floor((long / 2 - line_w - strip_gap / 2) / strip_pitch) + 1)` | 7 | interface strips in from each end: as many as leave a gap across the middle |
| `strip_in` | `(strips - 1) * strip_pitch` | 8 | innermost strip in from its end |
| `strip_mid` | `(long - 2 * (strip_in + line_w) > strip_pitch ? (long - line_w) / 2 : strip_in)` | 9.78 | middle strip's side along the long side (on the innermost strip if none) |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "SupportRect: Rectangle support",
# aliases SupportRect_length, SupportRect_width, ...
obj = primlib.make("support_rect", doc, "SupportRect")
obj = primlib.make("support_rect", doc, "SupportRect", length='20', width='10')   # starting values

# into another sheet, or with plain shared aliases (length, ...)
obj = primlib.make("support_rect", doc, "SupportRect", sheet=sheet)
obj = primlib.make("support_rect", doc, "SupportRect", prefix="")

# or drive params from expressions you already have
obj = primlib.make("support_rect", doc, "SupportRect", sheet=sheet,
                 bind={"length": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Rectangle support**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "support_rect"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "support_rect",
  "title": "Rectangle support",
  "params": {
    "length": 20,
    "width": 10,
    "height": 3,
    "line_w": 0.44,
    "layer_h": 0.2,
    "wall_lines": 1,
    "gap_lines": 4,
    "interface_density": 0.33,
    "interface_gap": 0.1,
    "bottom_gap": 0.1
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "support_rect_pair",
  "title": "Two rectangle supports",
  "params": {
    "length": 20,
    "width": 10,
    "height": 3,
    "line_w": 0.44,
    "layer_h": 0.2,
    "wall_lines": 1,
    "gap_lines": 4,
    "interface_density": 0.33,
    "interface_gap": 0.1,
    "bottom_gap": 0.1,
    "spacing": 30
  },
  "parts": [
    {"name": "support_rect", "primitive": "support_rect"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "support_rect", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "support_rect", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | not signed off |
