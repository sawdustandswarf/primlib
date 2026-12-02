<!-- Generated from topeak_rail_spec.html by `primlib markdown`: edit the generator, not this file. -->

# Topeak rail

Specification of `topeak_rail` and `topeak_rail_housing` · [rail page](topeak_rail.md) · [housing page](topeak_rail_housing.md) · [all primitives](../../index.md)

**The width is 61.40, what the print should measure.** A PETG piece modelled at 61.6 printed at 61.4 and fits a real rack, a whisker tight, so the rail's default `printer_width_offset` is 0.20. Sizes and drawings on this page are the design size, offset 0, unless a row says otherwise. Eight **fixed parameters** define the shape, and the rail has no tolerance. All sizes are in mm.

## 1. Parameters

### Fixed parameters

|  | name | value | what it is |
| --- | --- | ---: | --- |
| 1 | `width` | 61.40 | Outside width: between vertical tangents to the tip radii, what calipers read on the print |
| 2 | `angle` | 60° | Slope of the sides, flank to the tip face |
| 3 | `depth` | 6.35 | Depth of the tongue, root to tip: 1/4", set by the rack |
| 4 | `tip_radius` | 0.70 | The two tip corners |
| 5 | `root_radius` | 1.00 | The two root corners |
| 6 | `groove_width` | 19.95 | The centre groove, at the tip face |
| 7 | `groove_depth` | 1.20 | The centre groove, up from the tip face |
| 8 | `groove_angle` | 45° | Slope of the groove's sides to the tip face |

### Variable parameters of the rail

| name | default | what it does |
| --- | ---: | --- |
| `length` | 20.00 | Rail length, along x |
| `base_depth` | 2.00 | Depth of the support on the root. Must be more than 0: the root radius needs it |
| `base_width` | -1.00 | Width of the support. -1: as wide as the root including its radius, 58.56 |
| `end_taper` | 0.00 | Option: lead-ins at both ends. 0: none. See section 6 |
| `printer_width_offset` | 0.20 | Added to the width in the model: see section 7 |

`primlib.make("topeak_rail", doc, name, length=20, base_depth=2, base_width=-1) # and optionally end_taper=0, printer_width_offset=0.2`

The sheet shows these thirteen values and nothing else.

### Variable parameters of the matching part

| name | default | what it does |
| --- | ---: | --- |
| `clearance` | 0.30 | The gap between the printed rail and housing, normal to every face, per side |
| `length` | 20.00 | Along x |
| `block_width` | 80.00 | The block, across |
| `block_depth` | 10.00 | The block, down from the mating face |
| `end_taper` | 0.00 | Option: lead-ins at both ends of the slot. 0: none. See section 6 |
| `printer_width_offset` | 0.00 | Added to the slot's width in the model; the housing's own value |

`base_width` -1 means the full root radius, as on `rail15`, so the top is 58.56 wide.

## 2. The rail

![the rail, dimensioned](figures/topeak_rail_spec-1.svg)

*The rail at its defaults, section across its length, tip down as modelled, true scale. Blue is a slice of the real part. Red dashes are the flanks carried to the sharp corners. Red dots are the two points the width is measured between, 0.70 above the tip face, where the tangent to the radius is vertical.*

![the centre groove](figures/topeak_rail_spec-2.svg)

*Detail of the centre groove. It is sized so the rack's centre step clears: the step measures 19.05 at its foot and 1 to 1.3 high.*

![detail at the root](figures/topeak_rail_spec-3.svg)

*Detail at the root, base\_width -1. The radius turns the full 120° from the flank to the support's underside, and ends exactly at the support's edge, so half the support, 29.278, is one radius more than half the neck, 28.278.*

## 3. Why the width is exactly 61.40

A radius tangent to the tip face and the flank has its centre `t` in from the sharp corner, along the tip face, set by half the 60° angle. Its vertical tangent is one radius outside its centre. So half the width is the sharp corner, less `t`, plus the radius. The primitive turns that round to get the sharp corner from the width:

`t = tip_radius / tan(angle / 2) = 0.7 / tan 30° = 1.212436 tip_hw = width / 2 + t - tip_radius = 30.70 + 1.212436 - 0.7 = 31.212436 check, worked back from the sharp corner: 2 x (tip_hw - t + tip_radius) = 2 x (31.212436 - 1.212436 + 0.7) = 61.400000`

Substituting, `t` and `tip_radius` cancel, leaving `width`. Neither `depth`, the root nor the groove enters it. The primitive refuses to build if the check differs from the width by a millionth of a mm.

## 4. The support, drawn

![base\_width 80](figures/topeak_rail_spec-4.svg)

***base\_width 80.** The root radii run into the support's underside, as at the default, and the support carries on past them. It must be wider than the root including its radius.*

## 5. The clearance and the matching part

`clearance` (default 0.30) is the gap between the printed parts. It's normal to every face and per side, so a width across the slot grows by twice it. The slot is the rail grown by it and the guide is the groove shrunk by it. The tip's radius keeps its centre and grows to 0.70 + clearance. The mouth's lip keeps the root radius's centre, with radius 1.00 - clearance.

**A real rack isn't made to these numbers.** This housing is the printed mate, for testing and for parts of our own. The rail's fit on a real rack is found by trying it: see section 8.

![the clearance around the rail](figures/topeak_rail_spec-5.svg)

*The clearance. The rail (blue, with base\_width 80 so the face gap shows) and, in orange, the housing, whose slot is the rail grown 0.30 normal to every face, at true scale. The next three drawings zoom in.*

![detail at the tip](figures/topeak_rail_spec-6.svg)

*Detail at the tip corner. The rail's radius and the slot's floor radius share a centre: 0.70 and 1.00. The gap is 0.30 right round the corner.*

![detail at the mouth](figures/topeak_rail_spec-7.svg)

*Detail at the root and the mouth. The lip's radius is root\_radius - clearance, 0.70, concentric with the rail's root radius, so the gap there is still 0.30.*

![the guide in the groove](figures/topeak_rail_spec-8.svg)

*The housing's centre guide (orange) in the rail's groove (blue). The guide is the groove shrunk 0.30 normal to its faces: 19.70 at its foot and 1.20 high, with the floor 0.30 below the tip face.*

### The matching part

![the housing, dimensioned](figures/topeak_rail_spec-9.svg)

*The matching part: the housing at clearance 0.30, section across its length, its mating face up, as modelled. Blue is a slice of the real part; the widths marked mouth and slot are the empty space.*

### The two parts together

![rail (defaults)](figures/topeak_rail_spec-10.svg)

*The default rail in the housing. The support, 58.56 wide, is wider than the mouth, 57.16, and stands 0.30 above the mating face.*

![rail (base\_width 80)](figures/topeak_rail_spec-11.svg)

*The rail with base\_width 80 (blue) in the housing (orange), built at the same origin and sliced from the real solids.*

### The slot at other clearances

| clearance | slot, widest | mouth, narrowest | lip radius | guide foot |
| ---: | ---: | ---: | ---: | ---: |
| 0.20 | 61.80 | 56.96 | 0.80 | 19.78 |
| 0.30 | 62.00 | 57.16 | 0.70 | 19.70 |
| 0.40 | 62.20 | 57.36 | 0.60 | 19.62 |
| 0.50 | 62.40 | 57.56 | 0.50 | 19.54 |

## 6. Tapered ends

`end_taper` is an option on both parts, off by default: lead-ins, so the rail finds its way in rather than catching on the end. It's the same size on both ends of a part. Over the last `end_taper` of the length, the tongue shrinks by `end_taper` normal to its faces, its groove opening by the same, and the housing's slot grows by it, its guide shrinking. The change is the same as the distance along x, so the lead-in is at 45°.

The rail's support doesn't change, nor does the housing's mating face. Between the lead-ins, both parts have exactly the profile shown above, so the width and the mouth are measured there. At the very end the rail's tip radius is 0.70 - `end_taper` and the slot's floor radius is 0.70 + clearance + `end_taper`, each concentric with the full radius, and the root radius and the lip stay as they are. So `end_taper` must be less than 0.70.

![the taper along the rail](figures/topeak_rail_spec-12.svg)

*A slice along the rail through its tip face, 15 off the centre line, at one end, end\_taper 0.5. The rail carries on to the right. Its tip face comes in at 45° to the full depth; the flanks and the groove do the same, shown next.*

![the rail's end profile](figures/topeak_rail_spec-13.svg)

*The right half of the rail's profile at its very end (orange) over its full profile (blue), end\_taper 0.5. Every face of the tongue comes in 0.50, normal to itself, and the groove opens by the same. The support stays.*

![the slot's end profile](figures/topeak_rail_spec-14.svg)

*The right half of the housing at its very end (orange), and in blue the outline of the slot between the lead-ins, clearance 0.30, end\_taper 0.5. Each face of the slot is 0.50 further out at the end, and the guide 0.50 smaller, so the opening meets the rail with room to spare.*

| at the very end, end\_taper 0.5 | rail | slot, clearance 0.30 |
| --- | ---: | ---: |
| Width | 60.40, measured | 63.00, at its widest |
| Depth of the profile | 5.85 | 6.85 |
| Tip or floor radius | 0.20 | 1.50 |

## 7. The printer width offset

This keeps the printer out of the fit. `clearance` is only ever the gap between the printed parts; whatever the printer does to a part's width is corrected separately, on that part. Every size in this document is the design size, what the print should measure.

`width in the model = design width + printer_width_offset`

Half goes to each side, across y only: the flanks move sideways, unchanged, so the depth, the angle and the radii stay exact. The groove and the guide stay at their design size and the flat tip face and floor take up the difference. Each part has its own value, and the block's outside doesn't change.

`rail: printer_width_offset = 61.40 - (width measured at 0) housing: printer_width_offset = (design mouth, section 5) - (mouth measured at 0) this rail, PETG, standing on end: at model 61.60, measured 61.40 -> 0.20 under, so offset 0.20 model = 61.40 + 0.20 = 61.60, should print 61.40`

The rail's default offset is that 0.20. The housing's default stays 0: no slot has been printed and measured yet. For another printer or filament, print the rail at offset 0 and use the formula above.

A negative offset is allowed. If the two offsets differ, the two models won't show the printed gap, and may even overlap as models. That's expected: it's the printed parts that have the clearance.

## 8. Where the width came from, and measuring a print

`topeak_rail_print_test.stl` in the `claude` project has seven pieces at model widths 60.4 to 62.2 in 0.3 steps. In PETG, standing on end, the one modelled at **61.6** fitted a real rack best, a whisker tight, and measured **61.4**. That print is the design width. The working below ties it back to the rack by the 1 : √3 : 2 triangle: a caliper reading at a rounded corner of radius r is 0.732 r per side from the sharp corner, and the flank runs 6.35 / √3 = 3.666 per side over the depth.

`rack, sharp mouth = mouth reading - 2 x 0.732 x mouth radius rack, sharp floor = sharp mouth + 2 x 3.666 rack, widest = sharp floor - 2 x 0.732 x floor radius with the mean mouth reading 57.19, and one radius r at the mouth and floor: rack, widest = 57.19 + 7.33 - 2.93 r a rack of about 61.5, just over the print, gives r = 1.03`

That radius is plausible, but it's a consistency check, not a measurement of the rack.

| part | measure | design | how |
| --- | --- | --- | --- |
| Rail | **Width** | **61.40** | Calipers across the tip radii, 0.70 up from the tip face, away from any lead-ins |
| Rail | Neck | 56.56 | Inside the root radii, 1.00 below the support |
| Rail | Support width | 58.56 | Across the support's sides, at base\_width -1 |
| Rail | Groove | 19.95 | Across the groove at the tip face |
| Rail | Depth plus base\_depth | 8.35 | Tip face to the support's top |

### Against a real rack

A real rack isn't modelled here; the test is the slide. A modelled rack at the mouth widths measured on real rails (56.8, 57.2, 58.4), checked on 2026-11-05 before that model was removed, gave no overlap and 0.150 clearance at each. The measured step is checked in section 9.

## 9. Verification

Each row compares the working above with a measurement of the actual solid, made when this page was generated. The script stops rather than write the page if any differ by more than 0.0005.

| what | design | on the solid | how |
| --- | ---: | ---: | --- |
| Width, offset 0 | 61.400 | 61.4000 | bounding box of the solid |
| Model width at the default offset | 61.600 | 61.6000 | 61.40 + 0.20; bounding box of the solid |
| Default offset on the sheet | 0.200 | 0.2000 | RailDefault\_printer\_width\_offset |
| Width, base\_width 80 | 61.400 | 61.4000 | level slice, 0.70 above the tip |
| Fixed on the sheet: width | 61.400 | 61.4000 | Rail\_width |
| Fixed on the sheet: angle | 60.000 | 60.0000 | Rail\_angle |
| Fixed on the sheet: depth | 6.350 | 6.3500 | Rail\_depth |
| Fixed on the sheet: tip\_radius | 0.700 | 0.7000 | Rail\_tip\_radius |
| Fixed on the sheet: root\_radius | 1.000 | 1.0000 | Rail\_root\_radius |
| Fixed on the sheet: groove\_width | 19.950 | 19.9500 | Rail\_groove\_width |
| Fixed on the sheet: groove\_depth | 1.200 | 1.2000 | Rail\_groove\_depth |
| Fixed on the sheet: groove\_angle | 45.000 | 45.0000 | Rail\_groove\_angle |
| Angle on the solid | 60.000 | 60.0000 | from the flank's end points |
| Tip radius on the solid | 0.700 | 0.7000 | smallest arc in the slice |
| Root radius on the solid | 1.000 | 1.0000 | largest arc in the slice |
| Root radius, arc length on the solid | 2.094 | 2.0944 | the full 120° turn, 1.00 x 120° in radians |
| Root radius, arc length, base\_width 80 | 2.094 | 2.0944 | the same |
| Support width, defaults | 58.557 | 58.5566 | level slice through the support |
| Neck, defaults | 56.557 | 56.5566 | level slice at the root radii's vertical tangent |
| Depth plus base\_depth | 8.350 | 8.3500 | bounding box |
| Groove width at the tip face | 19.950 | 19.9500 | its two corners in the section |
| Groove width at its top | 17.550 | 17.5500 | its two corners in the section |
| Groove depth | 1.200 | 1.2000 | on the centre line |
| Slot widest, clearance 0.30 | 62.000 | 62.0000 | width + 2 x 0.30; level slice at the floor radii's vertical tangent |
| Mouth, narrowest, clearance 0.30 | 57.157 | 57.1566 | level slice at the lip radii's vertical tangent |
| Guide at its foot, clearance 0.30 | 19.701 | 19.7015 | its two corners in the section |
| Guide at its top, clearance 0.30 | 17.301 | 17.3015 | its two corners in the section |
| Guide height, clearance 0.30 | 1.200 | 1.2000 | on the centre line |
| Gap, clearance 0.20, base\_width 80 | 0.200 | 0.2000 | closest points; overlap 0.000 mm³ |
| Gap, clearance 0.20, base\_width -1 | 0.200 | 0.2000 | closest points on the solids |
| Gap, clearance 0.30, base\_width 80 | 0.300 | 0.3000 | closest points; overlap 0.000 mm³ |
| Gap, clearance 0.30, base\_width -1 | 0.300 | 0.3000 | closest points on the solids |
| Gap, clearance 0.40, base\_width 80 | 0.400 | 0.4000 | closest points; overlap 0.000 mm³ |
| Gap, clearance 0.40, base\_width -1 | 0.400 | 0.4000 | closest points on the solids |
| Gap, clearance 0.50, base\_width 80 | 0.500 | 0.5000 | closest points; overlap 0.000 mm³ |
| Gap, clearance 0.50, base\_width -1 | 0.500 | 0.5000 | closest points on the solids |
| end\_taper 0.5: rail's width between the lead-ins | 61.400 | 61.4000 | bounding box of the solid |
| end\_taper 0.5: rail's width at the very end | 60.400 | 60.3998 | end face, the tongue |
| end\_taper 0.5: rail's depth at the very end | 7.850 | 7.8500 | end face, tip to support top |
| end\_taper 0.5: tip radius at the very end | 0.200 | 0.2000 | smallest arc on the end face |
| end\_taper 0.5: root radius at the very end | 1.000 | 1.0000 | largest arc on the end face |
| end\_taper 0.5: groove at the very end | 20.364 | 20.3642 | end face, at the tip; each side opens 0.5 normal to it |
| end\_taper 0.5: support width, unchanged | 58.557 | 58.5566 | level slice through the support |
| end\_taper 0.5: gap in the housing | 0.300 | 0.3000 | closest points on the solids |
| end\_taper 0.5: gap, base\_width 80 | 0.300 | 0.3000 | closest points on the solids |
| end\_taper 0.5: slot widest between the lead-ins | 62.000 | 61.9999 | section halfway along |
| end\_taper 0.5: slot widest at the very end | 63.000 | 62.9997 | end face |
| end\_taper 0.5: mating face, unchanged | -0.300 | -0.3000 | end face, top |
| Slide, rail into housing: worst overlap | 0.000 | 0.0000 | 20 positions along x, from clear of one end to clear of the other, mm³ |
| Offset 0.8: rail's width in the model | 62.200 | 62.2000 | width + 0.8; bounding box |
| Offset 0.8: groove, unchanged | 19.950 | 19.9500 | its two corners in the section |
| Offset 0.8: depth plus base\_depth, unchanged | 8.350 | 8.3500 | bounding box |
| Offset 0.8: angle, unchanged | 60.000 | 60.0000 | from the flank's end points |
| Offset 0.8 on both parts: gap, unchanged | 0.300 | 0.3000 | closest points on the solids |
| Housing offset -0.3: slot widest | 61.700 | 61.7000 | level slice |
| Housing offset -0.3: guide, unchanged | 19.701 | 19.7015 | its two corners in the section |
| Housing offset -0.3: block width, unchanged | 80.000 | 80.0000 | bounding box |
| Against the measured step, 19.05 x 1.0: overlap | 0.000 | 0.0000 | closest 0.350 |
| Against the measured step, 19.05 x 1.3: overlap | 0.000 | 0.0000 | closest 0.050 |
