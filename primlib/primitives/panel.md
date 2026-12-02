<!-- Generated from panel.html by `primlib markdown`: edit the generator, not this file. -->

# Panel

`primlib/primitives/panel.py` · class `Panel` · [all primitives](../../index.md)

A flat sheet cut to size: `length` along x, `width` along y, `thickness` along z. Sheet stock such as plywood, cut rather than printed.

The origin is the front left corner of its bottom face. The sheet runs from 0 to `length` in x, 0 to `width` in y and 0 to `thickness` in z.

It is cut and listed lying flat; an assembly turns it into place.

## Isometric View

![isometric view](figures/panel-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/panel-2.svg)

## Parameter reference

| name | default | note |
| --- | --- | --- |
| `length` | `300` | size along x |
| `width` | `200` | size along y |
| `thickness` (C) | `6.5` | the sheet's thickness, along z |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `length` | length must be positive |
| `width` | width must be positive |
| `thickness` | thickness must be positive |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "Panel: Panel",
# aliases Panel_length, Panel_width, ...
obj = primlib.make("panel", doc, "Panel")
obj = primlib.make("panel", doc, "Panel", length='300', width='200')   # starting values

# into another sheet, or with plain shared aliases (length, ...)
obj = primlib.make("panel", doc, "Panel", sheet=sheet)
obj = primlib.make("panel", doc, "Panel", prefix="")

# or drive params from expressions you already have
obj = primlib.make("panel", doc, "Panel", sheet=sheet,
                 bind={"length": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Panel**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, the hidden helper objects described above, and the result `<name>`, tagged `PrimlibPrimitive = "panel"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "panel",
  "title": "Panel",
  "params": {
    "length": 300,
    "width": 200,
    "thickness": 6.5
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "panel_pair",
  "title": "Two panels",
  "params": {
    "length": 300,
    "width": 200,
    "thickness": 6.5,
    "spacing": 310
  },
  "parts": [
    {"name": "panel", "primitive": "panel"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "panel", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "panel", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | changed since v0.1 RB 2026-11-25 |
| Drawing | changed since v0.1 RB 2026-11-25 |
