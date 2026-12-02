<!-- Generated from sleeve_clearance.html by `primlib markdown`: edit the generator, not this file. -->

# Sleeve clearance

`primlib/primitives/sleeve_clearance.py` · class `SleeveClearance` · [all primitives](../../index.md)

The clearance envelope of a sleeve, used as a cutting tool to make the pocket a sleeve turns in. Takes every sleeve parameter, so it stays in step with the sleeve it clears.

**Frame:** the sleeve's: the axis along z, the pin segment from z = 0 to `height`; the origin is the centre of its bottom end.

**Envelope:** only the sleeve's outside counts: the outer wall and the 45-degree W flanks are each offset by `clearance` along their own normal, and the inside -- bore and pin -- is filled solid to the axis.

**Ends:** the flanks meet the offset ends in sharp corners (as the pin's clearance envelope does), so the gap is `clearance` normal to every face. The ends are flat, `clearance` beyond the sleeve's ridge rings; a stack of these overlaps its neighbours there, which is harmless for a pocket cut.

## Isometric View

![isometric view](figures/sleeve_clearance-1.svg)

*Isometric view at the defaults, from the front, right and above: the origin ringed, the local x, y and z axes beside it.*

## 3rd Angle View: clearance 1

![third angle projection](figures/sleeve_clearance-2.svg)

## Parameter reference

| name | default | note |
| --- | --- | --- |
| `height` | `10` | sleeve height, one pin segment |
| `diam` | `6` | pin shaft diameter |
| `diam_end` | `10` | pin flare diameter |
| `angle` | `45 deg` | pin flare flank angle to the end face |
| `diam_outer` | `13` | sleeve outside diameter |
| `tolerance` | `0.1` | running clearance, normal to every pin face |
| `end_gap` | `0` | gap to the next stacked sleeve (half at each end) |
| `clearance` (A) | `0.2` | gap around the sleeve, normal to every face |

## Fit with Sleeve

The sleeve this envelope clears. Its parameters follow this part's; the rest keep the [sleeve](sleeve.md) defaults.

| sleeve param | bound to |
| --- | --- |
| `height` | `height` |
| `diam` | `diam` |
| `diam_end` | `diam_end` |
| `angle` | `angle` |
| `diam_outer` | `diam_outer` |
| `tolerance` | `tolerance` |
| `end_gap` | `end_gap` |

![section through the axis](figures/sleeve_clearance-3.svg)

*Sleeve clearance (blue) with sleeve (orange) at the defaults. Mate vertices are numbered p0, p1, …*

Check of the two sections: the mate lies wholly inside this part. Minimum clearance **0.2 mm**, at p2–p3.

| mate face | closest point on mate (r, z) | closest point on this part (r, z) | clearance (mm) |
| --- | ---: | ---: | ---: |
| p0–p1 | 5.141, 0 | 5.283, -0.141 | 0.2 |
| p1–p2 | 6.5, 1.359 | 6.641, 1.217 | 0.2 |
| p2–p3 | 5.141, 10 | 5.283, 10.141 | 0.2 |
| p3–p4 | 5.141, 10 | 5.283, 10.141 | 0.2 |
| p4–p5 | 3.1, 7.959 | 3.1, 10.2 | 2.241 |
| p5–p0 | 5.141, 0 | 5.283, -0.141 | 0.2 |

![section through the axis](figures/sleeve_clearance-4.svg)

*Detail at the minimum clearance (p2–p3), 2.4 mm square.*

![section through the axis](figures/sleeve_clearance-5.svg)

*Detail at p0, bottom ridge ring: clearance 0.2 mm, 2.4 mm square.*

![section through the axis](figures/sleeve_clearance-6.svg)

*Detail at p1, flank meets the outer wall: clearance 0.2 mm, 2.4 mm square.*

## Section

![isometric view](figures/sleeve_clearance-7.svg)

*Isometric view at the defaults, from the front, right and above, enlarged, the front right quarter (x > 0, y &lt; 0) cut away: the cut faces hatched, the origin marked, the local x, y and z axes beside it.*

## Derived values

Expanded inline into the object expressions; values shown at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `outer_r` | `diam_outer / 2` | 6.5 | outside radius |
| `throat_r` | `diam / 2 + tolerance` | 3.1 | bore radius at the waist |
| `flare_r` | `diam_end / 2 + tolerance / tan(angle / 2)` | 5.241 | envelope flare radius (at z = -tolerance) |
| `bottom` | `end_gap / 2` | 0 | lowest point (bottom ridge ring) |
| `top` | `height - end_gap / 2` | 10 | highest point (top ridge ring) |
| `ridge_r` | `flare_r - (tolerance + bottom) / tan(angle)` | 5.141 | ridge ring: envelope flank at the end face |
| `valley_z` | `(ridge_r - throat_r) * tan(angle)` | 2.041 | height of each bore flank cone |
| `rim_h` | `outer_r - ridge_r` | 1.359 | height of each outer flank |
| `corner` | `clearance * tan(22.5 deg)` | 0.083 | shift of each 45-degree flank corner |

## Valid range

Checked when the primitive is built; later edits to the sheet are not checked.

| must be > 0 | otherwise |
| --- | --- |
| `diam_end - diam` | diam\_end must exceed diam |
| `outer_r - ridge_r` | diam\_outer leaves no wall around the pin flare |
| `end_gap < 0 ? 0 : 1` | end\_gap must not be negative |
| `valley_z` | end\_gap is too large: the end face misses the bore flank |
| `top - bottom - 2 * rim_h` | height is too small for the outer flanks |
| `top - bottom - 2 * valley_z` | height is too small for the bore flanks |

## FreeCAD

```python
import primlib
# appended to the document's Params sheet under "SleeveClearance: Sleeve clearance",
# aliases SleeveClearance_height, SleeveClearance_diam, ...
obj = primlib.make("sleeve_clearance", doc, "SleeveClearance")
obj = primlib.make("sleeve_clearance", doc, "SleeveClearance", height='10', diam='6')   # starting values

# into another sheet, or with plain shared aliases (height, ...)
obj = primlib.make("sleeve_clearance", doc, "SleeveClearance", sheet=sheet)
obj = primlib.make("sleeve_clearance", doc, "SleeveClearance", prefix="")

# or drive params from expressions you already have
obj = primlib.make("sleeve_clearance", doc, "SleeveClearance", sheet=sheet,
                 bind={"height": "MyAlias * 2"})
```

In the FreeCAD GUI: the **primlib** workbench has a button for **Sleeve clearance**. Its parameters are appended to the document's `Params` sheet under a title row, or to the selected spreadsheet if one is selected.

Objects created: the spreadsheet rows, a sketch `<name>_sketch` whose vertex *i* is held by constraints `ri` and `zi`, and the `Part::Revolution` `<name>`, tagged `PrimlibPrimitive = "sleeve_clearance"`. They are plain FreeCAD objects: the saved file does not need primlib.

## prim format

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "primitive": "sleeve_clearance",
  "title": "Sleeve clearance",
  "params": {
    "height": 10,
    "diam": 6,
    "diam_end": 10,
    "angle": 45,
    "diam_outer": 13,
    "tolerance": 0.1,
    "end_gap": 0,
    "clearance": 0.2
  }
}
```

## In a recipe

```json
{
  "format": "primlib.prim",
  "version": "0.1",
  "kind": "assembly",
  "primitive": "sleeve_clearance_pair",
  "title": "Two sleeve clearances",
  "params": {
    "height": 10,
    "diam": 6,
    "diam_end": 10,
    "angle": 45,
    "diam_outer": 13,
    "tolerance": 0.1,
    "end_gap": 0,
    "clearance": 0.2,
    "spacing": 30
  },
  "parts": [
    {"name": "sleeve_clearance", "primitive": "sleeve_clearance"}
  ],
  "place": [
    {"id": 0, "op": "instance", "name": "First", "part": "sleeve_clearance", "at": ["0", "0", "0"], "turn": []},
    {"id": 1, "op": "instance", "name": "Second", "part": "sleeve_clearance", "at": ["spacing", "0", "0"], "turn": []},
    {"id": 2, "op": "group", "name": "pair", "of": [0, 1]}
  ]
}
```

## Notes

The 3rd angle drawing (clearance 1) is not to scale: its `clearance` is exaggerated to 1 so the gap shows; at the default 0.2 the sleeve's outline sits on the envelope's.

## Sign-off

|  | signed off |
| --- | --- |
| Document | changed since v0.1 RB 2026-11-26 |
| Drawing | v0.1 RB 2026-11-26 |
