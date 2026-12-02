<!-- Generated from rail15_spec.html by `primlib markdown`: edit the generator, not this file. -->

# 15 mm rail

Specification of `rail15` and `rail15_housing` · [rail page](rail15.md) · [housing page](rail15_housing.md) · [all primitives](../../index.md)

Four **fixed parameters** define the shape. The rail has no tolerance, and its width is **15.00** whatever the variable parameters are. All sizes are in mm.

## 1. Parameters

### Fixed parameters

|  | name | value | what it is |
| --- | --- | ---: | --- |
| 1 | `width` | 15.00 | Outside width: between vertical tangents to the tip radii, what calipers read |
| 2 | `angle` | 60° | Slope of the sides, flank to the tip face |
| 3 | `tip_radius` | 1.00 | The two tip corners |
| 4 | `root_radius` | 0.20 | The two root corners |

### Variable parameters of the rail

| name | default | what it does |
| --- | ---: | --- |
| `length` | 20.00 | Rail length, along x |
| `depth` | 4.00 | Depth of the tapered part, root to tip |
| `base_depth` | 1.00 | Depth of the support on the root. Must be more than 0: the root radius needs it |
| `base_width` | -1.00 | Width of the support. -1: as wide as the root including its radius, 12.54 at depth 4 |
| `end_taper` | 0.00 | Option: lead-ins at both ends. 0: none. See section 6 |
| `printer_width_offset` | 0.00 | Added to the width in the model: see section 7 |

`primlib.make("rail15", doc, name, length=20, depth=4, base_depth=1, base_width=-1) # and optionally end_taper=0, printer_width_offset=0`

The sheet shows these ten values and nothing else.

### Variable parameters of the matching part

| name | default | what it does |
| --- | ---: | --- |
| `clearance` | 0.20 | The gap between the printed rail and housing, normal to every face, per side |
| `length` | 20.00 | Along x |
| `depth` | 4.00 | Depth of the slot; must match the rail |
| `block_width` | 25.00 | The block, across |
| `block_depth` | 6.00 | The block, down from the mating face |
| `end_taper` | 0.00 | Option: lead-ins at both ends of the slot. 0: none. See section 6 |
| `printer_width_offset` | 0.00 | Added to the slot's width in the model; the housing's own value |

## 2. The rail

![the rail, dimensioned](figures/rail15_spec-1.svg)

*The rail at its defaults, section across its length, tip down as modelled, true scale. Blue is a slice of the real part. Red dashes are the sharp corners the tip radii cut off. Red dots are the two points the width is measured between, 1.00 above the tip face, where the tangent to the radius is vertical. Crosses are the radii's centres.*

![detail at the root](figures/rail15_spec-2.svg)

*Detail at the root, base\_width -1, 300 px/mm. The radius turns the full 120° from the flank to the support's underside, and ends exactly at the support's edge, so half the support, 6.269, is one radius more than half the neck, 6.069.*

## 3. Why the width is exactly 15.00

A radius tangent to the tip face and the flank has its centre `t` in from the sharp corner, along the tip face, set by half the 60° angle. Its vertical tangent is one radius outside its centre. So half the width is the sharp corner, less `t`, plus the radius. The primitive turns that round to get the sharp corner from 15:

`t = tip_radius / tan(angle / 2) = 1 / tan 30° = 1.732051 tip_hw = width / 2 + t - tip_radius = 7.5 + 1.732051 - 1 = 8.232051 check, worked back from the sharp corner: 2 x (tip_hw - t + tip_radius) = 2 x (8.232051 - 1.732051 + 1) = 15.000000`

Substituting, `t` and `tip_radius` cancel, leaving `width`. So it's exactly 15, and neither `depth` nor the root enters it. The primitive refuses to build if the check differs from 15 by a millionth of a mm, and the print test script measures the finished solid and stops if it isn't 15.000000.

## 4. The variable parameters, drawn

![a variant](figures/rail15_spec-3.svg)

***base\_width 25.** The root radii run into the support's underside, as at the default, and the support carries on past them. It must be wider than the root including its radius.*

![a variant](figures/rail15_spec-4.svg)

***depth 2.5.** The width stays 15.00; the root gets wider.*

![a variant](figures/rail15_spec-5.svg)

***depth 6.** The width stays 15.00; the root gets narrower.*

## 5. The clearance and the matching part

`clearance` (default 0.20) is the gap between the printed parts. It's normal to every face and per side, so a width across the slot grows by twice it. The slot is the rail grown by it. The tip's radius keeps its centre and grows to 1 + clearance. The mouth's lip keeps the root radius's centre, with radius 0.20 - clearance. That can't go below 0, so from 0.20 up the lip is a sharp corner.

![the clearance around the rail](figures/rail15_spec-6.svg)

*The clearance. The rail (blue, with base\_width 25 so the face gap shows) and, in orange, the rail grown 0.20 normal to every face, which is the slot, at true scale.*

![detail at the tip](figures/rail15_spec-7.svg)

*Detail at the tip corner, 200 px/mm. The rail's radius and the slot's floor radius share a centre: 1.00 and 1.20. The gap is 0.20 right round the corner.*

![detail at the mouth](figures/rail15_spec-8.svg)

*Detail at the root and the mouth, 260 px/mm. The lip's radius would be root\_radius - clearance, which is 0 at 0.20: a sharp corner, exactly at the centre of the rail's root radius. The gap there is still 0.20.*

### The matching part

![the housing, dimensioned](figures/rail15_spec-9.svg)

*The matching part: the housing at clearance 0.20, section across its length, its mating face up, as modelled. Blue is a slice of the real part; the widths shown are the slot's, the empty space. Red dashes are the floor's sharp corners.*

### The two parts together

![the pair mated, defaults](figures/rail15_spec-10.svg)

*The default rail in the housing. At clearance 0.20 the support and the mouth are the same width, 12.54, and 0.20 apart: the support doesn't enter the mouth. The gaps are measured on the solids in section 9.*

![the pair mated, wide support](figures/rail15_spec-11.svg)

*The rail with base\_width 25 (blue) in the housing (orange), built at the same origin and sliced from the real solids.*

### The slot at other clearances, depth 4

| clearance | slot, widest | mouth, narrowest | lip radius |
| ---: | ---: | ---: | ---: |
| 0.10 | 15.20 | 12.34 | 0.10 |
| 0.20 | 15.40 | 12.54 | sharp |
| 0.30 | 15.60 | 12.88 | sharp |
| 0.40 | 15.80 | 13.23 | sharp |
| 0.50 | 16.00 | 13.58 | sharp |

## 6. Tapered ends

`end_taper` is an option on both parts, off by default: lead-ins, so the rail finds its way into the slot rather than catching on the end of it. It's the same size on both ends of a part. Over the last `end_taper` of the length, the rail's tapered part shrinks by `end_taper` normal to its faces, and the slot grows by it. The change is the same as the distance along x, so the lead-in is at 45°. The print test uses 0.5.

The rail's support doesn't change, nor does the housing's mating face. Between the lead-ins, both parts have exactly the profile shown above, so the width and the mouth are measured there. At the very end the rail's tip radius is 1 - `end_taper` and the slot's floor radius is 1 + clearance + `end_taper`, each concentric with the full radius, and the root radius and the lip stay as they are. So `end_taper` must be less than 1.

![the taper along the rail](figures/rail15_spec-12.svg)

*A slice along the rail's centre line at one end, end\_taper 0.5. The rail carries on to the right. Its tip face comes in at 45° to the full depth; the flanks do the same, shown next.*

![the rail's end profile](figures/rail15_spec-13.svg)

*The rail's profile at its very end (orange) over its full profile (blue), end\_taper 0.5. Every face of the tapered part comes in 0.50, normal to itself.*

![the slot's end profile](figures/rail15_spec-14.svg)

*The housing at its very end (orange), and in blue the outline of the slot between the lead-ins, clearance 0.20, end\_taper 0.5. Each face of the slot is 0.50 further out at the end, so the opening meets the rail with room to spare.*

| at the very end, end\_taper 0.5 | rail | slot, clearance 0.20 |
| --- | ---: | ---: |
| Width | 14.00, measured | 16.40, at its widest |
| Depth of the profile | 3.50 | 4.50 |
| Tip or floor radius | 0.50 | 1.70 |

## 7. The printer width offset

This keeps the printer out of the fit. `clearance` is only ever the gap between the printed parts; whatever the printer does to a part's width is corrected separately, on that part. Every size in this document is the design size, what the print should measure.

`width in the model = design width + printer_width_offset`

Half goes to each side, across y only: each half of the section moves sideways, unchanged, so the depth, the angle and the radii stay exact, and only the flat tip face and flat floor get wider. Each part has its own value, because a printer needn't move a slot's walls as it moves a rail's. The block's outside doesn't change.

`rail: printer_width_offset = 15.00 - (width measured at 0) housing: printer_width_offset = (design mouth, section 5) - (mouth measured at 0) examples, for illustration: rail measured 14.60 -> offset 0.40, model 15.40, should print 15.00 clearance 0.20, mouth measured 13.00 -> offset -0.46, model 12.08, should print 12.54`

A negative offset is allowed. If the two offsets differ, the two models won't show the printed gap, and may even overlap as models. That's expected: it's the printed parts that have the clearance.

## 8. Printing and measuring the test part

`rail15_print_test.stl` in the `claude` project: one rail (defaults, 30 long, no label) and five housings (25 x 6 x 15) at clearances 0.10, 0.20, 0.30, 0.40 and 0.50, each with its clearance in hundredths standing 0.4 proud of its mating face ("10" to "50"), all at offset 0 with end\_taper 0.5. None needs supports. The rail has no label because raised text on its tip face would jam against the slot floor. Positions are measured up from the bed.

| part | measure | design | how |
| --- | --- | --- | --- |
| Rail | **Width** | **15.00** | Calipers across the tip radii, 4.00 up, away from the lead-ins. Sets the rail's offset |
| Rail | Depth plus base\_depth | 5.00 | Bed to tip face |
| Rail | Support width | 12.54 | Across the support's sides, above the first layer |
| Each housing | **Mouth, narrowest** | **see section 5** | Inside jaws, at the mating face in the middle of the length (just below it at 0.10, whose lip is rounded), against the table for its clearance. Sets the housing's offset |
| Each housing | Block width | 25.00 | Across the block |
| Each housing | block\_depth | 6.00 | Bed to mating face, away from the raised label |
| Each housing | Fit | slides | Slide the rail through, from each end; note where it catches, and any rattle |

The slot's widest point can't be reached with calipers, so the slide is what tests it.

## 9. Verification

Each row compares the working above with a measurement of the actual solid, made when this page was generated. The script stops rather than write the page if any differ by more than 0.0005.

| what | design | on the solid | how |
| --- | ---: | ---: | --- |
| Width, defaults | 15.000 | 15.0000 | bounding box of the solid |
| Width, base\_width 25 | 15.000 | 15.0000 | level slice, 1.00 above the tip |
| Width, depth 6 | 15.000 | 15.0000 | bounding box of the solid |
| Width, depth 2.5 | 15.000 | 15.0000 | bounding box of the solid |
| Fixed on the sheet: width | 15.000 | 15.0000 | Rail\_width |
| Fixed on the sheet: angle | 60.000 | 60.0000 | Rail\_angle |
| Fixed on the sheet: tip\_radius | 1.000 | 1.0000 | Rail\_tip\_radius |
| Fixed on the sheet: root\_radius | 0.200 | 0.2000 | Rail\_root\_radius |
| Angle on the solid | 60.000 | 60.0000 | from the flank's end points |
| Root radius on the solid | 0.200 | 0.2000 | smallest arc in the slice |
| Root radius, arc length on the solid | 0.419 | 0.4189 | the full 120° turn, 0.20 x 120° in radians |
| Root radius, arc length, base\_width 25 | 0.419 | 0.4189 | the same |
| Support width, defaults | 12.538 | 12.5381 | level slice through the support |
| Neck, defaults | 12.138 | 12.1381 | level slice at the root radii's vertical tangent |
| Tip radius on the solid | 1.000 | 1.0000 | largest arc in the slice |
| Depth plus base\_depth, defaults | 5.000 | 5.0000 | bounding box |
| Depth plus base\_depth, depth 6 | 7.000 | 7.0000 | bounding box |
| Slot widest, clearance 0.20 | 15.400 | 15.4000 | 15 + 2 x 0.20; level slice at the floor radii's vertical tangent |
| Mouth, clearance 0.20 | 12.538 | 12.5382 | level slice just under the mating face |
| Slot depth, mouth to floor | 4.000 | 4.0000 | at the centre line |
| Gap, clearance 0.10, base\_width 25 | 0.100 | 0.1000 | closest points; overlap 0.000 mm³ |
| Gap, clearance 0.10, base\_width -1 | 0.100 | 0.1000 | closest points on the solids |
| Gap, clearance 0.20, base\_width 25 | 0.200 | 0.2000 | closest points; overlap 0.000 mm³ |
| Gap, clearance 0.20, base\_width -1 | 0.200 | 0.2000 | closest points on the solids |
| Gap, clearance 0.30, base\_width 25 | 0.300 | 0.3000 | closest points; overlap 0.000 mm³ |
| Gap, clearance 0.30, base\_width -1 | 0.300 | 0.3000 | closest points on the solids |
| Gap, clearance 0.40, base\_width 25 | 0.400 | 0.4000 | closest points; overlap 0.000 mm³ |
| Gap, clearance 0.40, base\_width -1 | 0.400 | 0.4000 | closest points on the solids |
| Gap, clearance 0.50, base\_width 25 | 0.500 | 0.5000 | closest points; overlap 0.000 mm³ |
| Gap, clearance 0.50, base\_width -1 | 0.500 | 0.5000 | closest points on the solids |
| end\_taper 0.5: rail's width between the lead-ins | 15.000 | 15.0000 | bounding box of the solid |
| end\_taper 0.5: rail's width at the very end | 14.000 | 13.9996 | end face, the tapered part |
| end\_taper 0.5: rail's depth at the very end | 4.500 | 4.5000 | end face, tip to support top: 3.5 + 1 |
| end\_taper 0.5: tip radius at the very end | 0.500 | 0.5000 | largest arc on the end face |
| end\_taper 0.5: root radius at the very end | 0.200 | 0.2000 | smallest arc on the end face |
| end\_taper 0.5: support width at the very end, unchanged | 12.538 | 12.5381 | level slice through the support |
| end\_taper 0.5: gap in the housing | 0.200 | 0.2000 | closest points on the solids |
| end\_taper 0.5: gap, clearance 0.10, lip rounded | 0.100 | 0.1000 | closest points on the solids |
| end\_taper 0.5: gap, base\_width 25 | 0.200 | 0.2000 | closest points on the solids |
| end\_taper 0.5: slot widest between the lead-ins | 15.400 | 15.4000 | level slice, along the length |
| end\_taper 0.5: slot widest at the very end | 16.400 | 16.3998 | end face |
| Slide, rail into housing: worst overlap | 0.000 | 0.0000 | 20 positions along x, from clear of one end to clear of the other, mm³ |
| Offset 0.8: rail's width in the model | 15.800 | 15.8000 | 15 + 0.8; bounding box |
| Offset 0.8: depth plus base\_depth, unchanged | 5.000 | 5.0000 | bounding box |
| Offset 0.8: angle, unchanged | 60.000 | 60.0000 | from the flank's end points |
| Offset 0.8 on both parts: gap, unchanged | 0.200 | 0.2000 | closest points on the solids |
| Housing offset -0.3: slot widest | 15.100 | 15.1000 | level slice |
| Housing offset -0.3: block width, unchanged | 25.000 | 25.0000 | bounding box |
