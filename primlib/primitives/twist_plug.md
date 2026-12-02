<!-- Generated from twist_plug.html by `primlib markdown`: edit the generator, not this file. -->

# Twist plug

`primlib/primitives/twist_plug.py` · class `TwistPlug` · [all primitives](../../index.md)

**In development: not yet printed or proven.** Its geometry and defaults may change (docs/PLAN.md, 3.3).

The male half of a twist lock, built locked in a `twist_socket` with the same parameters at the same origin: a flange `body_d` across and `flange_t` thick on the socket's face (z = 0 to `flange_t`), a shaft `tol` inside the mouth down to `tol` off the floor, and `lugs` lugs, each `lug_angle` of arc from 0 deg anticlockwise (then every 360 / `lugs`), whose upper flank is the socket's flank raised `preload`, rounded `radius` at the root and `radius` - `tol` at the tip. Each lug's leading end (at 0 deg: the plug turns clockwise to lock) is lowered `lead`, running out over `lead_angle` (a smooth loft through a few sections; its angles are fixed when the plug is built). The flange's underside has a dimple over each detent bump, `tol` over.

**`mouth_d` is the mouth's sharp diameter (the lip's sharp inner edge, no rounds), not what calipers read, unlike `rail15` and `topeak_rail`, so check a print against it with care.**

To fit it, turn the plug `twist` anticlockwise of this, drop it in and turn it clockwise `twist`.

## Parameter reference

| name | default | note |
| --- | --- | --- |
| **Taper** |  |  |
| `mouth_d` | `30` | socket mouth diameter, at the lip's sharp inner edge |
| `depth` | `3.5` | socket depth, face to floor |
| `taper_angle` | `60` | undercut flank's angle to the face, deg |
| `radius` | `0.8` | round on the socket's floor corner and the lugs' root; the mouth and the lug tips take radius - tol |
| **Fit** |  |  |
| `tol` | `0.3` | clearance: radial at the shaft, the lug tips and the openings, axial at the floor; also how much smaller the convex rounds are |
| `preload` | `0.2` | the lugs' flanks are this much too high (along the axis) when the faces touch: the pull when locked |
| **Lugs** |  |  |
| `lugs` | `3` | number of lugs and openings |
| `lug_angle` | `40` | each lug's arc, deg |
| `twist` | `60` | turn from entry to locked, deg, clockwise seen from the plug |
| `open_clr` | `3` | openings' angular clearance past the lugs each side, deg |
| `lead` | `1` | each lug's flank lowered this much at its leading end, so it starts under the lip clear |
| `lead_angle` | `12` | arc over which the lead runs out to the full flank, deg |
| **Body** |  |  |
| `body_d` | `50` | socket boss and plug flange diameter |
| `body_t` | `5` | socket boss thickness, below the face |
| `flange_t` | `2` | plug flange thickness, above the face |
| **Detent** |  |  |
| `detent_r` | `1` | detent bump's sphere radius |
| `detent_h` | `0.4` | detent bump's height above the socket face |
| `detent_pos` | `=(mouth_d + body_d) / 4` | detent's distance from the axis |
| `detent_angle` | `=lug_angle / 2` | detent's angle (one per lug), deg |
| **Span** |  |  |
| `overlap` | `1` | how far tools reach past a face, for clean booleans |

## Shape

![drawing](figures/twist_plug-1.svg)

*Plan view from above at the defaults: each solid's top face, with every edge below it drawn thin.*

![drawing](figures/twist_plug-2.svg)

*Section at y = 0, looking along +y.*

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `m` | `mouth_d / 2` | 15 | mouth radius |
| `floor_r` | `m + depth / tan(taper_angle)` | 17.021 | floor radius, at the flank's foot |
| `r_small` | `radius - tol` | 0.5 | the convex rounds: socket mouth and lug tips |
| `mouth_t` | `r_small / tan(taper_angle / 2)` | 0.866 | tangent length of the mouth round |
| `root_t` | `radius / tan(taper_angle / 2)` | 1.386 | tangent length of the lug root round |
| `shaft_r` | `m - tol` | 14.7 | plug shaft radius |
| `lug_z` | `tol - depth` | -3.2 | lugs' underside, tol off the floor |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `r_small` | radius must be more than tol |
| `body_t - depth` | body\_t leaves no floor under the socket |
| `body_d / 2 - floor_r - tol - 1` | body\_d leaves under 1 of wall round the socket |
| `twist - open_clr - lug_angle` | a locked lug still overlaps its opening (twist too small) |
| `360 / lugs - twist - lug_angle - open_clr` | a locked lug overlaps the next opening (twist or lug\_angle too big) |
| `lug_angle - lead_angle` | lead\_angle must be less than lug\_angle |
| `lead - preload` | lead must be more than preload, or the lugs can't start under the lips |
| `detent_pos - detent_r - m - mouth_t` | the detent is inside the mouth |
| `body_d / 2 - detent_pos - detent_r` | the detent is off the boss |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "TwistPlug: Twist plug",
# aliases TwistPlug_mouth_d, TwistPlug_depth, ...
obj = primlib.make("twist_plug", doc, "TwistPlug")
obj = primlib.make("twist_plug", doc, "TwistPlug", mouth_d='30', depth='3.5')   # starting values

# into another sheet, or with plain shared aliases (mouth_d, ...)
obj = primlib.make("twist_plug", doc, "TwistPlug", sheet=sheet)
obj = primlib.make("twist_plug", doc, "TwistPlug", prefix="")

# or drive params from expressions you already have
obj = primlib.make("twist_plug", doc, "TwistPlug", sheet=sheet,
                 bind={"mouth_d": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Twist plug**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "twist_plug"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "twist_plug",
  "title": "Twist plug",
  "params": {
    "mouth_d": 30,
    "depth": 3.5,
    "taper_angle": 60,
    "radius": 0.8,
    "tol": 0.3,
    "preload": 0.2,
    "lugs": 3,
    "lug_angle": 40,
    "twist": 60,
    "open_clr": 3,
    "lead": 1,
    "lead_angle": 12,
    "body_d": 50,
    "body_t": 5,
    "flange_t": 2,
    "detent_r": 1,
    "detent_h": 0.4,
    "detent_pos": 20,
    "detent_angle": 20,
    "overlap": 1
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "twist_plug_pair",
  "title": "Two twist plugs",
  "params": {
    "mouth_d": 30,
    "depth": 3.5,
    "taper_angle": 60,
    "radius": 0.8,
    "tol": 0.3,
    "preload": 0.2,
    "lugs": 3,
    "lug_angle": 40,
    "twist": 60,
    "open_clr": 3,
    "lead": 1,
    "lead_angle": 12,
    "body_d": 50,
    "body_t": 5,
    "flange_t": 2,
    "detent_r": 1,
    "detent_h": 0.4,
    "detent_pos": 20,
    "detent_angle": 20,
    "overlap": 1,
    "spacing": 60
  },
  "parts": [
    {"name": "twist_plug", "primitive": "twist_plug"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "twist_plug", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "twist_plug", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | in development: not ready for sign-off |
