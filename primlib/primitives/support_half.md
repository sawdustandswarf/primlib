<!-- Generated from support_half.html by `primlib markdown`: edit the generator, not this file. -->

# Half-cylinder support

`primlib/primitives/support_half.py` · class `SupportHalf` · [all primitives](../../index.md)

A print support under your own control for a round part: a half cylinder of `radius` on the +y side of the x axis, centred on the origin, from the face below at z = 0 to the face it holds up at z = `height`.

Concentric half-ring walls, each `wall_lines` lines wide with `gap_lines` lines between them, are laid in from the rim, and a wall along the flat side ties them together. They stand between two interface layers, one `layer_h` layer each. Each interface layer is radial: single-line spokes from the centre, as many as make `interface_density` of the rim (0.33: a line in every three), joined by a line round the rim and one along the flat side. Cut off at x = `trim`, it keeps a wall along the cut, and each interface layer a line, so the boundary stays closed. The top layer stops `interface_gap` under the supported face, and the bottom layer starts `bottom_gap` above z = 0 (0 on the bed), so the support breaks away after printing.

The spokes are a Draft polar array, so their number follows the sheet; the number of rings is fixed when the support is built (each ring is its own pair of cylinders), and rings that no longer fit shrink onto the innermost -- rebuild to lay them in again.

## Parameter reference

| name | default | note |
| --- | --- | --- |
| `radius` | `5` | radius of the half cylinder |
| `height` | `3` | face below (z = 0) to the supported face, along z |
| `line_w` | `0.44` | print line width |
| `layer_h` | `0.2` | print layer height: each interface layer's thickness |
| `wall_lines` | `1` | wall width, in line widths |
| `gap_lines` | `4` | gap between walls, in line widths |
| `interface_density` | `0.33` | interface layers' spokes, as a share of their area |
| `interface_gap` | `0.1` | top interface layer to the supported face |
| `bottom_gap` | `=interface_gap` | face below to the bottom interface layer (0 on the bed) |
| `trim` | `=-radius` | cut off at x = trim, keeping x >= trim, with a wall along the cut (-radius: the whole half) |

## Shape

![drawing](figures/support_half-1.svg)

*Plan view from above at the defaults: each solid's top face, with every edge below it drawn thin.*

![drawing](figures/support_half-2.svg)

*Section at y = 2.5, looking along +y.*

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `wall` | `wall_lines * line_w` | 0.44 | wall width |
| `gap` | `gap_lines * line_w` | 1.76 | gap between walls |
| `pitch` | `wall + gap` | 2.2 | ring spacing |
| `rings` | `max(1; floor((radius - 2 * wall) / pitch) + 1)` | 2 | number of half rings, in from the rim |
| `wall_lo` | `bottom_gap + layer_h` | 0.3 | walls' bottom, on the bottom interface layer |
| `wall_hi` | `height - interface_gap - layer_h` | 2.7 | walls' top, under the top interface layer |
| `spokes` | `max(2; floor(pi * radius * interface_density / line_w))` | 11 | interface spokes: lines covering interface\_density of the rim |
| `spoke_step` | `180 deg / spokes` | 16.364 | angle between spokes |
| `reach` | `radius * 1.2` | 6 | spokes' length before they are trimmed to the rim |
| `keep_lo` | `(trim > -radius ? trim : -radius - 1)` | -6 | the kept part's low x |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "SupportHalf: Half-cylinder support",
# aliases SupportHalf_radius, SupportHalf_height, ...
obj = primlib.make("support_half", doc, "SupportHalf")
obj = primlib.make("support_half", doc, "SupportHalf", radius='5', height='3')   # starting values

# into another sheet, or with plain shared aliases (radius, ...)
obj = primlib.make("support_half", doc, "SupportHalf", sheet=sheet)
obj = primlib.make("support_half", doc, "SupportHalf", prefix="")

# or drive params from expressions you already have
obj = primlib.make("support_half", doc, "SupportHalf", sheet=sheet,
                 bind={"radius": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Half-cylinder support**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "support_half"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "support_half",
  "title": "Half-cylinder support",
  "params": {
    "radius": 5,
    "height": 3,
    "line_w": 0.44,
    "layer_h": 0.2,
    "wall_lines": 1,
    "gap_lines": 4,
    "interface_density": 0.33,
    "interface_gap": 0.1,
    "bottom_gap": 0.1,
    "trim": -5
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "support_half_pair",
  "title": "Two half-cylinder supports",
  "params": {
    "radius": 5,
    "height": 3,
    "line_w": 0.44,
    "layer_h": 0.2,
    "wall_lines": 1,
    "gap_lines": 4,
    "interface_density": 0.33,
    "interface_gap": 0.1,
    "bottom_gap": 0.1,
    "trim": -5,
    "spacing": 20
  },
  "parts": [
    {"name": "support_half", "primitive": "support_half"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "support_half", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "support_half", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | not signed off |
