<!-- Generated from cylinder.html by `primlib markdown`: edit the generator, not this file. -->

# Cylinder

`primlib/primitives/cylinder.py` · class `Cylinder` · [all primitives](../../index.md)

A round rod `diameter` across and `height` tall, or the part of one from `start_angle` round to `stop_angle` (a sector).

Its axis is z. The origin is the centre of its bottom face. It runs from z = 0 to `height`, and round z from `start_angle` to `stop_angle`, anticlockwise from +x seen from above: 0 to 360 is the whole cylinder.

It prints standing on its bottom face, with no overhangs.

## Isometric View

![isometric view](figures/cylinder-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/cylinder-2.svg)

## Sector

![third angle projection](figures/cylinder-3.svg)

*Top view at `start_angle` 45, `stop_angle` 165.*

## Parameter reference

| name | default | note |
| --- | --- | --- |
| `diameter` | `20` | across, in x and y |
| `height` | `30` | size along z |
| `start_angle` | `0` | where it starts round z, in degrees anticlockwise from +x |
| `stop_angle` | `360` | where it stops round z, in degrees anticlockwise from +x |

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `radius` | `diameter / 2` | 10 | half the diameter |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `diameter` | diameter must be positive |
| `height` | height must be positive |
| `stop_angle - start_angle` | stop\_angle must be more than start\_angle |
| `360.000001 - (stop_angle - start_angle)` | start\_angle to stop\_angle must be 360 or less |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "Cylinder: Cylinder",
# aliases Cylinder_diameter, Cylinder_height, ...
obj = primlib.make("cylinder", doc, "Cylinder")
obj = primlib.make("cylinder", doc, "Cylinder", diameter='20', height='30')   # starting values

# into another sheet, or with plain shared aliases (diameter, ...)
obj = primlib.make("cylinder", doc, "Cylinder", sheet=sheet)
obj = primlib.make("cylinder", doc, "Cylinder", prefix="")

# or drive params from expressions you already have
obj = primlib.make("cylinder", doc, "Cylinder", sheet=sheet,
                 bind={"diameter": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Cylinder**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "cylinder"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "cylinder",
  "title": "Cylinder",
  "params": {
    "diameter": 20,
    "height": 30,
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
  "primitive": "cylinder_pair",
  "title": "Two cylinders",
  "params": {
    "diameter": 20,
    "height": 30,
    "start_angle": 0,
    "stop_angle": 360,
    "spacing": 30
  },
  "parts": [
    {"name": "cylinder", "primitive": "cylinder"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "cylinder", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "cylinder", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | changed since v0.1 RB 2026-11-25 |
| Drawing | changed since v0.1 RB 2026-11-25 |
