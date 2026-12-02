<!-- Generated from dovetail.html by `primlib markdown`: edit the generator, not this file. -->

# Dovetail path

`primlib/paths/dovetail.py` · class `Dovetail` · [all primitives and paths](../../index.md)

The dovetail section of the rails and their housings: a tongue `depth` deep whose flanks lean out at `angle` to its tip face, so it is wider at the tip than at the root and can't pull out of its slot. It is `width` across where calipers read it (between vertical tangents to the tip radii), and everything else is worked from that. The tip corners are rounded `tip_radius`, the root corners `root_radius`.

**Frame** (`docs/GLOSSARY.md`): u across, centred on u = 0, sizes along it widths; v up, sizes along it heights. The root line is v = 0, the base above it and the tongue below, its tip at v = -`depth` (a rail hangs down from its support; `depth` is how far the tongue goes into its slot). A primitive maps (u, v) to its own plane: a rail's (y, z), or (r, z) about an axis for a revolved dovetail.

**The outline is closed** by a base: a rectangle `base_width` across and `base_height` high, standing on the root line (a rail's support, or the part of an object the tongue joins). It runs from the left root corner down the left flank, across the tip face, up the right flank to the right root corner, then round the base: anticlockwise, the tongue on its left. The root corners are rounded `root_radius` where the flanks turn onto the base's underside, so the base must be wider than the root and its rounds.

**One offset gives every mate.** `points(grow, face)` moves the flanks and the tip face `grow` normal to themselves (outwards when positive), and the base's faces `face` (its underside, the root line, down; its sides out; its top up), keeping the rounds concentric: the tip radius becomes `tip_radius` + `grow`, the root radius `root_radius` - `face`. A round of 0 or less is a sharp corner. So:

\- the tongue itself: `grow` 0, `face` 0; - its slot, the tongue grown by a clearance `c` normal to every face, base and all: `grow` = `face` = c (the mating face moves down by c); - a lead-in, the dovetail shrunk by `e` while its base stays: `grow` = -e, `face` 0; a slot's lead-in, c + e and c.

`widen` is added to every u but the groove's, half to each side: a printer's width offset.

**Option `groove`:** a centre groove in the tip face, `groove_width` at the tip face, `groove_depth` deep, its sides at `groove_angle`. It takes the same offset (a slot's guide is the groove shrunk by c).

**Status:** Designed: no primitive draws it yet. `tests/test_path.py` holds it, base included, to the outlines `rail15`, `topeak_rail` and their housings draw today, number for number, with lead-ins, offsets and clearances.

## Parameters

A primitive takes these into its own names: as its parameters, or as fixed parameters where they define the part. The profile's defaults are the 15 mm rail's.

| name | default | note |
| --- | --- | --- |
| `width` | `15` | the outside width, between vertical tangents to the tip radii, what calipers read |
| `angle` | `60` | the slope of the sides, flank to the tip face, deg |
| `depth` | `4` | root to tip, down v: how far the tongue goes into its slot |
| `tip_radius` | `1` | the radius of the two tip corners |
| `root_radius` | `0.2` | the radius of the two root corners, where the flanks turn onto the base |
| `base_width` | `15` | the base above the root: its width, centred |
| `base_height` | `1` | the base's height, up from the root line |

### Option `groove`

| name | default | note |
| --- | --- | --- |
| `groove_width` | `6` | the width of the centre groove at the tip face |
| `groove_depth` | `0.6` | the depth of the centre groove, up from the tip face |
| `groove_angle` | `45` | the slope of the groove's sides to the tip face, deg |

## Outline

![third angle projection](figures/dovetail-1.svg)

*The outline at the defaults, seen along its normal: u across, v up, the root line at v = 0, the base above it. Dimensions in mm.*

| measured on the solid | value | parameter |
| --- | ---: | --- |
| width, between vertical tangents to the tip rounds | 15 | `width` 15 |
| depth, root line to tip face | 4 | `depth` 4 |
| rounds | 0.2, 1 | `tip_radius` 1, `root_radius` 0.2 |
| base width | 15 | `base_width` 15 |
| base height, up from the root line | 1 | `base_height` 1 |

## Offsets

Each mate is the same outline offset: `points(grow, face)`. Drawn here: the tongue (blue, `grow` 0); its slot (orange), the tongue grown by a clearance g = 0.2 normal to every face, base and all (`grow` = `face` = g); and a lead-in (red, dashed), the dovetail shrunk by e = 0.5 with its base kept (`grow` = -e, `face` 0).

![drawing](figures/dovetail-2.svg)

*The three outlines, whole.*

![drawing](figures/dovetail-3.svg)

*The right side, larger: the slot's tip round is concentric with the tongue's, `tip_radius` + g; its root corner is `root_radius` - g, here 0, so sharp; its base is g further out and up.*

| measured on the solids | value | should be |
| --- | ---: | --- |
| gap, tongue to slot, at every point of the tongue | 0.2 to 0.2 | g = 0.2 |
| lead-in inside the tongue, flanks and tip face | 0.5 to 0.5 | e = 0.5 |

## Option `groove`

![third angle projection](figures/dovetail-4.svg)

*With a centre groove in the tip face, at the defaults. Dimensions in mm.*

![drawing](figures/dovetail-5.svg)

*The groove offset with the rest: the slot's guide is the groove shrunk by g; measured 0.2 to 0.216 from the tongue (its sharp corners stand further off at a few points, never nearer).*

## The points

`points(grow=g, face=f, widen=w, groove=True)`, the closed outline from the left root corner anticlockwise. A round of 0 or less is a sharp corner. `face` left out is `grow`; `widen` is a printer's width offset, half each side, and leaves the groove alone.

|  | point | u | v | round |
| --- | --- | --- | --- | --- |
| 0 | left root | `-(root_hw + g / sin(angle) + f / tan(angle) + w)` | `-f` | `root_radius - f` |
| 1 | left tip | `-(tip_hw + g / tan(angle / 2) + w)` | `-depth - g` | `tip_radius + g` |
| 2 | groove, left foot | `-(groove_width / 2 + g / tan(groove_angle) - g / sin(groove_angle))` | `-depth - g` | sharp |
| 3 | groove, left top | `-(groove_width / 2 - groove_depth / tan(groove_angle) + g / tan(groove_angle) - g / sin(groove_angle))` | `-depth + groove_depth - g` | sharp |
| 4 | groove, right top | `groove_width / 2 - groove_depth / tan(groove_angle) + g / tan(groove_angle) - g / sin(groove_angle)` | `-depth + groove_depth - g` | sharp |
| 5 | groove, right foot | `groove_width / 2 + g / tan(groove_angle) - g / sin(groove_angle)` | `-depth - g` | sharp |
| 6 | right tip | `tip_hw + g / tan(angle / 2) + w` | `-depth - g` | `tip_radius + g` |
| 7 | right root | `root_hw + g / sin(angle) + f / tan(angle) + w` | `-f` | `root_radius - f` |
| 8 | base, right foot | `base_width / 2 + f + w` | `-f` | sharp |
| 9 | base, right top | `base_width / 2 + f + w` | `base_height + f` | sharp |
| 10 | base, left top | `-(base_width / 2 + f + w)` | `base_height + f` | sharp |
| 11 | base, left foot | `-(base_width / 2 + f + w)` | `-f` | sharp |

## Derived values

Worked in from the width; values at the defaults.

| name | expression | value | note |
| --- | --- | ---: | --- |
| `t_tip` | `tip_radius / tan(angle / 2)` | 1.732 | tip radius's tangent length |
| `t_root` | `root_radius / tan(angle / 2)` | 0.346 | root radius's tangent length, into a base wider than the root |
| `tip_hw` | `width / 2 + t_tip - tip_radius` | 8.232 | tip half-width, sharp |
| `root_hw` | `tip_hw - depth / tan(angle)` | 5.923 | root half-width, sharp |
| `width_check` | `2 * (tip_hw - t_tip + tip_radius)` | 15 | the width, worked back from the sharp corners |

## Valid range

A primitive drawing the path takes these checks into its own (an option's only with it on). Its offsets have limits of their own: a lead-in e must be less than `tip_radius`, and a slot's root round goes sharp once g reaches `root_radius`.

| must be > 0 | otherwise |
| --- | --- |
| `angle` | angle must be more than 0 |
| `90 - angle` | angle must be less than 90 |
| `tip_radius >= 0 ? 1 : 0` | tip\_radius can't be negative |
| `root_radius >= 0 ? 1 : 0` | root\_radius can't be negative |
| `0.000001 - abs(width_check - width)` | the tip radii don't come to the width |
| `root_hw` | depth leaves no root |
| `depth / sin(angle) - t_tip - t_root` | depth is too small: the flanks are too short for their radii |
| `base_width / 2 - root_hw - t_root` | base\_width is narrower than the root and its radius |
| `base_height` | base\_height must be more than 0 |
| `groove_depth` | groove\_depth must be more than 0 |
| `depth - groove_depth` | the groove is deeper than the dovetail |
| `groove_angle` | groove\_angle must be more than 0 |
| `90 - groove_angle >= 0 ? 1 : 0` | groove\_angle can't be more than 90 |
| `groove_width / 2 - groove_depth / tan(groove_angle)` | the groove's sides meet before its top (groove\_width or groove\_depth) |
| `tip_hw - t_tip - groove_width / 2` | the groove and the tip radii leave no tip face between them |

## Use

```python
from primlib.core import Builder, Primitive
from primlib.paths.dovetail import Dovetail

D = Dovetail.declare()           # or declare(groove=True)

class Rail(Primitive):
    params = D.params + (...)        # or fixed = ..., to hold them
    derived = D.derived + (...)
    checks = D.checks + (...)

    @classmethod
    def build(cls, doc, name, sheet, env):
        b = Builder(doc, name, sheet, env)
        pts = Dovetail.points()                     # the tongue and its base
        # its slot: Dovetail.points(grow="clearance")
        # lead-in sections: Dovetail.points(grow="-end_taper", face="0")
        return b.finish(b.prism(None, pts, "yz", ("0", "length")))
```

A path makes no object of its own: the primitive's prism, loft or revolve sketch holds its points, bound to the sheet as any other.
