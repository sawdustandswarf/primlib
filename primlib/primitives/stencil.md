<!-- Generated from stencil.html by `primlib markdown`: edit the generator, not this file. -->

# Stencil

`primlib/primitives/stencil.py` · class `Stencil` · [all primitives](../../index.md)

Two templates for putting text on a board: up to six lines, each with its own font, size, place and justification, cut through a plate that lies on the board's face, registered by fences that hook over the board's edges, each switched on or off. Trace the letters with a pencil, paint through them, or rout them with a bearing-guided bit.

The letters' centres (the middle of O, A, B, 4, 8 ...) are held by thin bridges across each line, as long as the line. **Template A** has its bridges at `bar_a1` and `bar_a2` of each line's capital height, **template B** at `bar_b1` and `bar_b2`, so each covers what the other's bridges hide: go over the letters with A, then again with B. Both register on the same fences, so they line up. With a stencil font, set `bridges` to 0 and use either. The result is a compound of `{name}_a` and `{name}_b`.

**Frame:** the origin is the template's centre, on the board's face (z = 0), with the board below it. The plate lies on the face from z = 0 to `thickness`, `length` along x and `width` along y, fences included; the text reads along +x, its tops towards +y.

**Text:** `lines` lines (1 to 6) are placed from the text's origin, (`origin_x`, `origin_y`) from the template's centre, the centre itself by default. Line i's anchor is (`line{i}_x`, `line{i}_y`) from the origin; by default the lines are stacked down, `text_size` + `line_gap` apart, centred on the origin. `h{i}` sets where the anchor is along the line (0 left, 1 centre, 2 right) and `v{i}` where it is up the capitals (0 top, 1 middle, 2 the baseline). Each line's `font{i}` and `size{i}` follow `font` and `text_size` unless set.

**Fences:** `fence_top`, `fence_bottom`, `fence_left` and `fence_right` (1 on, 0 off) put a fence under the plate along that edge, `fence_t` thick, reaching `fence_depth` down the board's edge, `clearance` off it. Push the template against the fenced edges: two fences on adjacent sides locate it on a corner; one alone sets only its distance from that edge, as for text in the middle of a large board. The text must stay on the board, inside the fences (`x_lo` to `x_hi`, `y_lo` to `y_hi`).

**Router:** the bearing rides the template's walls, so `thickness` must be at least the bearing's height, every stroke at least `bit_d` wide (the routed letters' inside corners are rounded to `bit_d` / 2), and each bridge of A at least `bridge_w` + `bit_d` from each of B's, so B can rout what A's bridges hid.

**Print** each template top face down: the fences stand up, and nothing overhangs. The text, fonts and sizes are sheet cells: edit them and recompute. The build can't check what it can't see before the text is drawn: a line running off the plate's ends, and a letter whose centre the bridges don't hold (it shows as a separate solid in its template). The default bridge heights hold the capitals and digits of the default font.

## Isometric View

![isometric view](figures/stencil-1.svg)

*Isometric view at the defaults, from the front, right and above: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/stencil-2.svg)

## Parameter reference

| name | default | note |
| --- | --- | --- |
| **Plate** |  |  |
| `length` | `160` | the template's overall size, x, fences included |
| `width` | `120` | the template's overall size, y, fences included |
| `thickness` (B) | `6` | the plate's thickness, z: at least the guide bearing's height for a router |
| `bit_d` | `6.35` | the router's guide bearing (or bit) diameter; 0 for a pencil or paint |
| `clearance` | `0.2` | between the fences and the board's edges |
| **Fences** |  |  |
| `fence_top` | `0` | 1: a fence along the top edge (+y), hooking over the board's edge; 0: none |
| `fence_bottom` | `1` | 1: a fence along the bottom edge (-y); 0: none |
| `fence_left` | `1` | 1: a fence along the left edge (-x); 0: none |
| `fence_right` | `0` | 1: a fence along the right edge (+x); 0: none |
| `fence_t` | `3` | each fence's thickness |
| `fence_depth` (C) | `6` | how far each fence reaches down the board's edge |
| **Text** |  |  |
| `lines` | `2` | lines of text in use: 1 to 6 |
| `text_size` (E) | `40` | capital height of the letters (each line's default) |
| `font` | `'/usr/share/fonts/liberation/LiberationSans-Bold.ttf` | the font file (each line's default); it must be installed where the file is opened |
| `line_gap` | `12` | between the lines, capital to capital, y (for the default line positions) |
| `origin_x` | `0` | the text's origin from the template's centre, x |
| `origin_y` | `0` | the text's origin from the template's centre, y |
| **Line 1** |  |  |
| `text1` | `'OAK` | line 1's text |
| `font1` | `=font` | line 1's font file |
| `size1` | `=text_size` | line 1's capital height |
| `line1_x` | `0` | line 1's anchor from the origin, x |
| `line1_y` | `=(lines - 1) / 2 * (text_size + line_gap) - 0 * (text_size + line_gap)` | line 1's anchor from the origin, y (default: the lines stacked, centred on the origin) |
| `h1` | `1` | line 1's horizontal justification on its anchor: 0 left, 1 centre, 2 right |
| `v1` | `1` | line 1's vertical justification on its anchor: 0 top, 1 middle, 2 bottom (the baseline), of the capital height |
| **Line 2** |  |  |
| `text2` | `'48` | line 2's text |
| `font2` | `=font` | line 2's font file |
| `size2` | `=text_size` | line 2's capital height |
| `line2_x` | `0` | line 2's anchor from the origin, x |
| `line2_y` | `=(lines - 1) / 2 * (text_size + line_gap) - 1 * (text_size + line_gap)` | line 2's anchor from the origin, y (default: the lines stacked, centred on the origin) |
| `h2` | `1` | line 2's horizontal justification on its anchor: 0 left, 1 centre, 2 right |
| `v2` | `1` | line 2's vertical justification on its anchor: 0 top, 1 middle, 2 bottom (the baseline), of the capital height |
| **Line 3** |  |  |
| `text3` | `'LINE 3` | line 3's text |
| `font3` | `=font` | line 3's font file |
| `size3` | `=text_size` | line 3's capital height |
| `line3_x` | `0` | line 3's anchor from the origin, x |
| `line3_y` | `=(lines - 1) / 2 * (text_size + line_gap) - 2 * (text_size + line_gap)` | line 3's anchor from the origin, y (default: the lines stacked, centred on the origin) |
| `h3` | `1` | line 3's horizontal justification on its anchor: 0 left, 1 centre, 2 right |
| `v3` | `1` | line 3's vertical justification on its anchor: 0 top, 1 middle, 2 bottom (the baseline), of the capital height |
| **Line 4** |  |  |
| `text4` | `'LINE 4` | line 4's text |
| `font4` | `=font` | line 4's font file |
| `size4` | `=text_size` | line 4's capital height |
| `line4_x` | `0` | line 4's anchor from the origin, x |
| `line4_y` | `=(lines - 1) / 2 * (text_size + line_gap) - 3 * (text_size + line_gap)` | line 4's anchor from the origin, y (default: the lines stacked, centred on the origin) |
| `h4` | `1` | line 4's horizontal justification on its anchor: 0 left, 1 centre, 2 right |
| `v4` | `1` | line 4's vertical justification on its anchor: 0 top, 1 middle, 2 bottom (the baseline), of the capital height |
| **Line 5** |  |  |
| `text5` | `'LINE 5` | line 5's text |
| `font5` | `=font` | line 5's font file |
| `size5` | `=text_size` | line 5's capital height |
| `line5_x` | `0` | line 5's anchor from the origin, x |
| `line5_y` | `=(lines - 1) / 2 * (text_size + line_gap) - 4 * (text_size + line_gap)` | line 5's anchor from the origin, y (default: the lines stacked, centred on the origin) |
| `h5` | `1` | line 5's horizontal justification on its anchor: 0 left, 1 centre, 2 right |
| `v5` | `1` | line 5's vertical justification on its anchor: 0 top, 1 middle, 2 bottom (the baseline), of the capital height |
| **Line 6** |  |  |
| `text6` | `'LINE 6` | line 6's text |
| `font6` | `=font` | line 6's font file |
| `size6` | `=text_size` | line 6's capital height |
| `line6_x` | `0` | line 6's anchor from the origin, x |
| `line6_y` | `=(lines - 1) / 2 * (text_size + line_gap) - 5 * (text_size + line_gap)` | line 6's anchor from the origin, y (default: the lines stacked, centred on the origin) |
| `h6` | `1` | line 6's horizontal justification on its anchor: 0 left, 1 centre, 2 right |
| `v6` | `1` | line 6's vertical justification on its anchor: 0 top, 1 middle, 2 bottom (the baseline), of the capital height |
| **Detail** |  |  |
| `bridges` | `1` | 1: bridges hold the letters' centres; 0: none, for a stencil font |
| `bridge_w` | `1.5` | each bridge's width, y |
| `bar_a1` | `0.19` | template A's lower bridge, as a fraction of the capital height |
| `bar_a2` | `0.62` | template A's upper bridge |
| `bar_b1` | `0.41` | template B's lower bridge |
| `bar_b2` | `0.82` | template B's upper bridge |

## Shape

![drawing](figures/stencil-3.svg)

*Plan view from above at the defaults: each solid's top face, with every edge below it drawn thin.*

![drawing](figures/stencil-4.svg)

*Section at y = 0, looking along +y.*

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `x_lo` | `-length / 2 + (fence_left > 0.5 ? fence_t + clearance : 0)` | -76.8 | the board's area under the template, left end: inside the left fence, if any |
| `x_hi` | `length / 2 - (fence_right > 0.5 ? fence_t + clearance : 0)` | 80 | and its right end |
| `y_lo` | `-width / 2 + (fence_bottom > 0.5 ? fence_t + clearance : 0)` | -56.8 | and its bottom edge |
| `y_hi` | `width / 2 - (fence_top > 0.5 ? fence_t + clearance : 0)` | 60 | and its top edge |
| `sep` | `min(abs(bar_a1 - bar_b1); abs(bar_a1 - bar_b2); abs(bar_a2 - bar_b1); abs(bar_a2 - bar_b2)) * min(size1; size2; size3; size4; size5; size6)` | 8 | the closest bridges of A and B, centre to centre, on the smallest line |
| `ax1` | `origin_x + line1_x` | 0 | line 1's anchor, x |
| `ay1` | `origin_y + line1_y` | 26 | line 1's anchor, y |
| `az1` | `lines > 1 - 0.5 ? -1 : -1000` | -1 | line 1's text, z: just under the plate, or well below it when not in use |
| `zb1` | `bridges > 0.5 ? (lines > 1 - 0.5 ? -1 : -1000) : -1000` | -1 | line 1's bridges: in the plate, or below it (no bridges, or the line not in use) |
| `lo1` | `ay1 - (v1 < 0.5 ? size1 : (v1 < 1.5 ? size1 / 2 : 0))` | 6 | line 1's baseline (the bottom of its capitals), y |
| `ax2` | `origin_x + line2_x` | 0 | line 2's anchor, x |
| `ay2` | `origin_y + line2_y` | -26 | line 2's anchor, y |
| `az2` | `lines > 2 - 0.5 ? -1 : -1000` | -1 | line 2's text, z: just under the plate, or well below it when not in use |
| `zb2` | `bridges > 0.5 ? (lines > 2 - 0.5 ? -1 : -1000) : -1000` | -1 | line 2's bridges: in the plate, or below it (no bridges, or the line not in use) |
| `lo2` | `ay2 - (v2 < 0.5 ? size2 : (v2 < 1.5 ? size2 / 2 : 0))` | -46 | line 2's baseline (the bottom of its capitals), y |
| `ax3` | `origin_x + line3_x` | 0 | line 3's anchor, x |
| `ay3` | `origin_y + line3_y` | -78 | line 3's anchor, y |
| `az3` | `lines > 3 - 0.5 ? -1 : -1000` | -1000 | line 3's text, z: just under the plate, or well below it when not in use |
| `zb3` | `bridges > 0.5 ? (lines > 3 - 0.5 ? -1 : -1000) : -1000` | -1000 | line 3's bridges: in the plate, or below it (no bridges, or the line not in use) |
| `lo3` | `ay3 - (v3 < 0.5 ? size3 : (v3 < 1.5 ? size3 / 2 : 0))` | -98 | line 3's baseline (the bottom of its capitals), y |
| `ax4` | `origin_x + line4_x` | 0 | line 4's anchor, x |
| `ay4` | `origin_y + line4_y` | -130 | line 4's anchor, y |
| `az4` | `lines > 4 - 0.5 ? -1 : -1000` | -1000 | line 4's text, z: just under the plate, or well below it when not in use |
| `zb4` | `bridges > 0.5 ? (lines > 4 - 0.5 ? -1 : -1000) : -1000` | -1000 | line 4's bridges: in the plate, or below it (no bridges, or the line not in use) |
| `lo4` | `ay4 - (v4 < 0.5 ? size4 : (v4 < 1.5 ? size4 / 2 : 0))` | -150 | line 4's baseline (the bottom of its capitals), y |
| `ax5` | `origin_x + line5_x` | 0 | line 5's anchor, x |
| `ay5` | `origin_y + line5_y` | -182 | line 5's anchor, y |
| `az5` | `lines > 5 - 0.5 ? -1 : -1000` | -1000 | line 5's text, z: just under the plate, or well below it when not in use |
| `zb5` | `bridges > 0.5 ? (lines > 5 - 0.5 ? -1 : -1000) : -1000` | -1000 | line 5's bridges: in the plate, or below it (no bridges, or the line not in use) |
| `lo5` | `ay5 - (v5 < 0.5 ? size5 : (v5 < 1.5 ? size5 / 2 : 0))` | -202 | line 5's baseline (the bottom of its capitals), y |
| `ax6` | `origin_x + line6_x` | 0 | line 6's anchor, x |
| `ay6` | `origin_y + line6_y` | -234 | line 6's anchor, y |
| `az6` | `lines > 6 - 0.5 ? -1 : -1000` | -1000 | line 6's text, z: just under the plate, or well below it when not in use |
| `zb6` | `bridges > 0.5 ? (lines > 6 - 0.5 ? -1 : -1000) : -1000` | -1000 | line 6's bridges: in the plate, or below it (no bridges, or the line not in use) |
| `lo6` | `ay6 - (v6 < 0.5 ? size6 : (v6 < 1.5 ? size6 / 2 : 0))` | -254 | line 6's baseline (the bottom of its capitals), y |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `(lines - 0.5) * (6 + 0.5 - lines)` | lines must be 1 to 6 |
| `sep - bridge_w - bit_d + 0.000001` | A's and B's bridges are closer than bridge\_w + bit\_d: B can't rout what A's bridges hide |
| `bridge_w` | bridge\_w must be positive |
| <details><summary>expression</summary><code>min(bar_a1; bar_a2; bar_b1; bar_b2) * (1 - max(bar_a1; bar_a2; bar_b1; bar_b2))</code></details> | each bridge must lie within the capital height (between 0 and 1) |
| `thickness` | thickness must be positive |
| `fence_t` | fence\_t must be positive |
| `fence_depth` | fence\_depth must be positive |
| `x_hi - x_lo - 2 * bit_d - 2` | the fences leave too little of the board's area |
| `y_hi - y_lo - 2 * bit_d - 2` | the fences leave too little of the board's area |
| `lines < 1 - 0.5 ? 1 : (lo1 - y_lo - bit_d / 2 - 1)` | line 1 runs off the board's area at the bottom (y) |
| `lines < 1 - 0.5 ? 1 : (y_hi - lo1 - size1 - bit_d / 2 - 1)` | line 1 runs off the board's area at the top (y) |
| `lines < 1 - 0.5 ? 1 : size1` | line 1's size must be positive |
| `(h1 + 0.5) * (2.5 - h1)` | h1 must be 0, 1 or 2 |
| `(v1 + 0.5) * (2.5 - v1)` | v1 must be 0, 1 or 2 |
| `lines < 2 - 0.5 ? 1 : (lo2 - y_lo - bit_d / 2 - 1)` | line 2 runs off the board's area at the bottom (y) |
| `lines < 2 - 0.5 ? 1 : (y_hi - lo2 - size2 - bit_d / 2 - 1)` | line 2 runs off the board's area at the top (y) |
| `lines < 2 - 0.5 ? 1 : size2` | line 2's size must be positive |
| `(h2 + 0.5) * (2.5 - h2)` | h2 must be 0, 1 or 2 |
| `(v2 + 0.5) * (2.5 - v2)` | v2 must be 0, 1 or 2 |
| `lines < 3 - 0.5 ? 1 : (lo3 - y_lo - bit_d / 2 - 1)` | line 3 runs off the board's area at the bottom (y) |
| `lines < 3 - 0.5 ? 1 : (y_hi - lo3 - size3 - bit_d / 2 - 1)` | line 3 runs off the board's area at the top (y) |
| `lines < 3 - 0.5 ? 1 : size3` | line 3's size must be positive |
| `(h3 + 0.5) * (2.5 - h3)` | h3 must be 0, 1 or 2 |
| `(v3 + 0.5) * (2.5 - v3)` | v3 must be 0, 1 or 2 |
| `lines < 4 - 0.5 ? 1 : (lo4 - y_lo - bit_d / 2 - 1)` | line 4 runs off the board's area at the bottom (y) |
| `lines < 4 - 0.5 ? 1 : (y_hi - lo4 - size4 - bit_d / 2 - 1)` | line 4 runs off the board's area at the top (y) |
| `lines < 4 - 0.5 ? 1 : size4` | line 4's size must be positive |
| `(h4 + 0.5) * (2.5 - h4)` | h4 must be 0, 1 or 2 |
| `(v4 + 0.5) * (2.5 - v4)` | v4 must be 0, 1 or 2 |
| `lines < 5 - 0.5 ? 1 : (lo5 - y_lo - bit_d / 2 - 1)` | line 5 runs off the board's area at the bottom (y) |
| `lines < 5 - 0.5 ? 1 : (y_hi - lo5 - size5 - bit_d / 2 - 1)` | line 5 runs off the board's area at the top (y) |
| `lines < 5 - 0.5 ? 1 : size5` | line 5's size must be positive |
| `(h5 + 0.5) * (2.5 - h5)` | h5 must be 0, 1 or 2 |
| `(v5 + 0.5) * (2.5 - v5)` | v5 must be 0, 1 or 2 |
| `lines < 6 - 0.5 ? 1 : (lo6 - y_lo - bit_d / 2 - 1)` | line 6 runs off the board's area at the bottom (y) |
| `lines < 6 - 0.5 ? 1 : (y_hi - lo6 - size6 - bit_d / 2 - 1)` | line 6 runs off the board's area at the top (y) |
| `lines < 6 - 0.5 ? 1 : size6` | line 6's size must be positive |
| `(h6 + 0.5) * (2.5 - h6)` | h6 must be 0, 1 or 2 |
| `(v6 + 0.5) * (2.5 - v6)` | v6 must be 0, 1 or 2 |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "Stencil: Stencil",
# aliases Stencil_length, Stencil_width, ...
obj = primlib.make("stencil", doc, "Stencil")
obj = primlib.make("stencil", doc, "Stencil", length='160', width='120')   # starting values

# into another sheet, or with plain shared aliases (length, ...)
obj = primlib.make("stencil", doc, "Stencil", sheet=sheet)
obj = primlib.make("stencil", doc, "Stencil", prefix="")

# or drive params from expressions you already have
obj = primlib.make("stencil", doc, "Stencil", sheet=sheet,
                 bind={"length": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Stencil**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "stencil"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "stencil",
  "title": "Stencil",
  "params": {
    "length": 160,
    "width": 120,
    "thickness": 6,
    "bit_d": 6.35,
    "clearance": 0.2,
    "fence_top": 0,
    "fence_bottom": 1,
    "fence_left": 1,
    "fence_right": 0,
    "fence_t": 3,
    "fence_depth": 6,
    "lines": 2,
    "text_size": 40,
    "font": "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    "line_gap": 12,
    "origin_x": 0,
    "origin_y": 0,
    "text1": "OAK",
    "font1": "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    "size1": 40,
    "line1_x": 0,
    "line1_y": 26,
    "h1": 1,
    "v1": 1,
    "text2": "48",
    "font2": "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    "size2": 40,
    "line2_x": 0,
    "line2_y": -26,
    "h2": 1,
    "v2": 1,
    "text3": "LINE 3",
    "font3": "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    "size3": 40,
    "line3_x": 0,
    "line3_y": -78,
    "h3": 1,
    "v3": 1,
    "text4": "LINE 4",
    "font4": "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    "size4": 40,
    "line4_x": 0,
    "line4_y": -130,
    "h4": 1,
    "v4": 1,
    "text5": "LINE 5",
    "font5": "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    "size5": 40,
    "line5_x": 0,
    "line5_y": -182,
    "h5": 1,
    "v5": 1,
    "text6": "LINE 6",
    "font6": "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    "size6": 40,
    "line6_x": 0,
    "line6_y": -234,
    "h6": 1,
    "v6": 1,
    "bridges": 1,
    "bridge_w": 1.5,
    "bar_a1": 0.19,
    "bar_a2": 0.62,
    "bar_b1": 0.41,
    "bar_b2": 0.82
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "stencil_pair",
  "title": "Two stencils",
  "params": {
    "length": 160,
    "width": 120,
    "thickness": 6,
    "bit_d": 6.35,
    "clearance": 0.2,
    "fence_top": 0,
    "fence_bottom": 1,
    "fence_left": 1,
    "fence_right": 0,
    "fence_t": 3,
    "fence_depth": 6,
    "lines": 2,
    "text_size": 40,
    "font": "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    "line_gap": 12,
    "origin_x": 0,
    "origin_y": 0,
    "text1": "OAK",
    "font1": "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    "size1": 40,
    "line1_x": 0,
    "line1_y": 26,
    "h1": 1,
    "v1": 1,
    "text2": "48",
    "font2": "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    "size2": 40,
    "line2_x": 0,
    "line2_y": -26,
    "h2": 1,
    "v2": 1,
    "text3": "LINE 3",
    "font3": "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    "size3": 40,
    "line3_x": 0,
    "line3_y": -78,
    "h3": 1,
    "v3": 1,
    "text4": "LINE 4",
    "font4": "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    "size4": 40,
    "line4_x": 0,
    "line4_y": -130,
    "h4": 1,
    "v4": 1,
    "text5": "LINE 5",
    "font5": "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    "size5": 40,
    "line5_x": 0,
    "line5_y": -182,
    "h5": 1,
    "v5": 1,
    "text6": "LINE 6",
    "font6": "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    "size6": 40,
    "line6_x": 0,
    "line6_y": -234,
    "h6": 1,
    "v6": 1,
    "bridges": 1,
    "bridge_w": 1.5,
    "bar_a1": 0.19,
    "bar_a2": 0.62,
    "bar_b1": 0.41,
    "bar_b2": 0.82,
    "spacing": 170
  },
  "parts": [
    {"name": "stencil", "primitive": "stencil"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "stencil", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "stencil", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | not signed off |
| Drawing | not signed off |
