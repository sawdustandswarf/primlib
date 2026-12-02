<!-- Generated from obround.html by `primlib markdown`: edit the generator, not this file. -->

# Obround

`primlib/primitives/obround.py` · class `Obround` · [all primitives](../../index.md)

A bar with half-round ends: `length` along x end to end, `width` along y, `height` along z. Each end is a half circle `width` across.

The origin is the centre of its bottom face. It runs from -`length`/2 to `length`/2 in x, -`width`/2 to `width`/2 in y, and 0 to `height` in z.

It prints standing on its bottom face, with no overhangs.

## Isometric View

![isometric view](figures/obround-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/obround-2.svg)

## Parameter reference

| name | default | note |
| --- | --- | --- |
| `length` | `50` | end to end, along x |
| `width` | `20` | across, along y: the ends' diameter |
| `height` (C) | `10` | size along z |

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `radius` | `width / 2` | 10 | the ends' radius |
| `straight` | `length - width` | 30 | the length of the straight sides |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `width` | width must be positive |
| `height` | height must be positive |
| `straight` | length must be more than width: use a cylinder |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "Obround: Obround",
# aliases Obround_length, Obround_width, ...
obj = primlib.make("obround", doc, "Obround")
obj = primlib.make("obround", doc, "Obround", length='50', width='20')   # starting values

# into another sheet, or with plain shared aliases (length, ...)
obj = primlib.make("obround", doc, "Obround", sheet=sheet)
obj = primlib.make("obround", doc, "Obround", prefix="")

# or drive params from expressions you already have
obj = primlib.make("obround", doc, "Obround", sheet=sheet,
                 bind={"length": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Obround**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "obround"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "obround",
  "title": "Obround",
  "params": {
    "length": 50,
    "width": 20,
    "height": 10
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "obround_pair",
  "title": "Two obrounds",
  "params": {
    "length": 50,
    "width": 20,
    "height": 10,
    "spacing": 60
  },
  "parts": [
    {"name": "obround", "primitive": "obround"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "obround", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "obround", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | changed since v0.1 RB 2026-11-25 |
| Drawing | changed since v0.1 RB 2026-11-25 |
