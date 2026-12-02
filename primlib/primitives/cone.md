<!-- Generated from cone.html by `primlib markdown`: edit the generator, not this file. -->

# Cone

`primlib/primitives/cone.py` · class `Cone` · [all primitives](../../index.md)

A cone `diameter_bottom` across at its base and `diameter_top` across at its top, `height` tall: a frustum (its tip cut off), or with either diameter 0 (not both), a cone to a point. The top may be wider than the bottom. Or the part of one from `start_angle` round to `stop_angle` (a sector).

Its axis is z. The origin is the centre of its bottom face. It runs from z = 0 to `height`, and round z from `start_angle` to `stop_angle`, anticlockwise from +x seen from above: 0 to 360 is the whole cone.

It prints standing on its bottom face. A top wider than the bottom overhangs: keep its side within 45 degrees of vertical (the `side_angle` derived value) to print without supports.

## Isometric View

![isometric view](figures/cone-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/cone-2.svg)

## Sector

![third angle projection](figures/cone-3.svg)

*Top view at `start_angle` 45, `stop_angle` 165.*

## Parameter reference

| name | default | note |
| --- | --- | --- |
| `diameter_bottom` | `30` | across the bottom face (z = 0); 0 for a point |
| `diameter_top` (B) | `10` | across the top face (z = height); 0 for a point |
| `height` | `25` | size along z |
| `start_angle` | `0` | where it starts round z, in degrees anticlockwise from +x |
| `stop_angle` | `360` | where it stops round z, in degrees anticlockwise from +x |

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `radius_bottom` | `diameter_bottom / 2` | 15 | half the bottom diameter |
| `radius_top` | `diameter_top / 2` | 5 | half the top diameter |
| `side_angle` (D) | `atan2(radius_top - radius_bottom; height)` | -21.801 | the side from vertical, outwards at the top when positive (over 45 overhangs) |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `diameter_bottom + 0.000001` | diameter\_bottom must be 0 or more |
| `diameter_top + 0.000001` | diameter\_top must be 0 or more |
| `diameter_bottom + diameter_top` | diameter\_bottom and diameter\_top can't both be 0 |
| `height` | height must be positive |
| `stop_angle - start_angle` | stop\_angle must be more than start\_angle |
| `360.000001 - (stop_angle - start_angle)` | start\_angle to stop\_angle must be 360 or less |
| `abs(diameter_top - diameter_bottom)` | diameter\_top and diameter\_bottom must differ: use a cylinder |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "Cone: Cone",
# aliases Cone_diameter_bottom, Cone_diameter_top, ...
obj = primlib.make("cone", doc, "Cone")
obj = primlib.make("cone", doc, "Cone", diameter_bottom='30', diameter_top='10')   # starting values

# into another sheet, or with plain shared aliases (diameter_bottom, ...)
obj = primlib.make("cone", doc, "Cone", sheet=sheet)
obj = primlib.make("cone", doc, "Cone", prefix="")

# or drive params from expressions you already have
obj = primlib.make("cone", doc, "Cone", sheet=sheet,
                 bind={"diameter_bottom": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Cone**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "cone"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "cone",
  "title": "Cone",
  "params": {
    "diameter_bottom": 30,
    "diameter_top": 10,
    "height": 25,
    "start_angle": 0,
    "stop_angle": 360
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "cone_pair",
  "title": "Two cones",
  "params": {
    "diameter_bottom": 30,
    "diameter_top": 10,
    "height": 25,
    "start_angle": 0,
    "stop_angle": 360,
    "spacing": 40
  },
  "parts": [
    {"name": "cone", "primitive": "cone"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "cone", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "cone", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | changed since v0.1 RB 2026-11-25 |
| Drawing | changed since v0.1 RB 2026-11-25 |
