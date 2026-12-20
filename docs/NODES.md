# Nodes (version 0.3)

From 0.3, everything the Rust side reads is a **node**: a primitive, a recipe, an assembly, a
part file and a primcad document are all one structure. A node has an interface (its params,
names and checks) and a body: either **a shape** (operations built into a solid, as a primitive
always was) or **a composite** (parts, each a node at values, placed by children). Older files are
read as nodes ([below](#older-files)), and `primlib upgrade` rewrites them.

The Python library and its FreeCAD output are parked at version 2 ([FORMAT.md](FORMAT.md)):
`primlib export --legacy` still writes what they read.

## The document

A node is JSON in UTF-8:

```json
{
  "format": "primlib.node",
  "version": "0.3",
  "key": "lid_kit",
  "title": "A case whose lid opens",
  "params": [{"name": "box_length", "default": "330", "note": "inside length, mm", "first_order": true},
             {"name": "lid", "default": "0", "note": "degrees open", "group": "Motion"}],
  "derived": [{"name": "half", "expr": "box_length / 2"}],
  "checks": [{"expr": "box_length - 100", "message": "box_length must be over 100"}],
  "parts": [
    {"name": "case", "node": "hybrid_case", "values": {"length": "box_length", "open_angle": "lid"}},
    {"name": "pin", "node": "parts/pin_long.prim", "colour": [0.8, 0.3, 0.3]}
  ],
  "children": [
    {"name": "case", "part": "case"},
    {"name": "pins", "children": [
      {"name": "pin", "part": "pin", "at": ["half + 40 * i", 0, 0], "repeat": {"count": "3", "index": "i"}}
    ], "at": [0, 300, 0]}
  ],
  "motion": [{"param": "lid", "keys": [[0, 0], [2, 100]], "repeat": "pingpong"}]
}
```

| Key | What it holds |
|---|---|
| `format`, `version` | `"primlib.node"`, `"0.3"`. |
| `key`, `title` | Its name in the library (`hinge`), if it has one, and what to call it. |
| `params` | `{name, title, default, note, group, first_order}`: as in version 1 ([FORMAT.md](FORMAT.md#the-document)). `title` is what it is called on screen ("Lid opening angle"), if not its name; `group` is the heading it sits under; `first_order` marks one a user tailors the part with. |
| `fixed`, `derived`, `checks` | As in version 1: names worked out from the params, and expressions that must be over 0, with what to change. |
| `values` | Its own values, in place of the params' defaults. |
| `ops`, `result`, `colours` | **A shape**: the operations of version 1 ([FORMAT.md](FORMAT.md#operations)), the one that is the part, and named pieces' colours. |
| `parts`, `children` | **A composite**: the nodes it uses, and where it places them. A node has `ops` or `parts`, never both. |
| `motion` | Tracks: its params over time ([Motion](#motion)). |

**`use`.** A node may instead be another at values: `{"format": "primlib.node", "version": "0.3",
"use": "hybrid_case", "title": "Pops box", "values": {"length": "330"}}` is the library's hybrid
case at length 330 (what a version 0.1 part file was). `primlib export KEY` writes one.

Every expression is as [EXPRESSIONS.md](EXPRESSIONS.md) says; text starts with `'`. Numbers may be
written as JSON numbers or as text.

### Parts

A part is a node used at values, placed by any number of children:

| Key | What it holds |
|---|---|
| `name` | Unique in the composite. |
| `node` | A library key (`"hinge"`), a file (`"parts/lid.prim"`, relative to this file: any `.prim`, `.pcad` or `.node`, of any version), or a node written out in place. |
| `values` | Its params' values: expressions over the composite's names (a param not given keeps its default). A value may also read the part's own params, given or at their defaults, where the composite has no such name (`"latch_spacing": "length / 4"`: the part's `length`); the composite's names come first, and values that read each other are refused. |
| `mirror` | `"x"`, `"y"` or `"z"`: mirrored across the plane through its origin normal to that axis. |
| `colour` | `[r, g, b]`, 0 to 1: every shape in it, unless one has its own. |
| `pieces` | Of a compound, the names of the pieces it takes (a hinge's `side_a`); all if none. |
| `print`, `prints` | On the print list (a composite: all it holds); `prints`, the pieces it prints as, if not those it takes. |

A composite's expressions may read a part's own names: `rail_end.depth` is the `depth` of part
`rail_end`, at its values ([EXPRESSIONS.md](EXPRESSIONS.md#a-parts-names-recipes-and-assemblies)).

### Children

A child places a part, or a group of children, or a row:

| Key | What it holds |
|---|---|
| `name` | What the shapes it places are named by. |
| `part` | A part, by name. **Or** `children`: a group, the children it holds placed together in its frame (its name isn't added to theirs). **Or** `row` (below). |
| `at`, `turn`, `pivot`, `scale` | Where it goes. A point `p` of what it places goes to `R (S p − pivot) + pivot + at`: scaled along its own axes (`scale`, `[1, 1, 1]`), turned about `pivot` (`[0, 0, 0]`) by the turns in order (`turn`: `[{"axis": "x", "angle": 90}, …]`, degrees, anticlockwise seen from the axis' + end), then moved by `at`. Every number may be an expression. |
| `repeat` | `{"count": …, "index": "i"}`: placed `count` times (truncated), `i` bound to 0, 1, … in everything in it, its place and its parts' values included. |
| `when` | Placed only while this is over 0. |
| `hidden` | Laid out and checked, but neither drawn nor exported. |
| `opacity` | How solid it is drawn, 0 (not seen) to 1 (solid, when none), a formula like any other; multiplied down to what it holds (0.5 holding 0.5 shows 0.25). For viewing only: exports and prints ignore it. |

**A row** places a piece for each letter of a text key, end to end along an axis of the parent's
frame, from where the child's own place puts the first: `{"key": "use", "along": "z" (or "-z", …),
"gap": "gap", "lead": "gap", "pieces": {"F": {"part": "full", "length": "fit_length"}, …}}`. `lead`
comes before the first; each next piece starts its `length` plus `gap` further on; a letter not in
`pieces` is an error. Each piece is named `{name}_{k}{letter}`, `k` from 1.

## Laying out

`Node::expand(values)` lays a node out at values over its own, without building anything:

- **Every shape placed**, as an instance: its name, its part path, the shape, its values as
  numbers, its pieces, its colour, whether it prints or is hidden, and where it goes (a matrix,
  mirrors included, and a move).
- **Names.** A part child's shapes are named by the child (`lid`); a composite part's, by the child
  then its own (`case/bottom/edge_1S`), and their part paths by the part then its own
  (`case/edges/S`). Groups add nothing.
- **Checks.** A composite whose own checks fail places nothing of itself and says why. A shape's
  failed checks are given as `part {name}: {message}`, each once, and it is still placed.
- **Colour and print** come down from the part that placed it, its own first.

`Node::meshes` and `Node::printed` build what is laid out. **Each shape is built once for its
values**, wherever and however often it is placed: primlib keeps the most recent builds by shape
and values (`node::build`), and builds those missing in parallel. A value that only moves things
(a joint's angle, a position) changes the layout and builds nothing.

## Motion

A track moves one of the node's params over time: `{"param": "lid", "keys": [[0, 0], [2, 100]],
"ease": "smooth", "repeat": "once"}`.

- `keys` are `[seconds, value]` from 0 in time order. The value is an expression of the node's
  names. A number goes from one key to the next; a text steps.
- `ease` is `"smooth"` (the default: slow at each key) or `"linear"`.
- `repeat` is `"once"` (the default: holds the last key), `"loop"` or `"pingpong"`.

`Node::values_at(values, t)` gives the values at `t` seconds, which `expand` lays out. primcad
plays it, and `primcad FILE --png OUT --at T` draws one moment.

## Older files

Everything primlib and primcad wrote before is read as a node (`node::upgrade`):

| From | Becomes |
|---|---|
| `.prim` version 1 (a primitive) | a shape: the same params, names, checks and operations |
| `.prim` version 2 (a recipe or assembly) | a composite: each part by library key where the library has it, else its `uses` entry written out; `slots` goes |
| `.prim` 0.1 part file | a `use` of the library's node at the file's values |
| `.prim` 0.1 recipe file | as version 2 |
| `.pcad` version 1 (primcad) | a composite: each object a part and a child, groups nested by `parent` |

Placements become children: `instance` a part placed; `row` a row; `series` a `repeat`; `choose`
two groups, each placed `when` its side is chosen; `move` a group moved and turned; `joint` a group
turned about a `pivot`; `group` its contents (a named group stays one).

```sh
primlib upgrade ~/Projects                 # what each file is and what it becomes; writes nothing
primlib upgrade ~/Projects --write         # writes them, each old file kept as NAME.vVERSION (lid.prim.v2)
```

Each file is read back as a node before anything is written. A file that won't is named and left.
Older files open as they are, so upgrading is a choice, not a need. Don't upgrade a file a script
still writes: the script would write it again.

## Versions

The reader identifies a file by `format` first, then `version`. `"primlib.node"` is a different
format from the older `"primlib.prim"` and `"primcad"`, so node version 1 or 2 can never be taken
for `.prim` version 1 or 2. Node versions are text (`"0.3"`); the older formats wrote numbers.

**A reader reads exactly one node version** (`node::VERSION`). It refuses a node of any other
version, naming it, rather than reading part of a format it doesn't know. A file from a newer
primlib therefore won't open in an older primcad until primcad is rebuilt.

**A key the reader doesn't know is ignored.** This rule decides when the version must change:

| Change | Version |
|---|---|
| A new optional key that an older reader can safely ignore: what is built and where it is placed stay the same (a note, a hint for an editor) | stays |
| A new key that changes what is built or placed, which an older reader would quietly get wrong | raised |
| An existing key changing meaning, a key renamed or removed, a change of structure | raised |
| A library node's own definition changing | stays: that is the library, not the format |

**Raising the version:**
1. Set `VERSION` in `prim/src/node/mod.rs`.
2. In `node/upgrade.rs`, add a step that converts a node of the previous version into the new
   form. Older files then pass through every step in order (for example `.prim` version 1, then
   0.3, then the new version), so every file ever written still opens, and `primlib upgrade`
   rewrites them.
3. Add tests that upgrade a file of the previous version and read it back.
4. Describe the change here, and add a row to [Older files](#older-files).

An inline node (a part's `"node": {…}`) belongs to the file that holds it: it is read at that
file's version and isn't checked on its own.

## The command line

```sh
primlib list                                   # the library's nodes (composites marked)
primlib export hybrid_case --set length=330    # a node that uses the library's, at values
primlib export pin --embed                     # the node itself
primlib export pin --legacy [--embed|--recipe] # the files the Python reads (FORMAT.md)
primlib check FILE|KEY [--set NAME=VALUE]      # the checks that fail
primlib mesh FILE|KEY [--print] -o out.stl     # STL or 3MF, as placed; --print: only parts on the print list
primlib print-check FILE|KEY                   # each part as it prints: closed? overhangs? grams, minutes
primlib upgrade PATH ... [--write]
```

`check`, `mesh` and `print-check` read any node file, or a library key.
