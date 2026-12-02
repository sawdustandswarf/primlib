<!-- Generated from sphere.html by `primlib markdown`: edit the generator, not this file. -->

# Sphere

`primlib/primitives/sphere.py` · class `Sphere` · [all primitives](../../index.md)

A ball `diameter` across.

The origin is its centre. It runs from -`radius` to `radius` in x, y and z.

A sphere can't print without support: its lower half overhangs more than 45 degrees, and it touches the bed at a point. Print it on a support, or cut it in half and print each half on its flat face.

## Isometric View

![isometric view](figures/sphere-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/sphere-2.svg)

## Parameter reference

| name | default | note |
| --- | --- | --- |
| `diameter` | `30` | across, in every direction |

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `radius` | `diameter / 2` | 15 | half the diameter |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `diameter` | diameter must be positive |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "Sphere: Sphere",
# aliases Sphere_diameter, ...
obj = primlib.make("sphere", doc, "Sphere")
obj = primlib.make("sphere", doc, "Sphere", diameter='30')   # starting values

# into another sheet, or with plain shared aliases (diameter, ...)
obj = primlib.make("sphere", doc, "Sphere", sheet=sheet)
obj = primlib.make("sphere", doc, "Sphere", prefix="")

# or drive params from expressions you already have
obj = primlib.make("sphere", doc, "Sphere", sheet=sheet,
                 bind={"diameter": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Sphere**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "sphere"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "sphere",
  "title": "Sphere",
  "params": {
    "diameter": 30
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "sphere_pair",
  "title": "Two spheres",
  "params": {
    "diameter": 30,
    "spacing": 40
  },
  "parts": [
    {"name": "sphere", "primitive": "sphere"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "sphere", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "sphere", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | changed since v0.1 RB 2026-11-25 |
| Drawing | changed since v0.1 RB 2026-11-25 |
