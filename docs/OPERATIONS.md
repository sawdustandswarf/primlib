# Operations

The operations that make a primitive. What a primitive is, and what it costs to build, is in
[PRIMITIVES.md](PRIMITIVES.md); each operation's fields in a `.prim` file are in
[FORMAT.md](FORMAT.md#operations).

Operations make a primitive from other primitives. **Every operation takes primitives and gives a
primitive**, so a primitive is a tree of operations whose leaves are
[base primitives](#base-primitives), and whatever an operation gives can be the input of another.
A `plate` is the [difference](#combining) of a box and an [array](#repeating) of holes; a `hinge`
is a [compound](#pieces) of the [union](#combining) of rings, leaves and a pin. Each of those is itself a
primitive, and could be filed, named and reused as one.

Every operation's numbers are expressions over the primitive's names
([EXPRESSIONS.md](EXPRESSIONS.md)): lengths in mm, angles in degrees, anticlockwise seen from the +
end of the axis. Each operation's `op`, its name in a `.prim` file, is given where it has one.

**Status** says where each can be used today:
- **file**: written in a `.prim` file's operations (and so in Python, `primlib.csg`, which writes them);
- **placing**: only where an assembly or document places a primitive, not inside one;
- **Python**: only in the library's Python, for library primitives;
- **not in a file**: not available inside a `.prim` file. Whether it should be is not decided.

## Base primitives

Primitives made from parameters alone, with no other primitive as input. Each is built around its own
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
| **Half-space** | a plane (normal and distance) | Everything beyond the plane: only as a difference's tool | `beyond` | file |
| **Profile prism** | a polygon (corners, each optionally rounded); a plane; a span along its normal | The polygon extruded straight | `prism` | file |
| **Revolve** | an (r, z) polygon; an angle span | The polygon turned about z | `revolve` | file |
| **Loft** | polygons, each at a distance along a plane's normal, corner for corner | A ruled solid through them | `loft` | file |
| **Loft about** | (r, z) polygons, each at an angle about z | A smooth solid through them | `loft_about` | file |
| **Text** | a string; a font; a size; a place; a justification | Flat letters | `text` | file |
| **Extrude** | a flat primitive (text); a length; a height | It extruded along +z | `extrude` | file |

The library's `box`, `cylinder`, `cone`, `sphere` and `obround` are base primitives with their
parameters named for people, each with a page.

## Placing

Changes where a primitive is, not its shape: one primitive in, the same primitive out, in a new
place.

| Operation | Parameters | Gives | `op` | Status |
|---|---|---|---|---|
| **Move** | dx, dy, dz | It translated | `move` | file; placing (`at`) |
| **Turn** | an axis; an angle; a pivot (the origin if none) | It turned about the line through the pivot along the axis | `turn` | file about the origin (move, turn, move back for a pivot); placing with a pivot (`turn`, `pivot`) |
| **Scale** | a factor along each of x, y and z | It stretched along its own axes | none | placing (`scale`); not in a file |
| **Mirror** | an axis | It reflected across the plane through its origin normal to the axis | none | placing (a part's `mirror`); not in a file |

**Inside a primitive or outside it.** The same placing changes different things:
- **Inside** a primitive (a file's `move` and `turn`), it moves a solid relative to the rest. The
  primitive's shape changes, so changing its value means a rebuild.
- **Outside** (an assembly or document placing the primitive), it moves the whole primitive. Its
  shape doesn't change, so changing its value builds nothing ([cost](PRIMITIVES.md#same-values-same-object-what-it-costs)).

## Combining

Several primitives in, one out, merged into one solid. Each `op` is the name in today's files:
they are to be renamed `union`, `difference` and `intersection` ([TODO.md](../TODO.md)).

| Operation | Parameters | Gives | `op` | Status |
|---|---|---|---|---|
| **Union** | the primitives | Everything inside any of them | `fuse` | file |
| **Difference** | a base; the tools | The base less everything inside any tool | `cut` | file |
| **Intersection** | the primitives | Only what is inside all of them | `common` | file |

## Repeating

One primitive in, many copies of it out, joined into one by a union.

| Operation | Parameters | Gives | `op` | Status |
|---|---|---|---|---|
| **Array** | for each axis: a count, a start and a step | Copies on a line, grid or block | `array` | file |
| **Polar** | a count; an angle | Copies about z, spread over the angle (round the full turn at 360) | `polar` | file |
| **Series** | a count (at least 1); the item, made with the index `i` | The item for i = 0 … count − 1: unlike an array, each copy may differ (`i` can size and place it) | `series` | file; placing (a child's `repeat`, any count from 0, any index name) |

## Choosing

One of several, by a value: the structure depends on the values, and only what is chosen is
built.

| Operation | Parameters | Gives | `op` | Status |
|---|---|---|---|---|
| **Choose** | a guard; a primitive for over 0; one otherwise | The first if the guard is over 0, else the second | `choose` | file (both needed); placing (a child's `when`: it, or nothing) |

**On / off** inside a primitive is a choose between it with the feature and it without (a rail less
its screw holes, or the rail whole). Where a primitive is placed, `when` places it or nothing.

## Pieces

Shapes a primitive's output: what its pieces are, what they're called and how they look. None of
these change any solid.

| Operation | Parameters | Gives | `op` | Status |
|---|---|---|---|---|
| **Compound** | the primitives | One primitive whose pieces are kept apart, not joined: they mesh, colour and print separately | `compound` | file |
| **Name** | a name | It, with its piece named (`side_a`): how a piece is taken, coloured and listed | every op's `name` | file |
| **Colour** | a piece's name; r, g, b | The piece drawn in that colour | `colours` | file; placing (a part's `colour`, over every piece) |
| **Take** | the names of some of its pieces | Only those pieces: a hinge's `side_a` | none | placing (a part's `pieces`); not in a file |

## Use

Puts one primitive inside another: the base of building primitives from primitives.

| Operation | Parameters | Gives | `op` | Status |
|---|---|---|---|---|
| **Use** | a primitive (a library key or a `.prim` file); a value for each of its parameters, as expressions over the outer primitive's names | It at those values, as an operation of the outer primitive: its checks join the outer's, its pieces can then be placed, combined, repeated, chosen | none | Python (`b.part`), its operations written out when filed; placing (a part's `node` and `values`); not in a file |

A file can't yet name another primitive in its operations: a script writes the inner primitive's
operations out in full, so the file keeps no link to it and doesn't follow a change to it. **Use**
in a file would keep the link: `{"op": "use", "node": "hole", "values": {"diameter": "screw_d"}}`,
built from the library's `hole` at those values, and rebuilt when it changes.

## Over time

| Operation | Parameters | Gives | Status |
|---|---|---|---|
| **Animate** | a parameter; keys (seconds, value); an ease; once, loop or pingpong | The parameter's value at each moment, and the primitive at that value | a document's `motion` ([NODES.md](NODES.md#motion)): the document holds the clock, the primitive's own tracks play only when it is opened on its own |

Animating a value that only places (a lid's angle where the lid is a part placed by an assembly)
builds nothing. Animating a value inside a primitive rebuilds it at each new value; recent builds
are kept, so a loop builds each frame once.

## Not in a file

These work where a primitive is placed (by an assembly or a document), but not inside a `.prim`
file. They are left unimplemented there for now; whether a file should support each is not decided.

| Operation | Where it works today | Note |
|---|---|---|
| **Use** | placing; in Python as `b.part` | A file built from another primitive copies its operations in, so doesn't follow a change to it |
| **Take** | placing | Only meaningful together with Use |
| **Scale** | placing | |
| **Mirror** | placing | |
| **Turn about a pivot** | placing | In a file, a move, a turn about the origin and a move back do the same |

**Nothing** as a result is also not available in a file: a choose there needs both sides, and a
series at least one item. On / off inside a primitive is a choose between it with the feature and
it without.
