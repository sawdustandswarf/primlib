<!-- Generated from pin.html by `primlib markdown`: edit the generator, not this file. -->

# Retained pin

`primlib/primitives/pin.py` · class `Pin` · [all primitives](../../index.md)

A retained pin: a straight shaft capped at each end by a conical flare. A sleeve snapped over the shaft is trapped between the flares.

**Frame:** the axis along z, the end faces at z = 0 and `height`; the origin is the centre of the bottom end face.

**Flares:** each opens from the shaft (`diam`) out to `diam_end` at its end face, the flank at `angle` to the end face, `cone` high.

**Clearance:** `clearance` grows every face along its own outward normal, giving the envelope the pin must clear in a bore. The grown flares keep the flank angle, so the flare diameter grows by 2c / tan(angle / 2), and the envelope stays centred on the nominal pin: it spans z = -c .. height + c.

## Isometric View

![isometric view](figures/pin-1.svg)

*Isometric view at the defaults, from the front, right and above, dimensioned with the first order parameters: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View

![third angle projection](figures/pin-2.svg)

## Parameter reference

| name | default | note |
| --- | --- | --- |
| `height` | `10` | overall height, end face to end face |
| `diam` | `6` | shaft diameter |
| `diam_end` | `10` | flare diameter at each end face |
| `angle` | `45 deg` | flare flank angle to the end face |
| `clearance` | `0` | growth normal to every face |

## Section

![isometric view](figures/pin-3.svg)

*Isometric view at the defaults, from the front, right and above, enlarged, the front right quarter (x > 0, y &lt; 0) cut away: the cut faces hatched, the origin marked, the local x, y and z axes beside it.*

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `shaft_r` | `diam / 2 + clearance` | 3 | shaft radius, grown |
| `flare_r` | `diam_end / 2 + clearance / tan(angle / 2)` | 5 | flare radius, grown |
| `cone` (D) | `(flare_r - shaft_r) * tan(angle)` | 2 | flare height |
| `bottom` | `-clearance` | 0 | lowest face |
| `top` | `height + clearance` | 10 | highest face |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `diam` | diam must be positive |
| `diam_end - diam` | diam\_end must exceed diam |
| `top - bottom - 2 * cone` | height is too small for the flares |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "Pin: Retained pin",
# aliases Pin_height, Pin_diam, ...
obj = primlib.make("pin", doc, "Pin")
obj = primlib.make("pin", doc, "Pin", height='10', diam='6')   # starting values

# into another sheet, or with plain shared aliases (height, ...)
obj = primlib.make("pin", doc, "Pin", sheet=sheet)
obj = primlib.make("pin", doc, "Pin", prefix="")

# or drive params from expressions you already have
obj = primlib.make("pin", doc, "Pin", sheet=sheet,
                 bind={"height": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Retained pin**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, a sketch `<name>_sketch` whose vertex *i* is held by constraints `ri` and `zi`, and the `Part::Revolution` `<name>`, tagged `PrimlibPrimitive = "pin"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "pin",
  "title": "Retained pin",
  "params": {
    "height": 10,
    "diam": 6,
    "diam_end": 10,
    "angle": 45,
    "clearance": 0
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "pin_pair",
  "title": "Two retained pins",
  "params": {
    "height": 10,
    "diam": 6,
    "diam_end": 10,
    "angle": 45,
    "clearance": 0,
    "spacing": 20
  },
  "parts": [
    {"name": "pin", "primitive": "pin"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "pin", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "pin", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Sign-off

|  | signed off |
| --- | --- |
| Document | v0.1 RB 2026-11-26 |
| Drawing | v0.1 RB 2026-11-26 |
