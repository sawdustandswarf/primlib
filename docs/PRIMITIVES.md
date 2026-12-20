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

The library's index ([index.md](../index.md)) lists them: `box`, `cylinder`, `cone`, `sphere`,
`obround`, `pin`, `hinge`, `plate`, `rail_end`, `rotary_latch` and the rest.

### What a primitive is not

| | Primitive | Assembly | Document (`.pcad`) |
|---|---|---|---|
| Built | **In one go**, from operations | Each part built on its own, then **placed** | As an assembly |
| Its contents merged | Yes: one build, booleans between anything in it | Never: parts sit side by side | Never |
| Has a position | No: its local coordinate system | No: its local coordinate system | It is the scene |
| Example | `pin`, `plate`, `mug_1.prim` | `edge_run`, `hybrid_case` | `popsbikebox_1.pcad` |

An assembly also has parameters, checks and a local coordinate system, and is placed the same
way, but it holds no geometry of its own: follow any assembly down and every branch ends in
primitives. A primitive is where geometry is made. Assemblies are in [ASSEMBLIES.md](ASSEMBLIES.md).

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
checks failed, by their messages. In an assembly or document, the parts placed beside it still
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

A primitive is built by running its operations ([OPERATIONS.md](OPERATIONS.md)), in order, each made from
those before it. The last gives the primitive's pieces.

**In one go.** Everything in a primitive is one build. Its solids can be joined by union, difference and intersection
with each other freely, whatever they came from. This is what an assembly can't do.

**Other primitives inside it.** A primitive may be built from others: `plate` cuts a grid of
`hole`s out of a box, `rail_end` joins a `box_edge` and a `topeak_rail` by union, `latch` uses the `hinge`.
The inner primitive's operations become part of the outer one's, its parameters bound to the outer
one's expressions, and its checks become the outer one's ([Use](OPERATIONS.md#use)). Once built there is no
seam: the result is one primitive, merged.

**Its structure can depend on its values.** [Choose](OPERATIONS.md#choosing) and [Series](OPERATIONS.md#repeating) let a value
decide which solids there are and how many (a screw row's count, a rail's screws on or off).

## Local coordinate system

Every primitive is built around its own **local coordinate system**: a fixed origin and fixed x, y
and z directions. Everything in it is measured from these. It has no position of its own.

- **The library's primitives** state theirs on their pages, in the axes of
  [GLOSSARY.md](GLOSSARY.md#axes): x left to right (length), y front to rear (width), z up
  (height). A rail runs along x with its root at z = 0; a box has a corner at the origin.
- **A project's parts** (`.prim` files from a script) stand on z = 0, centred on the z axis, by the
  modelling guide's convention.

**Placing** a primitive means putting its local coordinate system somewhere in another's: by
whatever holds it, an assembly or a document. A placement is a move (`at`), turns (`turn`, about a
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
assembly, and every frame of an animation.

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
operations), or a library primitive at values. An assembly (parts placed) goes in a `.pcad` file.
The extension then says what a file is: a `.prim` is built in one go; a `.pcad` is laid out.

**Where things stand (2026-12-19):**

| | Follows the rule |
|---|---|
| The `.prim` files in `~/Projects` | 57 of 58. The exception is `PopsBikeBox/primcad/parts/bikebox_1.prim`, which uses `hybrid_case`, an assembly |
| `primlib export KEY` | For a primitive, yes. For an assembly (`hybrid_case`), it writes a `.prim` too |
| primcad's File it (`M`) | Yes, from primcad 0.31: it writes the group, an assembly, as a `.pcad` |
| primlib and primcad reading | Either extension holds either kind today; the contents decide |

**To make the rule hold:**

1. `primlib export` writes an assembly as `.pcad`, and refuses `-o x.prim` for one, naming the rule.
2. ~~primcad's make part writes `.pcad`.~~ Done in primcad 0.31 (File it, `M`).
3. Readers refuse an assembly in a `.prim`, saying to rename it `.pcad`; `primlib upgrade` renames
   such files (keeping the old as `NAME.vVERSION`) and the documents that name them.
4. `bikebox.py` writes `bikebox_N.pcad`.
