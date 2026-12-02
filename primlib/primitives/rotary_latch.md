<!-- Generated from rotary_latch.html by `primlib markdown`: edit the generator, not this file. -->

# Rotary latch

`primlib/primitives/rotary_latch.py` · class `RotaryLatch` · [all primitives](../../index.md)

A rotary latch for a box lid: a hex knob on the body reaches over the lid joint and turns over an arc of 15 mm rail on the lid. Two plates `plate_w` wide screw to the case, one either side of the joint; the knob is `knob_af` across the flats and stands `knob_len` off the case. Five parts, each its own object in the result compound (`{name}_base`, `_knob`, `_cap`, `_lid`, `_bridge`).

**Frame:** the case surface is z = 0, the knob's axis is z (out of the case), y is up towards the lid and x across; the pin's axis is the origin, the joint at y = `joint_y`.

**Base** (on the body): a plate `plate_w` wide and `plate_t` thick from `plate_bot` up to the gap at the joint, four countersunk M3 at x = ±`screw_x`, the pin (as big as fits: `wall_in` of knob between its bore and the groove, with a 45 deg root and a pilot hole for the cap screw) and two V ribs the knob's flat back runs on, cut off at the plate's edge. Both plates' outer edges (all but those at the joint) are chamfered at 45 deg from `plate_edge` up to the face.

**Knob:** one piece, a hexagon `knob_af` across the flats, its corners rounded to `knob_corner_r` and its edges round to the touch: the back edge a quarter round `knob_back_r`, the front edge a round `knob_front_r` up to 45 deg and a 45 deg chamfer from there to the face. The rounds are a ruled loft through rounded hexagons inset along the round, every 15 deg. Its back carries the `rail15_housing` slot at `clearance`, revolved all round about the pin at radius `rail_r`, with one notch through the slot's outer wall at 12 o'clock, `notch_x` either side, where the rail drops in. The slot is concentric with the pin all round, so the knob locks turned `turn` either way.

**Cap:** a disc `cap_d` across and `cap_t` thick in the knob's counterbore, countersunk for an M3 into the pin's pilot hole: it holds the knob on the pin.

**Lid** (on the box lid): a plate `plate_w` wide, `lid_h` high and `plate_t` thick like the base's, with four countersunk M3 lined up with the base's and the outer V rib (`ring_r2`) where it crosses the plate, so the knob runs on it too. It carries the `rail15` profile revolved over `rail_span` at radius `rail_r`, standing on its support (the rail's root is level with the ribs' tips less `clearance`), cut off at the plate's lower edge. Rail and rib are concentric with the pin. The fixed parameters are the rail's (`rail15`).

**Bridge:** a print aid, one layer (`bridge_t`) across the gap between the plates and `bridge_lap` under each, so the two plates print as one piece in their mounted places. Screw both on, then cut it along the joint.

**Print:** the plates back face down, joined by the bridge. The knob front face down: the slot's flanks lean 30 deg and the front edge's chamfer is 45 deg, so it needs no supports. The cap flat.

## Isometric View

![isometric view](figures/rotary_latch-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## Isometric View, Base and lid plates

![isometric view](figures/rotary_latch-2.svg)

*Isometric view of the base and lid plates alone, at the defaults, from the front, right and above: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/rotary_latch-3.svg)

## Fixed parameters

These define the part. They aren't for changing, and are read only on the sheet.

| name | value | note |
| --- | ---: | --- |
| `width` | 15 | the outside width, between vertical tangents to the tip radii, what calipers read |
| `angle` | 60 | the slope of the sides, flank to the tip face, deg |
| `tip_radius` | 1 | the radius of the two tip corners |
| `root_radius` | 0.2 | the radius of the two root corners |

## Variable parameters

| name | default | note |
| --- | --- | --- |
| **Latch** |  |  |
| `knob_af` | `56` | knob, a hexagon: across the flats (a flat at 12 o'clock, open) |
| `knob_len` (C) | `11` | the plate's face to the knob's front face, z |
| `knob_corner_r` | `4` | knob: its six corners rounded to this, seen from the front |
| `knob_front_r` | `2` | knob: the front edge's round, up to 45 deg, then a 45 deg chamfer (prints on the bed) |
| `knob_back_r` | `1` | knob: the back edge's round, a full quarter |
| `rail_r` (J) | `15` | the rail's centre line, radius about the pin |
| `rail_span` (K) | `60` | the rail's arc, centred at 12 o'clock, deg |
| `turn` | `90` | knob turn from open to locked, either way, deg |
| `joint_y` (G) | `7.35` | axis to the lid joint: the middle of the gap between the plates |
| `clearance` | `0.2` | every gap between parts, normal to the faces |
| **Base and knob** |  |  |
| `plate_t` (B) | `3` | both plates' thickness, z |
| `plate_w` | `84` | both plates' width, x |
| `plate_edge` | `0.5` | both plates: the square edge left under the 45 deg chamfer on their outer edges |
| `plate_bot` | `-28` | base plate's lower edge, y |
| `screw_x` | `36` | axis to every screw, x (both plates: the screws line up) |
| `screw_y1` | `0` | base plate's upper screws, y |
| `screw_y2` | `-20` | base plate's lower screws, y |
| `screw_d` | `3.4` | M3 clearance hole |
| `head_d` | `6` | M3 countersink diameter at the face |
| `root_r` | `1` | pin root, 45 deg |
| `wall_in` | `1.5` | knob wall between bore and groove: sets the pin, as big as fits |
| `pilot_d` | `2.5` | pilot hole in the pin for the M3 cap screw |
| `pilot_l` | `6` | pilot hole depth |
| `ring_r1` | `7` | inner V rib's tip radius |
| `ring_r2` | `23.5` | outer V rib's tip radius (outside the groove; on both plates) |
| `ring_h` | `1` | V rib height (45 deg flanks) |
| `tip_w` | `0.2` | V rib tip's flat |
| `cap_d` | `15` | cap diameter |
| `cap_t` | `2` | cap thickness |
| **Rail** |  |  |
| `depth` | `4` | rail15 depth, root to tip |
| `base_depth` | `1` | rail15 support under the root, down into the lid plate |
| **Lid plate** |  |  |
| `lid_h` | `25` | lid plate height, y, up from its lower edge |
| `lid_screw_in` | `6` | lid plate's screws, in from its lower and upper edges, y |
| **Print** |  |  |
| `bridge_t` | `0.2` | alignment bridge: one layer |
| `bridge_lap` | `1` | alignment bridge: how far it runs under each plate |

## Section

![isometric view](figures/rotary_latch-4.svg)

*Isometric view at the defaults, from the front, right and above, enlarged, the front right quarter (x > 0, y &lt; 30) cut away: each part in its own colour (base blue, knob orange, cap red, lid green, bridge purple), the cut faces hatched, the origin marked, the local x, y and z axes beside it.*

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `base_hw` | `root_hw + t_root` | 6.269 | rail15: support half-width |
| `pin_d` | `2 * (rail_r - width / 2 - clearance - wall_in - clearance)` | 11.2 | pin diameter: the largest leaving wall\_in between bore and slot |
| `knob_rc` | `knob_af / 2 / cos(30)` | 32.332 | knob's corners, radius (its sweep) |
| `gap_r` | `clearance * sqrt(2)` | 0.283 | radial gap that is clearance normal to a 45 deg face |
| `z_body` | `plate_t + ring_h` | 4 | the knob's back face |
| `z_front` | `plate_t + knob_len` | 14 | the knob's front face |
| `z_pin_top` | `z_front - cap_t` | 12 | the pin's end |
| `z_shoulder` | `z_pin_top - clearance * (sqrt(2) - 1)` | 11.917 | counterbore floor at its wall |
| `bore_r` | `pin_d / 2 + clearance` | 5.8 | knob bore radius |
| `cap_wall` | `cap_d / 2 - bore_r` | 1.7 | cap overlap on the counterbore's floor |
| `grow` | `clearance / tan(angle / 2)` | 0.346 | slot: how far clearance moves the sharp corners |
| `floor_hw` | `tip_hw + grow` | 8.578 | slot floor half-width, sharp |
| `mouth_hw` | `root_hw + grow` | 6.269 | slot mouth half-width, sharp |
| `root_z` | `z_body - clearance` | 3.8 | rail root: the lid plate's face |
| `z_floor` | `root_z + depth + clearance` | 8 | slot floor |
| `groove_in` | `rail_r - width / 2 - clearance` | 7.3 | slot's inner wall at its widest |
| `groove_out` | `rail_r + width / 2 + clearance` | 22.7 | slot's outer wall at its widest |
| `mouth_in` | `rail_r - mouth_hw` | 8.731 | slot mouth, inner edge |
| `mouth_out` | `rail_r + mouth_hw` | 21.269 | slot mouth, outer edge (the lip) |
| `notch_x` | `(rail_r + width / 2) * sin(rail_span / 2) + clearance` | 11.45 | notch half-width |
| `notch_a` | `asin(notch_x / mouth_out) / 1deg` | 32.571 | notch edge's angle from 12 o'clock at the lip |
| `margin` | `turn - notch_a - rail_span / 2` | 27.429 | locked: the rail's end past the notch's edge, deg |
| `base_top` | `joint_y - clearance` | 7.15 | base plate's upper edge |
| `lid_bot` | `joint_y + clearance` | 7.55 | lid plate's lower edge |
| `rail_low` | `(rail_r - base_hw) * cos(rail_span / 2)` | 7.561 | the rail root's lowest point |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `knob_af / 2 - 0.3 - ring_r2 - tip_w / 2` | the outer rib isn't under the knob |
| `ring_r2 - tip_w / 2 - mouth_out - 0.3` | the outer rib isn't outside the slot |
| `mouth_in - 0.3 - ring_r1 - tip_w / 2` | the inner rib isn't inside the slot |
| `ring_r1 - tip_w / 2 - pin_d / 2 - gap_r - 0.5` | the inner rib doesn't clear the bore |
| `cap_wall - 1.5 + 0.000001` | the cap overlaps the floor by less than 1.5 |
| `z_pin_top - plate_t - pilot_l` | the pilot hole reaches the plate |
| `wall_in` | wall\_in must be positive |
| `knob_af / 2 - groove_out - 2.5 + 0.000001` | less than 2.5 of wall outside the slot |
| `z_front - z_floor - 2 + 0.000001` | less than 2 of knob in front of the slot |
| `rail_low - lid_bot + 0.000001` | the rail's root reaches below the lid plate |
| `base_top - pin_d / 2 - root_r - 0.5 + 0.000001` | the base plate doesn't reach 0.5 past the pin's root |
| `margin - 3 + 0.000001` | locked, the rail isn't 3 deg past the notch |
| `screw_x - head_d / 2 - knob_rc` | the screw heads are under the knob's corners |
| `-plate_bot - ring_r2 - tip_w / 2 - ring_h - 0.5 + 0.000001` | the base plate doesn't carry the outer rib |
| `screw_y2 - head_d / 2 - plate_bot` | the lower base screws are off the plate |
| `base_top - screw_y1 - head_d / 2` | the upper base screws are off the plate |
| `lid_bot + lid_h - ring_r2 - tip_w / 2 - ring_h - 0.5 + 0.000001` | the lid plate doesn't carry the outer rib |
| `base_depth - (root_z - plate_t)` | the rail's support doesn't reach the lid plate |
| `lid_h - 2 * lid_screw_in - head_d` | the lid plate's screws overlap |
| `lid_screw_in - head_d / 2` | the lid plate's screws are off its edge |
| `knob_front_r` | knob\_front\_r must be positive |
| `knob_back_r` | knob\_back\_r must be positive |
| `knob_corner_r - knob_front_r` | knob\_corner\_r must be more than knob\_front\_r |
| `knob_corner_r - knob_back_r` | knob\_corner\_r must be more than knob\_back\_r |
| `z_front - z_floor - knob_front_r` | the front round reaches the slot's floor |
| `plate_edge + 0.000001` | plate\_edge can't be negative |
| `plate_t - plate_edge` | plate\_edge must be less than plate\_t |
| <details><summary>expression</summary><code>plate_w / 2 - (plate_t - plate_edge) - screw_x - head_d / 2 - 0.5 + 0.000001</code></details> | the side chamfers come within 0.5 of the screw heads |
| <details><summary>expression</summary><code>screw_y2 - head_d / 2 - plate_bot - (plate_t - plate_edge) - 0.5 + 0.000001</code></details> | the base plate's lower chamfer comes within 0.5 of its screw heads |
| `lid_screw_in - head_d / 2 - (plate_t - plate_edge) - 0.5 + 0.000001` | the lid plate's upper chamfer comes within 0.5 of its screw heads |
| `-plate_bot + plate_edge - z_body - ring_r2 - tip_w / 2 - 0.3` | the base plate's lower chamfer comes within 0.3 of the outer rib |
| `lid_bot + lid_h + plate_edge - z_body - ring_r2 - tip_w / 2 - 0.3` | the lid plate's upper chamfer comes within 0.3 of the outer rib |
| `bridge_t` | bridge\_t must be positive |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "RotaryLatch: Rotary latch",
# aliases RotaryLatch_knob_af, RotaryLatch_knob_len, ...
obj = primlib.make("rotary_latch", doc, "RotaryLatch")
obj = primlib.make("rotary_latch", doc, "RotaryLatch", knob_af='56', knob_len='11')   # starting values

# into another sheet, or with plain shared aliases (knob_af, ...)
obj = primlib.make("rotary_latch", doc, "RotaryLatch", sheet=sheet)
obj = primlib.make("rotary_latch", doc, "RotaryLatch", prefix="")

# or drive params from expressions you already have
obj = primlib.make("rotary_latch", doc, "RotaryLatch", sheet=sheet,
                 bind={"knob_af": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Rotary latch**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "rotary_latch"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "rotary_latch",
  "title": "Rotary latch",
  "params": {
    "knob_af": 56,
    "knob_len": 11,
    "knob_corner_r": 4,
    "knob_front_r": 2,
    "knob_back_r": 1,
    "rail_r": 15,
    "rail_span": 60,
    "turn": 90,
    "joint_y": 7.35,
    "clearance": 0.2,
    "plate_t": 3,
    "plate_w": 84,
    "plate_edge": 0.5,
    "plate_bot": -28,
    "screw_x": 36,
    "screw_y1": 0,
    "screw_y2": -20,
    "screw_d": 3.4,
    "head_d": 6,
    "root_r": 1,
    "wall_in": 1.5,
    "pilot_d": 2.5,
    "pilot_l": 6,
    "ring_r1": 7,
    "ring_r2": 23.5,
    "ring_h": 1,
    "tip_w": 0.2,
    "cap_d": 15,
    "cap_t": 2,
    "depth": 4,
    "base_depth": 1,
    "lid_h": 25,
    "lid_screw_in": 6,
    "bridge_t": 0.2,
    "bridge_lap": 1
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "rotary_latch_pair",
  "title": "Two rotary latches",
  "params": {
    "knob_af": 56,
    "knob_len": 11,
    "knob_corner_r": 4,
    "knob_front_r": 2,
    "knob_back_r": 1,
    "rail_r": 15,
    "rail_span": 60,
    "turn": 90,
    "joint_y": 7.35,
    "clearance": 0.2,
    "plate_t": 3,
    "plate_w": 84,
    "plate_edge": 0.5,
    "plate_bot": -28,
    "screw_x": 36,
    "screw_y1": 0,
    "screw_y2": -20,
    "screw_d": 3.4,
    "head_d": 6,
    "root_r": 1,
    "wall_in": 1.5,
    "pilot_d": 2.5,
    "pilot_l": 6,
    "ring_r1": 7,
    "ring_r2": 23.5,
    "ring_h": 1,
    "tip_w": 0.2,
    "cap_d": 15,
    "cap_t": 2,
    "depth": 4,
    "base_depth": 1,
    "lid_h": 25,
    "lid_screw_in": 6,
    "bridge_t": 0.2,
    "bridge_lap": 1,
    "spacing": 100
  },
  "parts": [
    {"name": "rotary_latch", "primitive": "rotary_latch"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "rotary_latch", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "rotary_latch", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | not signed off |
| Drawing | not signed off |
