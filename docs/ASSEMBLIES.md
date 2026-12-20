# Assemblies

What an assembly is in primlib, what it holds, how each copy of one is placed, and what it costs.
The words follow [GLOSSARY.md](GLOSSARY.md) and [PRIMITIVES.md](PRIMITIVES.md); the file format is
in [NODES.md](NODES.md).

## Definition

> An **assembly** is a 3D object made of **parts placed, not merged**: each part is a primitive or
> another assembly, built on its own and positioned in the assembly's **local coordinate system**.
> Like a primitive it is defined by a set of parameters, each with a default, with checks that say
> which values are valid. Its parameters size its parts (through their values) and position them
> (through their placements), and may decide which parts there are and how many. It holds no
> geometry of its own: follow any assembly down and every branch ends in primitives.

The library's assemblies are `hybrid_case`, `hybrid_case_top`, `hybrid_case_bottom`, `hinged_lid`,
`support_pair`, `edge_run`, `edge_fill`, `hinge_run` and `rail_run`. Earlier versions called those
whose parts vary with their values **recipes**; they are assemblies.

### Assembly and primitive

| | Primitive | Assembly |
|---|---|---|
| Made of | Operations, into solids | Parts (primitives and assemblies), placed |
| Contents merged | Yes: one build; union, difference and intersection between anything in it | Never: each part is built on its own and keeps its own solids |
| Built | In one go, once for each set of values | Laid out: each part's values and place worked out, then each primitive at the bottom built (once for each set of values) |
| Pieces | Named pieces from its operations | The pieces of all its parts, named by path (`case/bottom/edge_1S`) |
| Motion | Values only | Its parts move: a value can turn a lid on its hinge |
| Has a position | No: its local coordinate system | No: its local coordinate system |

From the outside they are used the same way: both have parameters, checks and a local coordinate
system, and both are placed with the same properties ([Placing an assembly](#placing-an-assembly)).
Something that uses a part doesn't need to know which it is.

## The assembly itself

What an assembly is wherever it is used: its definition.

| Property | What it holds |
|---|---|
| **Name** (key) | Its name in the library (`hybrid_case`), its file, or, inline, its `key`. |
| **Title** | What it's called on screen. |
| **Description** | What it is and how to use it. |
| **Parameters** | As a primitive's ([PRIMITIVES.md](PRIMITIVES.md#parameters)): each a name, a default, a note, a group and whether it is first order. |
| **Derived values** | Names worked out from the parameters, and from its parts' own names (`rail_end.depth`: part `rail_end`'s `depth` at its values). |
| **Checks** | Expressions that must be over 0, each with a message. An assembly whose checks fail places nothing, and says why. |
| **Parts** | What it uses: each a primitive or an assembly, by library key or file, under a name of its own. |
| **Placements** | Where each part goes, and how many: [Placing an assembly](#placing-an-assembly), [Groups](#groups), [Structure that depends on values](#structure-that-depends-on-values). |
| **Named points** | Points and directions on it that others can be placed against: [Named points](#named-points). |
| **Motion** | Tracks: its parameters over time ([NODES.md](NODES.md#motion)). |

**Its parameters reach its parts two ways:**
- **Through values.** A part's values are expressions over the assembly's names: the case's
  `length` sets its edges' lengths. Changing one rebuilds the primitives whose values changed.
- **Through placements.** A part's position, rotation and the rest are expressions over the same
  names: the case's `open_angle` turns the lid. Changing one builds nothing.

## Placing an assembly

How one copy of an assembly is placed, set by whatever holds it: another assembly or a document.
The same assembly placed twice is two copies with their own properties, sharing one definition.

The same properties place a primitive.

| Property | What it does | Status |
|---|---|---|
| **Name** | This copy's name (`Left box`): the first part of every piece's path in it. | done (`name`) |
| **Values** | Its parameters for this copy, as expressions over the holder's names. Those not given keep their defaults. | done (a part's `values`) |
| **Position** | Where its origin goes in the holder's coordinate system: x, y, z. | done (`at`) |
| **Rotation** | Turns about axes, in order, each an axis and an angle. | done (`turn`) |
| **Pivot** | The point the rotation turns about; the origin if none. | done (`pivot`) |
| **Scale** | A factor along each of its own axes. Stretches the geometry and ignores the parameters: [Scale](#scale). | done (`scale`) |
| **Mirror** | Reflected across the plane through its origin normal to an axis: a left-hand copy of a right-hand assembly. | done (a part's `mirror`) |
| **Colour override** | Every piece in it drawn in one colour, over the pieces' own. | done (a part's `colour`) |
| **Opacity** | 0 (invisible) to 1 (solid, the default): see-through, to look inside a closed box. For viewing only: it doesn't change what is exported or printed. | done (`opacity`) |
| **Visible / hidden** | Hidden: laid out and checked, but neither drawn nor exported. | done (`hidden`) |
| **On / off** | Present only while an expression is over 0: a rail switched off places nothing. | done (`when`) |
| **Repeat** | Placed a number of times, with an index (`i`) that its position, values and the rest can use. | done (`repeat`) |
| **Print** | Its primitives go on the print list. | done (a part's `print`) |
| **Pieces** | Of a primitive, only the pieces named: a hinge's `side_a`. | done (a part's `pieces`) |

A point `p` of the copy goes to `R (S p − pivot) + pivot + at` in the holder: scaled along its own
axes, turned about the pivot, then moved. Every number may be an expression, so a placement can
follow a parameter or be animated.

**Colour, opacity, print and hidden come down** to everything inside the copy. A part's own setting
wins over what comes down from above, so a red part inside a copy given a blue override is red.
Opacity multiplies: a copy at 0.5 holding a part at 0.5 shows that part at 0.25.

**Where these are stored today.** In the file, some belong to the part (what it uses: `values`,
`mirror`, `colour`, `pieces`, `print`) and the rest to the child that places it (`at`, `turn`,
`pivot`, `scale`, `repeat`, `when`, `hidden`). A part placed twice shares its part's properties.
[NODES.md](NODES.md#parts) has the detail.

### Scale

Scale stretches a copy's geometry; it doesn't change its parameters. A bike box scaled by 1.2 has
7.8 mm plywood and screw holes 1.2 times the size, where `length` changed keeps the 6.5 mm panels
and the screws and lengthens only what should be longer. Scale suits stand-ins and mock-ups; for a
part to be made, change its parameters.

A scaled copy still shares its build with unscaled copies at the same values: scale is placement,
worked out per copy.

## Filed and inline assemblies

An assembly is written down one of two ways. Both are the same thing once read: the same
parameters, checks, parts and placements, laid out and built the same way.

| | Filed | Inline |
|---|---|---|
| Where it is written | Its own file (`ice_cream.pcad`), or the library by key | Inside the assembly or document that uses it, as the part's `"node"` |
| Used by | Any assembly or document, by path or key | Only the file it is written in |
| A change to it | Reaches every file that uses it | Reaches only that file |
| Parameters, checks | Yes | Yes |
| Values for this use | The part's `values` | The part's `values` |

A part that uses a filed assembly holds a reference; one that uses an inline assembly holds the
assembly itself:

```json
{"name": "plain", "node": "ice_cream.pcad", "values": {"scoops": "1"}}

{"name": "plain", "values": {"scoops": "1"}, "node": {
  "key": "ice_cream",
  "params": [{"name": "cone_h", "default": "110"}, {"name": "scoop_d", "default": "55"},
             {"name": "scoops", "default": "2"}],
  "parts": [ ... ], "children": [ ... ]
}}
```

Use an inline assembly for an arrangement that belongs to one document and is still worth giving
parameters; file it when a second document wants it. An inline assembly is read at the version of
the file that holds it ([NODES.md](NODES.md#versions)).

An inline assembly is used once. To use it again, at other values or in another document, file it
(primcad's **File it**, `M`); primcad's **Embed it** (`L`) turns a filed assembly back into an
inline copy. In primcad every arrangement is an inline assembly: what was a group is written as
one, with the document's names it reads passed to it.

## Groups

A **group** is an arrangement of children inside an assembly, placed together, with no parameters
of its own. It has a name and every placing property above; whatever is in it is placed in its
coordinate system. Groups nest.

- A group doesn't add to the names of what is in it: a part `pin` in group `Lid` is `pin`.
- A group is not a part: it can't be used anywhere else. To use an arrangement elsewhere, make it an
  assembly: primcad's **File it** (`M`) writes a group to a `.pcad` as an assembly, taking the
  holder's parameters it reads as its own. (primcad itself saves each group as an inline assembly,
  the names it reads passed by name; older documents' groups are read as above.)

## Structure that depends on values

An assembly's parameters may decide which parts there are and how many:

| | What it does | Example |
|---|---|---|
| **Repeat** | A placement repeated by a count, with an index | A row of pins along a lid |
| **On / off** | A placement present while an expression is over 0 | The case's rail, `rail_on` |
| **Row** | A piece for each letter of a text key, end to end along an axis, each letter a part and its length | An edge run by its key (`'SMLF`): small, medium, large and fill pieces |

**Only what is placed counts.** A part that is switched off, or a row's letter that its key hasn't
got, is neither checked nor built.

## Named points

**Not yet made.** A named point is a point with a direction, defined on an assembly (or a
primitive) as expressions over its names: `hinge_axis`, `top_centre`, `rack_mount`. It exists so
that parts can be placed against each other instead of by worked-out coordinates.

| Property | What it holds |
|---|---|
| **Name** | `hinge_axis` |
| **Position** | x, y, z in its local coordinate system, as expressions |
| **Direction** | Optional: a direction from it (an axis, a face's normal), as expressions |
| **Note** | What it marks |

**Using them:**
- **In expressions.** A holder reads a part's point as names: `case.hinge_axis.x`,
  `case.hinge_axis.y`, `case.hinge_axis.z`, at the part's values, in the part's coordinate system.
- **To place.** A placement may name a point of its own and a point to put it on: "the kit's
  `base_centre` on the box's `floor_centre`", the copy then moved, and turned if both have
  directions, to bring them together.
- **They follow the parameters.** A longer box moves its `floor_centre`; whatever is placed on it
  follows.

A point is defined once with the part, so every user of the part places against the same points,
and a change to the part's design moves them for everyone.

## Documents

A **document** (`.pcad`) is an assembly opened and edited in primcad. It holds:
- its parts and their placements, groups included;
- parameters of its own, which any placement or value in it can use (`box_length`);
- motion: the tracks primcad plays. The document holds the clock: when a part with tracks of its
  own is placed in a document, only the document's tracks play.

Any assembly file opens as a document, and any document can be used as a part.

## What it costs

An assembly is laid out, not built:

1. Each placement is worked out from its holder's values: which parts, how many, where, at what
   values. This is arithmetic.
2. Each primitive at the bottom is built once for each set of values, shared by every copy
   ([PRIMITIVES.md](PRIMITIVES.md#same-values-same-object-what-it-costs)).

| What changes | What is built |
|---|---|
| A placement (position, rotation, scale, mirror, a lid's angle) | Nothing |
| A colour, opacity, hidden | Nothing |
| A value that resizes parts | Each primitive whose values changed, once |
| A value that adds or removes parts (a count, a key, on / off) | Only primitives at values not built before |

The hybrid case places 64 primitives with 19 builds, from 9 different primitives; opening its lid
builds nothing.

## Files

An assembly is stored as a node with parts and children ([NODES.md](NODES.md)). By the proposed
rule ([PRIMITIVES.md](PRIMITIVES.md#one-primitive-per-prim-file)) its file is a `.pcad`, and a
`.prim` holds one primitive.
