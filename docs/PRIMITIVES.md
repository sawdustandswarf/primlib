# Primitives

What a primitive is in primlib, how it is defined and built, and what it costs to use many of
them. The words follow [GLOSSARY.md](GLOSSARY.md); the file format is in [NODES.md](NODES.md).

## Definition

> A **primitive** is a 3D object that primlib recognises, defined by a set of parameters. Each
> parameter has a default, and checks say which values are valid and what to change when one
> fails. How it is built is defined either inside primlib (a **library primitive**, by key) or in
> a `.prim` file, as operations that may use other primitives. It is built around its own **local
> coordinate system** (a fixed origin and directions), into one or more named **pieces**. The same
> values always give the same object, so a primitive is built once for each set of values:
> identical copies share that one build, and only their placement is worked out per copy.

The library's index ([index.md](../index.md)) lists them, from the simple mathematical models
(`box`, `cylinder`, `cone`, `sphere`, `obround`) to designed parts (`hinge`, `plate`, `rail_end`,
`rotary_latch`). All are primitives in the same sense: a primitive can be as simple as a box or as
involved as a latch of five pieces.

### What a primitive is not

| | Primitive | Composite (recipe, assembly) | Document (`.pcad`) |
|---|---|---|---|
| Built | **In one go**, from operations | Each part built on its own, then **placed** | As a composite |
| Its contents merged | Yes: one build, booleans between anything in it | Never: parts sit side by side | Never |
| Has a position | No: its local coordinate system | No: its local coordinate system | It is the scene |
| Example | `pin`, `plate`, `mug_1.prim` | `edge_run`, `hybrid_case` | `popsbikebox_1.pcad` |

A composite also has parameters, checks and a local coordinate system, and is placed the same
way, but it holds no geometry of its own: follow any composite down and every branch ends in
primitives. A primitive is where geometry is made.

## Parameters

A primitive is defined by its parameters. Everything else in it, every size, count and angle, is
an expression over them ([EXPRESSIONS.md](EXPRESSIONS.md)).

| Part | What it holds |
|---|---|
| `params` | The values a user sets: each a `name`, a `default`, a `note` (units and meaning), a `group` (the heading it sits under) and `first_order` (one a user tailors the part with, shown first). |
| `fixed` | Values that define the shape and aren't for changing (`rail15`'s `width` 15, `angle` 60). Shown, not edited. |
| `derived` | Names worked out from the others: `half = length / 2`. Not set by a user. |
| `checks` | Expressions that must be over 0, each with a message that says what to change: `diam_end - diam` with "the end must be wider than the shaft". |

**Values** are numbers (a length in mm, an angle in degrees, a count, 1 / 0 for on / off) or text
(a key such as `"SFMF"`, a font, a line of text).

**Defaults.** Every parameter has one, so a primitive builds with no values given. A value given
replaces the default; anything not given keeps it.

**Checks.** A primitive whose checks fail at the values given is not built. The reader says which
checks failed, by their messages. In a composite or document, the parts placed beside it still
build: only it is refused.

## Where it is defined

A primitive's definition is its parameters plus the operations that build it. It lives in one of
two places:

| | Library primitive | Primitive in a `.prim` file |
|---|---|---|
| Defined in | primlib's code: Rust in `prim/src/primitives/`, the Python twin in `primlib/primitives/` | The file: its parameters and its operations, written out |
| Named by | Its **key**: `hinge`, `pin` | Its file: `parts/mug_1.prim` |
| Documented by | Its page, with drawings and its parameters | Its parameters' notes |
| Made by | Writing the code ([README](../README.md#adding-a-primitive)) | A script on `primlib.csg`, or `primlib export KEY --embed` |
| Examples | `box`, `hinge`, `plate` | `mug_1.prim`, `bit_holder_3.prim` |

A `.prim` file can also hold a **library primitive at values**: `{"use": "pin", "values":
{"height": "12"}}`. That names a library primitive, it doesn't define a new one: the definition
is still primlib's (`primlib export pin --set height=12`).

**Identity.** A primitive is known by its definition's content (a hash of it), not by its name or
path. Two files with the same parameters and operations are the same primitive; change one
operation and it is another.

## How it is built

A primitive is built by running its operations ([below](#operations)), in order, each made from
those before it. The last gives the primitive's pieces.

**In one go.** Everything in a primitive is one build. Its solids can be fused, cut and intersected
with each other freely, whatever they came from. This is what a composite can't do.

**Other primitives inside it.** A primitive may be built from others: `plate` cuts a grid of
`hole`s out of a box, `rail_end` fuses a `box_edge` to a `topeak_rail`, `latch` uses the `hinge`.
The inner primitive's operations become part of the outer one's, its parameters bound to the outer
one's expressions, and its checks become the outer one's ([Use](#use)). Once built there is no
seam: the result is one primitive, merged.

**Its structure can depend on its values.** [Choose](#choose) and [Series](#series) let a value
decide which solids there are and how many (a screw row's count, a rail's screws on or off).

## Operations

**Every operation takes primitives and gives a primitive.** So a primitive of any complexity is a
tree of operations whose leaves are [base primitives](#base-primitives), and whatever an operation
gives can be the input of another. A `plate` is a [cut](#cut) of a box by an [array](#array) of
holes; a `hinge` is a [compound](#compound) of [fused](#fuse) rings, leaves and a pin; each of those
is itself a primitive, and could be filed, named and reused as one.

Every operation's numbers are expressions over the primitive's names
([EXPRESSIONS.md](EXPRESSIONS.md)): lengths in mm, angles in degrees, anticlockwise seen from the +
end of the axis. Its `op` in a `.prim` file is given where it has one; the fields are in
[FORMAT.md](FORMAT.md#operations).

**Status** says where each can be used today:
- **file**: written in a `.prim` file's operations (and so in Python, `primlib.csg`, which writes them);
- **placing**: only where a composite or document places a primitive, not inside one;
- **Python**: only in the library's Python, for library primitives;
- **missing**: defined here, not yet made.

### Base primitives

The chickens: primitives made from parameters alone, with no input. Each is built around its own
local coordinate system, at the place its parameters put it.

| Operation | Parameters | Gives | `op` | Status |
|---|---|---|---|---|
| **Box** | a span in each of x, y and z | The box between them | `box` | file |
| **Cylinder** | axis; centre (the other two coordinates); radius; span along the axis | A round rod | `cylinder` | file |
| **Cone** | as cylinder, a radius at each end (either 0, a point) | A cone or frustum | `cone` | file |
| **Sector** | radius (and optionally a second, a cone); span along z; start angle and angle | Part of a cylinder or cone about z | `sector` | file |
| **Sphere** | centre; radius | A ball | `sphere` | file |
| **Slot** | as cylinder, plus a direction and a travel | A cylinder stretched along a direction (an obround) | `slot` | file |
| **Polygon prism** | number of sides; radius to the corners; span along z | A regular prism, a corner on +x | `polygon` | file |
| **Half-space** | a plane (normal and distance) | Everything beyond the plane: only to cut with | `beyond` | file |
| **Profile prism** | a polygon (corners, each optionally rounded); a plane; a span along its normal | The polygon extruded straight | `prism` | file |
| **Revolve** | an (r, z) polygon; an angle span | The polygon turned about z | `revolve` | file |
| **Loft** | polygons, each at a distance along a plane's normal, corner for corner | A ruled solid through them | `loft` | file |
| **Loft about** | (r, z) polygons, each at an angle about z | A smooth solid through them | `loft_about` | file |
| **Text** | a string; a font; a size; a place; a justification | Flat letters | `text` | file |
| **Extrude** | a flat primitive (text); a length; a height | It extruded along +z | `extrude` | file |

The library's simple mathematical models (`box`, `cylinder`, `cone`, `sphere`, `obround`) are base
primitives with their parameters named for people, each a page.

### Placing

Changes where a primitive is, not its shape: one primitive in, the same primitive out, in a new
place.

| Operation | Parameters | Gives | `op` | Status |
|---|---|---|---|---|
| **Move** | dx, dy, dz | It translated | `move` | file; placing (`at`) |
| **Turn** | an axis; an angle; a pivot (the origin if none) | It turned about the line through the pivot along the axis | `turn` | file about the origin (move, turn, move back for a pivot); placing with a pivot (`turn`, `pivot`) |
| **Scale** | a factor along each of x, y and z | It stretched along its own axes | none | placing (`scale`); missing in a file |
| **Mirror** | an axis | It reflected across the plane through its origin normal to the axis | none | placing (a part's `mirror`); missing in a file |

**Inside a primitive or outside it.** The same placing changes different things:
- **Inside** a primitive (a file's `move` and `turn`), it moves a solid relative to the rest. The
  primitive's shape changes, so changing its value means a rebuild.
- **Outside** (a composite or document placing the primitive), it moves the whole primitive. Its
  shape doesn't change, so changing its value builds nothing ([cost](#same-values-same-object-what-it-costs)).

### Combining

Several primitives in, one out, merged into one solid.

| Operation | Parameters | Gives | `op` | Status |
|---|---|---|---|---|
| **Fuse** | the primitives | Their union: everything in any of them | `fuse` | file |
| **Cut** | a base; the tools | The base less everything in any tool | `cut` | file |
| **Common** | the primitives | Their intersection: only what is in all of them | `common` | file |

### Repeating

One primitive in, many copies of it out, fused into one.

| Operation | Parameters | Gives | `op` | Status |
|---|---|---|---|---|
| **Array** | for each axis: a count, a start and a step | Copies on a line, grid or block | `array` | file |
| **Polar** | a count; an angle | Copies about z, spread over the angle (round the full turn at 360) | `polar` | file |
| **Series** | a count (at least 1); the item, made with the index `i` | The item for i = 0 … count − 1: unlike an array, each copy may differ (`i` can size and place it) | `series` | file; placing (a child's `repeat`, any count from 0, any index name) |

### Choosing

One of several, by a value: the structure depends on the values, and only what is chosen is
built.

| Operation | Parameters | Gives | `op` | Status |
|---|---|---|---|---|
| **Choose** | a guard; a primitive for over 0; one otherwise | The first if the guard is over 0, else the second | `choose` | file (both needed); placing (a child's `when`: it, or nothing) |

**On / off** inside a primitive is a choose between it with the feature and it without (a rail cut
by its screw holes, or not cut). Where a primitive is placed, `when` places it or nothing.

### Pieces

Shapes a primitive's output: what its pieces are, what they're called and how they look. None of
these change any solid.

| Operation | Parameters | Gives | `op` | Status |
|---|---|---|---|---|
| **Compound** | the primitives | One primitive whose pieces are kept apart, not fused: they mesh, colour and print separately | `compound` | file |
| **Name** | a name | It, with its piece named (`side_a`): how a piece is taken, coloured and listed | every op's `name` | file |
| **Colour** | a piece's name; r, g, b | The piece drawn in that colour | `colours` | file; placing (a part's `colour`, over every piece) |
| **Take** | the names of some of its pieces | Only those pieces: a hinge's `side_a` | none | placing (a part's `pieces`); missing in a file |

### Use

Puts one primitive inside another: the base of building primitives from primitives.

| Operation | Parameters | Gives | `op` | Status |
|---|---|---|---|---|
| **Use** | a primitive (a library key or a `.prim` file); a value for each of its parameters, as expressions over the outer primitive's names | It at those values, as an operation of the outer primitive: its checks join the outer's, its pieces can then be placed, combined, repeated, chosen | none | Python (`b.part`), its operations written out when filed; placing (a part's `node` and `values`); missing in a file |

A file can't yet name another primitive in its operations: a script writes the inner primitive's
operations out in full, so the file keeps no link to it and doesn't follow a change to it. **Use**
in a file would keep the link: `{"op": "use", "node": "hole", "values": {"diameter": "screw_d"}}`,
built from the library's `hole` at those values, and rebuilt when it changes.

### Over time

| Operation | Parameters | Gives | Status |
|---|---|---|---|
| **Animate** | a parameter; keys (seconds, value); an ease; once, loop or pingpong | The parameter's value at each moment, and the primitive at that value | a document's `motion` ([NODES.md](NODES.md#motion)): the document holds the clock, the primitive's own tracks play only when it is opened on its own |

Animating a value that only places (a lid's angle where the lid is a part placed by a composite)
builds nothing. Animating a value inside a primitive rebuilds it at each new value; recent builds
are kept, so a loop builds each frame once.

### Missing, together

What a file can't do yet that the definitions above call for:

1. **Use** another primitive by key or file, linked, rather than its operations copied in.
2. **Scale** and **mirror** inside a primitive.
3. **Turn** about a pivot in one operation.
4. **Take** some of a used primitive's pieces.
5. **Nothing** as a result: a choose with no otherwise, a series of 0, so that on / off needs no
   second copy of the primitive.

With these, every operation available where primitives are placed is also available where they are
built, and any primitive can be made from others in a file alone.

## Local coordinate system

Every primitive is built around its own **local coordinate system**: a fixed origin and fixed x, y
and z directions. Everything in it is measured from these. It has no position of its own.

- **The library's primitives** state theirs on their pages, in the axes of
  [GLOSSARY.md](GLOSSARY.md#axes): x left to right (length), y front to rear (width), z up
  (height). A rail runs along x with its root at z = 0; a box has a corner at the origin.
- **A project's parts** (`.prim` files from a script) stand on z = 0, centred on the z axis, by the
  modelling guide's convention.

**Placing** a primitive means putting its local coordinate system somewhere in another's: by
whatever holds it, a composite or a document. A placement is a move (`at`), turns (`turn`, about a
`pivot`), a `scale` along its own axes and a `mirror`, each of which may be an expression. The
primitive itself never changes for being placed.

## Pieces

A primitive gives one solid or several, each a **piece** with a name: `hinge` gives `side_a`,
`side_b` and its pin; `rotary_latch` gives `base`, `knob`, `cap`, `lid` and `bridge`.

- **Several pieces are still one primitive**: one definition, one build.
- A user of it may take only some pieces (a hinge's `side_a` on the lid, `side_b` on the base).
- Each piece may have a colour, and is meshed and printed as its own solid.

## Same values, same object: what it costs

A primitive is deterministic: its definition and its values decide its pieces completely. primlib
uses that to build as little as possible.

**A build is kept by (primitive, values).** The first time a primitive is needed at some values it
is built, and the build is kept. Every later use at the same values, anywhere, takes the kept one.
The cache is shared by everything in one program: every object in a document, every part of every
composite, and every frame of an animation.

| What changes | What is built |
|---|---|
| Another copy at the same values | Nothing: the copies share one build. Only each copy's placement is worked out, which is a handful of arithmetic |
| A copy moved, turned or mirrored | Nothing |
| A lid opened, a part slid (anything that only places) | Nothing: an animation of placement builds nothing, frame after frame |
| A value changed on one primitive | That primitive, once, at the new values |
| A value changed back | Nothing, while the earlier build is still kept |
| Two copies at different values | One build each |

For example, the hybrid case **places 64 primitives** but needs **19 builds**, made from **9
different primitives**: its corners, its hinge rings and its edges of the same length are each
built once and placed many times. Opening its lid builds nothing.

**Details:**

- Builds missing at once (a document opened, a value changed under many parts) are made in
  parallel, one per processor.
- Triangles for meshing and display are made from a build the first time they're asked for, and
  kept with it.
- The most recently used 1,024 builds are kept; past that, the longest unused goes first. view4d
  and primcad also keep each placed shape's mesh, the latest 512.
- Values are compared as written after working out: `length` 330 and `length` 330.0 are the same
  values; 330 and 330.001 are not.

**What this means for modelling:**

- Repeating a primitive at the same values is nearly free, however many times. Prefer many copies
  of one primitive to many near-identical ones.
- Values that differ by tiny amounts (a length worked out to 329.9999 in one place and 330 in
  another) make separate builds. Round values that should be equal.
- Animate placement, not shape, where you can: a moving part is free; a part that changes size
  rebuilds at each new size.

## One primitive per `.prim` file

**Proposed rule:** a `.prim` file holds exactly one primitive: a definition (parameters and
operations), or a library primitive at values. A composite (parts placed) goes in a `.pcad` file.
The extension then says what a file is: a `.prim` is built in one go; a `.pcad` is laid out.

**Where things stand (2026-12-19):**

| | Follows the rule |
|---|---|
| The `.prim` files in `~/Projects` | 57 of 58. The exception is `PopsBikeBox/primcad/parts/bikebox_1.prim`, which uses `hybrid_case`, a composite |
| `primlib export KEY` | For a primitive, yes. For a composite (`hybrid_case`), it writes a `.prim` too |
| primcad's make part (`M`) | No: it writes the group, a composite, as a `.prim` |
| primlib and primcad reading | Either extension holds either kind today; the contents decide |

**To make the rule hold:**

1. `primlib export` writes a composite as `.pcad`, and refuses `-o x.prim` for one, naming the rule.
2. primcad's make part writes `.pcad`.
3. Readers refuse a composite in a `.prim`, saying to rename it `.pcad`; `primlib upgrade` renames
   such files (keeping the old as `NAME.vVERSION`) and the documents that name them.
4. `bikebox.py` writes `bikebox_N.pcad`.
