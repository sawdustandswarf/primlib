<!-- Generated from latch.html by `primlib markdown`: edit the generator, not this file. -->

# Latch

`primlib/primitives/latch.py` · class `Latch` · [all primitives](../../index.md)

An over-centre bail latch, closed, made to print and kept plain: the library's `hinge` for its hinges, and boxes and cylinders for everything else. It holds a box's lid shut: `latch_width` from the lever tip to the far side of the bail bar, `height` along the hinge axes, standing `max_depth` proud of the box wall. Not yet printed on the library's hinge: print and test its hinges before relying on it.

**Frame:** x out from the box wall, y up towards the lid, z along the hinge axes. The origin is on the main hinge axis at the bottom end, so the box wall is the plane x = -`pin_y` and the latch spans z = 0 to `height`; `pin_y` and `lever_len` follow from `max_depth` and `latch_width`.

**Main hinges:** the base screws to the box body under the lid/body parting line, and the lever hangs from it on `arms` + 1 main hinge sections, one at each end and one between each pair of arms. Each is a `hinge`, `rings` rings alternating base and lever round its flared pins, a base ring at each end, its leaves in the base and the lever. The sections share the height the arms leave, `hinge_height` each. The base is cut through in each arm's band, so it is a pad on each section, each screwed to the wall.

**Bail:** `arms` straight arms, `bar_height` thick, each in a band between two sections, `arm_gap` clear of them. They pivot in the lever on the bail hinge, `hinge_spacing` from the main hinge axis: 2 \* `arms` + 1 equal rings the latch's height, alternating lever and arm, `bail_bore` round an M3 bolt as their pin, so each arm and its gaps are one ring long (the build prints the difference). At `bail_length` along the arms they join the bail bar, a cylinder `hinge_diam` across the latch's height, with an M3 bolt along it. Each arm is the latch's depth, flush with the lever's back and front. In each arm's band the lever is cut through from just under the bail hinge ring to its top, and deeper ahead of the bail hinge, so the bail swings 90 deg forward.

**Lock:** closed, the bar sits `bar_offset` out from the main hinge axis, and the bail hinge lies `backset` behind the line from the main hinge axis through the bar: pulling the bail tight holds the lever shut. The over-centre angle (`over_centre`), the stretch the bail takes while the bail hinge passes centre (`stretch`) and the arms' lean (`bail_lean`) follow from these; the build prints them with their targets.

**Keeper:** a block in line with each main hinge section, `hinge_height` along the axes, screwed to the lid, with a half-round seat for the bail bar on top; the arms pass between the blocks. The base's front is flush with the keeper's and the two are the same height: the parting line is midway in the `main_gap` between them.

**Bolts:** both are `bolt_len` button head bolts, the head in a recess `recess_h` deep in the bottom end and a nylon insert lock nut in a hex pocket in the top end. The recess's roof is a `bridge_skin` across the bore, printed as a bridge and pushed through by the bolt.

**Screws:** base and keeper take a countersunk self-tapping screw, `screw_len` long with its head, in every main hinge section's band. The head sits so the screw runs into the `ply_t` box wall, its tip `screw_len_tol` short of the far side (`screw_past` 0), and a bore the head's size runs to the front. The holes and countersinks are `screw_tol` over size.

**Print:** base, lever, main hinge pins and bail print in place together, standing on end; the bail is loose until its hinge bolt goes in. The `arm_gap` above and below each arm leaves room for print supports, made beside the latch as `{name}_print_support`; only the arm's bail hinge ring meets the lever's rings, tip to tip, as hinge rings do. The keeper's blocks print on their own.

**Parts:** the result is a compound of the base, the lever, the main hinge pins, the bail (arms, rings and bar), the keeper (`{name}_keeper_0` up) and the hardware (the bail bar's and the bail hinge's bolts and nuts). The number of keeper blocks, and of the supports standing on the arms below, is set when the latch is built: rebuild after changing `arms`.

## Isometric View

![isometric view](figures/latch-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/latch-2.svg)

## Parameter reference

| name | default | note |
| --- | --- | --- |
| **Catch** |  |  |
| `height` | `52` | latch height along the hinge axes: the main hinge sections, the arms and their gaps (a 50 mm bolt, its head recessed) |
| `arms` | `2` | bail arms, each between two main hinge sections (arms + 1 of them) |
| `latch_width` | `74` | overall, lever tip to the far side of the bail bar |
| `max_depth` (N) | `11.5` | box wall to the lever front: how far the latch stands proud |
| `hinge_diam` (H) | `9` | main hinge ring outside diameter |
| `hinge_spacing` (J) | `12.5` | effective length to the body: bail hinge axis to main hinge axis |
| `bail_length` (K) | `41.8` | effective length to the bail: bail hinge axis to bail bar axis |
| `backset` (L) | `3.58` | bail hinge behind the line from the main hinge axis to the bar, closed (the over-centre lock) |
| `bar_offset` (M) | `-2.1` | bail bar axis out from the main hinge axis, closed (+ = away from the wall) |
| `arm_gap` (E) | `1.4` | bail arm to the parts below and above it (room for the slicer's supports) |
| `bar_height` (F) | `=height / (2 * arms + 1) - 2 * arm_gap` | each bail arm's thickness along the hinge axes (print height): its band one bail hinge ring |
| `main_gap` (D) | `1` | base top to keeper bottom: the gap at the lid/body parting line |
| **Main hinges** |  |  |
| `rings` | `3` | rings in each main hinge, alternating base / lever (odd: a base ring at each end) |
| `pin_diam` | `4` | main hinge pin shaft diameter |
| `hinge_tol` | `0.4` | pin to ring, radial; hinge\_tol / √2 across the pin's 45 degree flares |
| `end_gap` | `0.1` | between neighbouring rings, along the axis |
| `roll_clearance` | `0.6` | base to the lever's rings |
| **Bail** |  |  |
| `bail_diam` | `8` | bail hinge ring outside diameter (the arm's boss in the lever) |
| `bail_bore` | `3.4` | bail hinge rings' bore round their bolt, the hinge's pin |
| `slot_clr` | `0.4` | arm to its slots in the base, lever and keeper |
| `bolt_d` | `3` | bolts' diameter (M3), along the bail bar and as the bail hinge pin |
| `bolt_len` | `50` | bolts' length under the head (ISO 7380 button head) |
| `bolt_head_d` | `5.7` | bolt button head diameter |
| `bolt_head_h` | `1.65` | bolt button head height |
| `head_clr` | `0.3` | head recess clearance over the head's diameter |
| `head_gap` | `0.2` | head recess depth past the head |
| `bridge_skin` | `0.2` | sacrificial layer across the bore at each head recess's roof, so the roof bridges; the bolt is pushed through it |
| `bar_hole` | `3.3` | bolt hole along the bail bar (M3 + print tolerance) |
| `nut_af` | `5.5` | nut across flats (M3) |
| `nut_h` | `4` | nut height (M3 nylon insert lock nut) |
| `nut_clr` | `0.3` | nut pocket clearance across flats (print tolerance) |
| `seat_clr` | `0.2` | keeper seat clearance round the bail bar |
| **Mounting screws** |  |  |
| `screw_len` | `16` | countersunk mounting screw length, head included (4g x 5/8 in self-tapper) |
| `screw_len_tol` | `0.5` | added to screw\_len when setting the head: the tip stops this short |
| `ply_t` | `6` | box wall the screws go into (ply sheet) |
| `screw_past` | `0` | screw tip past the far side of the ply (+ for a nut behind it) |
| `screw_diam` | `2.9` | screw thread diameter (4g) |
| `screw_head_d` | `5.6` | countersunk head diameter (4g) |
| `screw_head_angle` | `90 deg` | countersunk head included angle |
| `screw_tol` | `0.3` | print tolerance added to the screw holes' and countersinks' diameters |
| **Parts** |  |  |
| `wall_gap` | `0.3` | lever back face to the box wall |
| `lever_top` | `7.5` | lever top below the main hinge axis |
| `keeper_lip` | `1.5` | keeper in front of the bail bar |
| `keeper_min_wall` | `0.5` | keeper's thinnest edge between the wall and the bar seat: anything thinner is cut off |
| `support_gap` | `0.2` | print supports to the parts across (print layout only) |
| `support_z_gap` | `0.1` | print supports' interface layers to the parts above and below |
| `support_line_w` | `0.44` | print supports' line width |
| `support_layer_h` | `0.2` | print supports' layer height (each interface layer) |
| `support_lines` | `4` | print supports' gap between walls, in line widths |
| `support_density` | `0.33` | print supports' interface layers, share of the area in strips |
| `lever_taper` | `3` | lever back face in from the wall plane at the tip, tapering to nothing at the bail hinge |
| `lift_r` | `6` | lever lift recess radius |
| `lift_depth` | `3` | lift recess depth into the lever's bottom face |
| `lift_inset` | `3` | lift recess centre in from the lever back |

## Section

![isometric view](figures/latch-3.svg)

*Isometric view at the defaults, from the front, right and above, enlarged, the front right quarter (x > 0, y &lt; 29.596) cut away: each part in its own colour (base blue, lever orange, the main hinge pins red, the bail green, the keeper purple, the bolts and nuts grey), the cut faces hatched, the origin marked, the local x, y and z axes beside it.*

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `hinge_height` | `(height - arms * (bar_height + 2 * arm_gap)) / (arms + 1)` | 10.4 | height of each main hinge section: the height left by the arms and their gaps, shared |
| `keeper_height` | `hinge_height` | 10.4 | each keeper block's height along the axes: in line with a main hinge section |
| `pitch` (G) | `hinge_height + bar_height + 2 * arm_gap` | 20.8 | one main hinge section and the arm band above it |
| `z_lo` | `hinge_height` | 10.4 | top of everything below the first arm |
| `z_arm` | `z_lo + arm_gap` | 11.8 | the first arm's bottom |
| `z_top` | `z_arm + bar_height` | 19.4 | the first arm's top |
| `z_up` | `z_top + arm_gap` | 20.8 | bottom of everything above the first arm |
| `over_centre` | `asin(backset / hinge_spacing)` | 16.643 | lock angle at the main axis: bail hinge past the main-axis-to-bar line |
| `arm_tilt` | `asin(backset / bail_length)` | 4.913 | arm to the main-axis-to-bar line |
| `bar_r` | `sqrt(bail_length ^ 2 - backset ^ 2) - sqrt(hinge_spacing ^ 2 - backset ^ 2)` | 29.67 | main axis to bar |
| `bar_dir` | `asin(bar_offset / bar_r)` | -4.059 | main axis to bar, from vertical (+ = out from the wall) |
| `bail_lean` | `bar_dir + arm_tilt` | 0.854 | arm's lean from the box wall, closed (+ = bar out) |
| `stretch` | `bar_r - (bail_length - hinge_spacing)` | 0.37 | how much closer the bar must come while the bail hinge passes centre |
| `pivot_x` | `-hinge_spacing * sin(bar_dir + over_centre)` | -2.723 | bail hinge axis, closed |
| `pivot_y` | `-hinge_spacing * cos(bar_dir + over_centre)` | -12.2 | bail hinge axis, closed |
| `bar_x` | `bar_offset` | -2.1 | bail bar axis, closed |
| `bar_y` | `bar_r * cos(bar_dir)` | 29.596 | bail bar axis, closed |
| `lever_len` | `latch_width - bar_y - hinge_diam / 2` | 39.904 | main hinge axis to the lever tip |
| `pin_y` | `max_depth - hinge_diam / 2` | 7 | main hinge axis out from the box wall |
| `ring_clr` | `bail_diam / 2 + slot_clr` | 4.4 | bail hinge ring's clearance radius in the lever |
| `front` | `hinge_diam / 2` | 4.5 | lever front face, flush with the hinge rings |
| `back` | `wall_gap - pin_y` | -6.7 | lever back face |
| `taper_top` | `pivot_y - bail_diam / 2` | -16.2 | top of the lever back's taper: just under the bail hinge ring |
| `wall` | `-pin_y` | -7 | box wall (and lid wall) |
| `base_bot` | `hinge_diam / 2 + roll_clearance` | 5.1 | base bottom, clear of the lever's rings |
| `parting_y` | `(bar_y + base_bot) / 2` | 17.348 | lid/body parting line above the main hinge axis: where base and keeper are the same height |
| `base_top` | `parting_y - main_gap / 2` | 16.848 | base top |
| `keeper_bot` | `parting_y + main_gap / 2` | 17.848 | keeper bottom |
| `recess_h` | `bolt_head_h + head_gap` | 1.85 | bolt head recess depth into the bottom end |
| `recess_r` | `(bolt_head_d + head_clr) / 2` | 3 | bolt head recess radius |
| `seat_r` | `hinge_diam / 2 + seat_clr` | 4.7 | keeper seat radius, round the bail bar |
| `keeper_front` | `bar_x + seat_r + keeper_lip` | 4.1 | keeper front face |
| `trim_y` | `bar_y - sqrt(seat_r ^ 2 - (bar_x - wall - keeper_min_wall) ^ 2)` | 27.943 | keeper's edge at the wall cut off above this, where it is under keeper\_min\_wall |
| `base_front` | `keeper_front` | 4.1 | base front face, flush with the keeper's |
| `seat_x` | `wall + screw_len + screw_len_tol - (ply_t - screw_past)` | 3.5 | countersunk screw heads' top face: the screw through the ply, its tip screw\_past beyond |
| `sink_depth` | `(screw_head_d - screw_diam) / 2 / tan(screw_head_angle / 2)` | 1.35 | countersink depth |
| `screw_yb` | `(base_bot + base_top) / 2` | 10.974 | base screw height |
| `screw_yk` | `(keeper_bot + bar_y - seat_r) / 2` | 21.372 | keeper screw height, between its bottom and the bar seat |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `(rings) - 1.5` | hinge: a hinge needs at least two rings |
| <details><summary>expression</summary><code>(hinge_height) / (rings) - (end_gap) - ((hinge_diam - pin_diam) / 2 - hinge_tol)</code></details> | hinge: the rings are too short for their wall |
| <details><summary>expression</summary><code>(hinge_diam) / 2 - (2 * roll_clearance) / 2 + (2 * (roll_clearance + 1)) - 2 * (0.2)</code></details> | hinge: side A's leaf is too short |
| <details><summary>expression</summary><code>(hinge_diam) / 2 - (2 * roll_clearance) / 2 + (2 * (lever_top + 1 - hinge_diam / 2)) - 2 * (0.2)</code></details> | hinge: side B's leaf is too short |
| `(pin_y - wall_gap) - 2 * (0.2)` | hinge: the leaves are too thin for their chamfer |
| `(pin_y - wall_gap) - (0.3)` | hinge: the countersinks are deeper than the leaves |
| `(2 * (roll_clearance + 1)) / 2 - (0.3) - (0.2)` | hinge: side A's countersinks break out of its leaf's end |
| `(2 * (lever_top + 1 - hinge_diam / 2)) / 2 - (0.3) - (0.2)` | hinge: side B's countersinks break out of its leaf's end |
| `(hinge_height) / (rings) - 2 * (0.3)` | hinge: the countersinks run into each other |
| `(2 * arms + 1) - 1.5` | hinge: a hinge needs at least two rings |
| `(height) / (2 * arms + 1) - (end_gap) - ((bail_diam - bail_bore) / 2)` | hinge: the rings are too short for their wall |
| <details><summary>expression</summary><code>(hinge_diam) / 2 - (2 * roll_clearance) / 2 + (2 * (roll_clearance + 1)) - 2 * (0.2)</code></details> | hinge: side A's leaf is too short |
| <details><summary>expression</summary><code>(hinge_diam) / 2 - (2 * roll_clearance) / 2 + (2 * (lever_top + 1 - hinge_diam / 2)) - 2 * (0.2)</code></details> | hinge: side B's leaf is too short |
| `(pin_y - wall_gap) - 2 * (0.2)` | hinge: the leaves are too thin for their chamfer |
| `(pin_y - wall_gap) - (0.3)` | hinge: the countersinks are deeper than the leaves |
| `(2 * (roll_clearance + 1)) / 2 - (0.3) - (0.2)` | hinge: side A's countersinks break out of its leaf's end |
| `(2 * (lever_top + 1 - hinge_diam / 2)) / 2 - (0.3) - (0.2)` | hinge: side B's countersinks break out of its leaf's end |
| `(height) / (2 * arms + 1) - 2 * (0.3)` | hinge: the countersinks run into each other |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "Latch: Latch",
# aliases Latch_height, Latch_arms, ...
obj = primlib.make("latch", doc, "Latch")
obj = primlib.make("latch", doc, "Latch", height='52', arms='2')   # starting values

# into another sheet, or with plain shared aliases (height, ...)
obj = primlib.make("latch", doc, "Latch", sheet=sheet)
obj = primlib.make("latch", doc, "Latch", prefix="")

# or drive params from expressions you already have
obj = primlib.make("latch", doc, "Latch", sheet=sheet,
                 bind={"height": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Latch**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "latch"`. They are plain FreeCAD objects: the saved file does not need primlib.

## Sign-off

|  | signed off |
| --- | --- |
| Document | in development: not ready for sign-off |
| Drawing | in development: not ready for sign-off |
