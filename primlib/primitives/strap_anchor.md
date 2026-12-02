<!-- Generated from strap_anchor.html by `primlib markdown`: edit the generator, not this file. -->

# Strap anchor

`primlib/primitives/strap_anchor.py` · class `StrapAnchor` · [all primitives](../../index.md)

A strap anchor: a shoulder strap's end, held on a case by a `rail_catch` so that it comes off. The catch's rails screw to the panel; its housing carries a plate on its back that the strap's webbing (`web_w` wide) loops round and pinches itself under, so it needs no sewing or buckle. The catch's size (`block_w` by `length`), deeper by the strap plate. Five parts, each its own object in the result compound (`{name}_rail`, `_housing`, `_leaf`, `_leaf_locked`, `_web_support`). Not yet printed.

**Frame:** `rail_catch`'s: x along the rails from 0 to `length`, y across, the rails' root at z = 0 and their tip faces at z = -`rail_depth`. Mounted on a side, x = 0 is at the top: the housing comes on from below, and its end wall, at the bottom, takes the strap's pull upwards.

**Catch:** the rails, the housing and the leaf springs are `rail_catch`'s, with its parameters; its page describes them.

**Strap's back:** a plate `plate_t` thick, `web_gap` off the housing's back on two side pads, with a slot through it at 45 deg near x = 0. The webbing goes down the gap, round the plate's end at x = `length`, up the outside and in through the slot, and up the gap beside itself: pulled, the standing part pinches the tail over the plate's inner edge (`pinch_chamfer`). The plate's end is chamfered `wrap_chamfer` both sides, where the webbing wraps round.

**Print:** the rail plate on its mounting face; the housing standing on its end wall, the strap plate with it; `_web_support`, a one-line wall under the slot's roof, is printed with it and broken out; the leaves on their edges.

## Isometric View

![isometric view](figures/strap_anchor-1.svg)

*Isometric view at the defaults, from the front, left and below, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/strap_anchor-2.svg)

## Parameter reference

| name | default | note |
| --- | --- | --- |
| **First order** |  |  |
| `rail_width` | `8` | each rail's width, between the tangents to its tip radii (rail\_dovetail) |
| `rail_count` | `4` | rails side by side, each with its own slot (rebuild after changing) |
| `length` | `31` | rail length, x: the housing's open end at x = 0, its end wall past x = length |
| **Fit** |  |  |
| `clearance` | `0.3` | every gap between the rails and the housing, normal to the faces |
| `leaf_clearance` | `0.3` | every gap round the leaves (chamber, window, recess) |
| `preload` | `0.3` | the leaf still pressing in the recess, locked |
| **Rail** |  |  |
| `rail_depth` | `4` | rail depth, root to tip |
| `lead` | `0.8` | 45 deg lead-ins at the rails' ends |
| `slot_lead` | `0.9` | 45 deg lead-ins at the slots' ends, a wider mouth for entry |
| `detent_x` | `=length / 2` | the recesses and the leaves' middles, x |
| `recess_depth` | `1` | recess depth into the plate's face beside the outer rails (the leaves' notches) |
| `screws_per_end` | `2` | screws in from each end of each rail, up its centre, mirrored about its middle (rebuild after changing) |
| `screw_edge` | `3.8` | the end screws' centres, x in from the rail's ends |
| `screw_l` | `12` | countersunk wood screws, from the rail's tip face into the panel |
| `tip_min` | `1` | the screw's tip short of the panel's far face, at least |
| `ply` | `6.5` | the panel the plate is screwed to |
| `clear_d` | `3` | the clearance hole through the rail (the screw clamps, its thread is in the panel) |
| `head_d` | `5.6` | the countersink at the tip face, 90 deg |
| `head_sink` | `0.3` | the head's top below the tip face, so the housing and the leaf slide over |
| `rail_base` | `=max(1; screw_l + head_sink - rail_depth - ply + tip_min)` | the plate joining the rails, root to the mounting face: thick enough that the screw stops tip\_min short of the panel's far face, at least 1 |
| **Housing** |  |  |
| `end_wall` | `4` | the end wall closing the housing at x = length |
| `wall` | `4.7` | housing walls between the slots |
| `catch_wall` | `2` | housing wall between the outer slot and its leaf's chamber |
| `side_wall` | `2` | housing wall outside each leaf's chamber |
| `chamfer` | `1` | 45 deg chamfer on the housing's outside edges |
| `skin` | `3` | housing behind the slots' floors |
| **Leaf spring** |  |  |
| `spring_l` | `22` | leaf length along it (flat), x |
| `spring_w` | `4.4` | leaf width, y |
| `spring_t` | `1` | leaf thickness, z |
| `end_lead` | `=spring_t / 2` | the 45 deg chamfer under each end: it leads the end in past the window's edge |
| `bump_flat` | `2` | the bump's flat top, x |
| **Strap's back** |  |  |
| `web_w` | `50` | webbing width |
| `web_t` | `2` | webbing thickness (one layer) |
| `plate_t` (C) | `4` | the strap plate's thickness, z |
| `web_slot_x` | `4` | the webbing's slot through the plate: its edge at the plate's inner face, x from x = 0 |
| `web_slot_h` | `5` | the slot's height along x (it runs through at 45 deg) |
| `wrap_chamfer` | `2` | 45 deg chamfers on the plate's end at x = length, where the webbing wraps round |
| `pinch_chamfer` | `1` | 45 deg chamfer on the plate's inner edge at x = 0, where the standing part bends over the tail |
| `support_inset` | `1.5` | the slot's roof cut back at 45 deg this far from the plate's outer face (its knife edge off) |
| `support_t` | `0.4` | a temporary wall, one line wide, across the slot under the roof's lowest edge: break it out |

## Section

![isometric view](figures/strap_anchor-3.svg)

*Isometric view at the defaults, from the front, right and above, enlarged, the front right quarter (x > 0, y &lt; 0) cut away: each part in its own colour (rail blue, housing orange, leaf as printed red, leaf locked green, web support purple), the cut faces hatched, the origin marked, the local x, y and z axes beside it.*

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `tip_flat` | `rail_width - 2` | 6 | each rail's tip face between its radii (tip radius 1) |
| `neck_w` | `rail_width + 2 * (1 / tan(30) - 1) - 2 * rail_depth / tan(60)` | 4.845 | each rail's root, sharp, where the screw passes |
| `neck_wall` | `(neck_w - clear_d) / 2` | 0.923 | rail left each side of a screw hole at the root |
| `pitch` | `rail_width + 2 * clearance + wall` | 13.3 | rail to rail, y |
| `y0` | `-(rail_count - 1) / 2 * pitch` | -19.95 | the first rail's centre line, y |
| `catch_w` | `catch_wall + spring_w + 2 * leaf_clearance + side_wall` | 9 | each leaf's share of the width, y |
| `block_w` | `rail_count * (rail_width + 2 * clearance) + (rail_count - 1) * wall + 2 * catch_w` | 66.5 | the housing's and the plate's width, y |
| `catch_y` | `(rail_count - 1) / 2 * pitch + rail_width / 2 + clearance + catch_wall + spring_w / 2 + leaf_clearance` | 28.75 | each leaf's centre line, +-y |
| `face_z` | `-clearance` | -0.3 | the housing's face over the plate, z: the windows open in it |
| `rise0` | `recess_depth + preload` | 1.3 | the leaf's arch rise as printed |
| `chord0` | `spring_l - pi * pi * rise0 * rise0 / (4 * spring_l)` | 21.81 | the arch's chord as printed |
| `slot_half` | `spring_l / 2 + end_lead + leaf_clearance * sqrt(2)` | 11.924 | the seat's ends from detent\_x: the flat leaf's ends in the corners |
| `under` | `recess_depth + spring_t + leaf_clearance` | 2.3 | the chamber's depth below the face |
| `window_half` | `slot_half - under` | 9.624 | the window, half its length |
| `engage` | `chord0 / 2 - window_half` | 1.281 | how far each end lies under its ledge, as printed |
| `seat_z` | `face_z - under` | -2.6 | the seat, z |
| `back` | `-rail_depth - clearance - skin` | -7.3 | the housing's back, z |
| `block_d` | `-back - clearance` | 7 | the housing's depth below its face |
| `bump_h` | `face_z + clearance - seat_z - spring_t` | 1.6 | the bump's height off the leaf |
| `recess_floor` | `bump_flat + 2 * leaf_clearance` | 2.6 | the recess's flat floor, x |
| `flat_strain` | `pi * pi * rise0 * spring_t / (2 * spring_l * spring_l) * 100` | 1.325 | the leaf's strain pressed flat, % |
| `insert_chord` | `sqrt((slot_half + window_half - leaf_clearance) * (slot_half + window_half - leaf_clearance) + under * under)` | 21.373 | going in one end first: that end in its corner, the other passing the far window edge |
| `insert_rise` | `sqrt(4 * spring_l * max(0; spring_l - insert_chord) / (pi * pi))` | 2.365 | the arch's rise squeezed to pass the window |
| `insert_strain` | `pi * pi * insert_rise * spring_t / (2 * spring_l * spring_l) * 100` | 2.411 | the leaf's strain going in, % |
| `screw_pitch` | `(length - 2 * screw_edge) / (2 * screws_per_end - 1)` | 7.8 | screw to screw along a rail |
| `screw_bite` | `screw_l - (rail_depth + rail_base - head_sink)` | 5.5 | each screw's length in the panel |
| `tip_short` | `ply - screw_bite` | 1 | the screw's tip short of the panel's far face |
| `screws` | `2 * screws_per_end * rail_count` | 16 | screws through the rails, all |
| `top` | `length + clearance + end_wall` | 35.3 | the end wall's outer face, x |
| `web_gap` (D) | `2 * web_t + 0.5` | 4.5 | the webbing's gap between the housing's back and the strap plate |
| `pad_w` | `(block_w - web_w) / 2 - 0.5` | 7.75 | the side pads joining the strap plate to the housing, each, y |
| `zi` | `back - web_gap` | -11.8 | the strap plate's inner face, z |
| `zo` | `zi - plate_t` | -15.8 | the strap plate's outer face, z |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `rail_count - 1 + 0.000001` | rail\_count must be at least 1 |
| `screws_per_end - 1 + 0.000001` | screws\_per\_end must be at least 1 |
| `1.5 - flat_strain` | the leaf is over 1.5 % strain pressed flat |
| `3 - insert_strain` | the leaf is over 3 % strain going in |
| `spring_t - 0.3 - end_lead + 0.000001` | the end chamfers leave under 0.3 of leaf |
| `engage - 0.5 + 0.000001` | the leaf's ends are less than 0.5 under the ledges |
| `detent_x - slot_half - 1 - slot_lead - chamfer` | the chamber reaches the housing's open end |
| `length - detent_x - slot_half` | the chamber reaches the end wall |
| `tip_short - tip_min + 0.001` | the screws reach within tip\_min of the panel's far face |
| `screw_bite - 4 + 0.000001` | the screws have under 4 of thread in the panel |
| `screw_edge - head_d / 2 - lead - 0.2 + 0.000001` | a countersink isn't 0.2 inside the rails' lead-ins |
| `tip_flat - head_d + 0.000001` | the countersink is wider than the rail's tip face |
| `neck_wall - 0.9 + 0.000001` | under 0.9 of rail each side of a screw hole at the root |
| `wall - 2 + 0.000001` | under 2 of housing wall between the slots |
| `catch_wall - 2 + 0.000001` | under 2 of housing wall beside the outer slots |
| `side_wall - 1.5 + 0.000001` | under 1.5 of housing wall outside the leaves |
| `rail_base - recess_depth - preload - 0.2 - 1 + 0.000001` | the plate keeps under 1 below the leaves' lead-in |
| `spring_w - 3 + 0.000001` | the leaf is under 3 wide |
| `(length)` | dovetail rail: length must be positive |
| <details><summary>expression</summary><code>0.000001 - abs((2 * (((rail_width) / 2 + ((1) / tan((60) / 2)) - (1)) - ((1) / tan((60) / 2)) + (1))) - (rail_width))</code></details> | dovetail rail: the tip radii don't come to the width |
| <details><summary>expression</summary><code>(((rail_width) / 2 + ((1) / tan((60) / 2)) - (1)) - (rail_depth) / tan((60))) + (0) / 2</code></details> | dovetail rail: depth leaves no root |
| `(lead) >= (lead) * 0 ? 1 : 0` | dovetail rail: end\_taper can't be negative |
| `(1) - (lead)` | dovetail rail: end\_taper must be less than the tip radius |
| `(length) - 2 * (lead)` | dovetail rail: length is too short for its two tapered ends |
| <details><summary>expression</summary><code>((rail_depth) - (lead)) / sin((60)) - ((1) - (lead)) / tan((60) / 2) - ((0.2) / tan((60) / 2))</code></details> | dovetail rail: depth is too small for end\_taper: the flanks are too short for their radii |
| <details><summary>expression</summary><code>(rail_depth) / sin((60)) - ((1) / tan((60) / 2)) - ((0.2) / tan((60) / 2))</code></details> | dovetail rail: depth is too small: the flanks are too short for their radii |
| `(rail_base)` | dovetail rail: base\_depth must be more than 0: the root radius needs the support |
| <details><summary>expression</summary><code>(-1) &lt; (-1) * 0 ? 1 : (-1) / 2 - (((rail_width) / 2 + ((1) / tan((60) / 2)) - (1)) - (rail_depth) / tan((60))) - ((0.2) / tan((60) / 2))</code></details> | dovetail rail: base\_width is narrower than the root and its radius |
| `(length + clearance)` | dovetail rail housing: length must be positive |
| <details><summary>expression</summary><code>0.000001 - abs((2 * (((rail_width) / 2 + ((1) / tan((60) / 2)) - (1)) - ((1) / tan((60) / 2)) + (1))) - (rail_width))</code></details> | dovetail rail housing: the tip radii don't come to the width |
| <details><summary>expression</summary><code>(((rail_width) / 2 + ((1) / tan((60) / 2)) - (1)) - (rail_depth) / tan((60))) + (0) / 2</code></details> | dovetail rail housing: depth leaves no root |
| `(slot_lead) >= (slot_lead) * 0 ? 1 : 0` | dovetail rail housing: end\_taper can't be negative |
| `(1) - (slot_lead)` | dovetail rail housing: end\_taper must be less than the tip radius |
| `(length + clearance) - 2 * (slot_lead)` | dovetail rail housing: length is too short for its two tapered ends |
| `(clearance)` | dovetail rail housing: clearance must be positive |
| `(block_d) - (rail_depth) - (slot_lead)` | dovetail rail housing: block\_depth leaves no floor under the lead-ins |
| <details><summary>expression</summary><code>(rail_depth) / sin((60)) - ((1) / tan((60) / 2)) - ((0.2) / tan((60) / 2))</code></details> | dovetail rail housing: depth is too small: the flanks are too short for their radii |
| <details><summary>expression</summary><code>(block_w + (rail_count - 1) * pitch) / 2 - (((rail_width) / 2 + ((1) / tan((60) / 2)) - (1)) + ((clearance) / tan((60) / 2))) - (slot_lead) / tan((60) / 2) - (0) / 2</code></details> | dovetail rail housing: block\_width leaves no wall beside the slot |
| `(block_d) - (rail_depth)` | dovetail rail housing: block\_depth leaves no floor under the slot |
| `plate_t - 1 - support_inset - support_t` | the slot's cut and its support wall don't stay inside the strap plate |
| <details><summary>expression</summary><code>web_w / 2 + 0.5 - ((rail_count - 1) / 2 * pitch + rail_width / 2 + clearance) + 0.000001</code></details> | the strap's pads don't stand on the walls outside the outer slots |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "StrapAnchor: Strap anchor",
# aliases StrapAnchor_rail_width, StrapAnchor_rail_count, ...
obj = primlib.make("strap_anchor", doc, "StrapAnchor")
obj = primlib.make("strap_anchor", doc, "StrapAnchor", rail_width='8', rail_count='4')   # starting values

# into another sheet, or with plain shared aliases (rail_width, ...)
obj = primlib.make("strap_anchor", doc, "StrapAnchor", sheet=sheet)
obj = primlib.make("strap_anchor", doc, "StrapAnchor", prefix="")

# or drive params from expressions you already have
obj = primlib.make("strap_anchor", doc, "StrapAnchor", sheet=sheet,
                 bind={"rail_width": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Strap anchor**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "strap_anchor"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "strap_anchor",
  "title": "Strap anchor",
  "params": {
    "rail_width": 8,
    "rail_count": 4,
    "length": 31,
    "clearance": 0.3,
    "leaf_clearance": 0.3,
    "preload": 0.3,
    "rail_depth": 4,
    "lead": 0.8,
    "slot_lead": 0.9,
    "detent_x": 15.5,
    "recess_depth": 1,
    "screws_per_end": 2,
    "screw_edge": 3.8,
    "screw_l": 12,
    "tip_min": 1,
    "ply": 6.5,
    "clear_d": 3,
    "head_d": 5.6,
    "head_sink": 0.3,
    "rail_base": 2.8,
    "end_wall": 4,
    "wall": 4.7,
    "catch_wall": 2,
    "side_wall": 2,
    "chamfer": 1,
    "skin": 3,
    "spring_l": 22,
    "spring_w": 4.4,
    "spring_t": 1,
    "end_lead": 0.5,
    "bump_flat": 2,
    "web_w": 50,
    "web_t": 2,
    "plate_t": 4,
    "web_slot_x": 4,
    "web_slot_h": 5,
    "wrap_chamfer": 2,
    "pinch_chamfer": 1,
    "support_inset": 1.5,
    "support_t": 0.4
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "strap_anchor_pair",
  "title": "Two strap anchors",
  "params": {
    "rail_width": 8,
    "rail_count": 4,
    "length": 31,
    "clearance": 0.3,
    "leaf_clearance": 0.3,
    "preload": 0.3,
    "rail_depth": 4,
    "lead": 0.8,
    "slot_lead": 0.9,
    "detent_x": 15.5,
    "recess_depth": 1,
    "screws_per_end": 2,
    "screw_edge": 3.8,
    "screw_l": 12,
    "tip_min": 1,
    "ply": 6.5,
    "clear_d": 3,
    "head_d": 5.6,
    "head_sink": 0.3,
    "rail_base": 2.8,
    "end_wall": 4,
    "wall": 4.7,
    "catch_wall": 2,
    "side_wall": 2,
    "chamfer": 1,
    "skin": 3,
    "spring_l": 22,
    "spring_w": 4.4,
    "spring_t": 1,
    "end_lead": 0.5,
    "bump_flat": 2,
    "web_w": 50,
    "web_t": 2,
    "plate_t": 4,
    "web_slot_x": 4,
    "web_slot_h": 5,
    "wrap_chamfer": 2,
    "pinch_chamfer": 1,
    "support_inset": 1.5,
    "support_t": 0.4,
    "spacing": 50
  },
  "parts": [
    {"name": "strap_anchor", "primitive": "strap_anchor"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "strap_anchor", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "strap_anchor", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | not signed off |
| Drawing | not signed off |
