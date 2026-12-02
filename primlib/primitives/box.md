<!-- Generated from box.html by `primlib markdown`: edit the generator, not this file. -->

# Box

`primlib/primitives/box.py` · class `Box` · [all primitives](../../index.md)

A rectangular block: `length` along x, `width` along y, `height` along z.

The origin is the front left corner. The block runs from 0 to `length` in x, 0 to `width` in y and 0 to `height` in z.

It prints standing on its bottom face (z = 0), with no overhangs.

## Isometric View

![isometric view](figures/box-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/box-2.svg)

## Parameter reference

| name | default | note |
| --- | --- | --- |
| `length` | `40` | size along x |
| `width` | `30` | size along y |
| `height` | `20` | size along z |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `length` | length must be positive |
| `width` | width must be positive |
| `height` | height must be positive |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "Box: Box",
# aliases Box_length, Box_width, ...
obj = primlib.make("box", doc, "Box")
obj = primlib.make("box", doc, "Box", length='40', width='30')   # starting values

# into another sheet, or with plain shared aliases (length, ...)
obj = primlib.make("box", doc, "Box", sheet=sheet)
obj = primlib.make("box", doc, "Box", prefix="")

# or drive params from expressions you already have
obj = primlib.make("box", doc, "Box", sheet=sheet,
                 bind={"length": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Box**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "box"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "box",
  "title": "Box",
  "params": {
    "length": 40,
    "width": 30,
    "height": 20
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "box_pair",
  "title": "Two boxes",
  "params": {
    "length": 40,
    "width": 30,
    "height": 20,
    "spacing": 50
  },
  "parts": [
    {"name": "box", "primitive": "box"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "box", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "box", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | changed since v0.1 RB 2026-11-25 |
| Drawing | changed since v0.1 RB 2026-11-25 |
