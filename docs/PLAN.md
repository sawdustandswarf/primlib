# primlib — Plan

Status: `[x]` done · `[~]` in progress · `[ ]` not started.

primlib is a library of parametric primitives for printed parts with more than one
target: FreeCAD, and view4d (https://github.com/sawdustandswarf/view4d), which will draw
primitives from a file, move them in time, edit them and export them for printing. It
began as a copy of fc_lib, an earlier FreeCAD-only version of the same library.

**primlib is to be Rust only** ([R](#r--primlib-in-rust)). The Python here was a
mistake of the copy from fc_lib. It stays, working, as the reference each Rust step is
checked against, and goes once Rust does all of it. FreeCAD still reads `.prim` files
through the **FreeCAD wrapper**, the one piece of Python left: a FreeCAD addon that
imports a `.prim` file by calling the `primlib` binary, with no geometry or format logic
of its own.

Three layers: **primitives** (one part each), **recipes** (reusable patterns of
primitives: fill a length, a series, pick by key, mirror and pair) and
**assemblies** (a project such as the hybrid case: instances, placements, colours,
the print list, joints).

## P0 — The start

- [x] 0.1 A baseline: `tools/baseline.py` builds every primitive at its defaults and
  records valid, solids, volume and bounding box; `tools/baseline_diff.py` compares
- [x] 0.2 The package renamed from fc_lib's `fclib` to `primlib`, the workbench and
  commands `Primlib`, the build tag `PrimlibPrimitive` (the workbench still reads the
  older `FcLibPrimitive`). All 21 primitives identical to fc_lib's
  - freecadcmd loads a script by module name, add-on folders first: an installed add-on
    with a same-named script runs instead. `tools/run.sh` runs a file by its path

## P1 — Targets and a file format

- [x] 1.1 `Builder` becomes an operation interface with targets in
  `primlib/targets/`: `freecad.py` (today's code, unchanged geometry) and
  `record.py` (the operation tree, expressions unexpanded). `Builder(doc, ...)`
  picks the target by `doc` (a `Recording` records). Baseline unchanged.
  `tools/record_check.py` lists what records: 8 of 21 (box_edge, hinge,
  twist_plug, twist_socket and the four `Revolved`, which record as a `revolve`)
- [x] 1.2 No reaches past it: every build goes through `Builder`, so 19 of 21
  record (`tools/record_check.py`). New operations: `grid`, `move`, `extent`,
  `sector`, `polygon`, `part` (a nested primitive), `choose` (a guard and both
  branches) and `series` (a count and an item over the index `i`). The FreeCAD
  target evaluates `choose` and `series` when it builds, as before, and leaves a
  vertex of radius 0 or less sharp. Baseline unchanged, and every branch the
  defaults don't reach checked against the previous commit.
  - [x] `latch` moves to `hinge` (2026-11-26); `hinge_deprecated` deleted (`plate` stays, a primitive in its own
    right). The latch stays `freecad_only` (it takes the hinges' rings and pins from the objects `hinge` builds);
    not yet print-tested on `hinge`
- [x] 1.3 `docs/EXPRESSIONS.md`: values, operators, functions (degrees), bounds
  `xmin(@id)`, names and their order. `primlib/expr.py` evaluates it in plain
  Python; `tests/test_expr.py` (no FreeCAD) and `tools/expr_check.py` (all 1453
  distinct expressions of the 19 recorded primitives agree with FreeCAD)
- [x] 1.4 `docs/FORMAT.md`: `.prim` version 1, JSON: the document (params,
  fixed, derived, checks, optional values, ops, result, empty motion) and every
  operation's fields and shape, with planes, angles and how readers treat
  `choose`, `series` and what they can't build
- [x] 1.5 `python3 -m primlib export KEY [--set name=value] -o FILE.prim` (also
  `list`, `check`), in plain Python: `core` no longer needs FreeCAD to load.
  `primlib/prim.py`: load, `build` through any Builder, `primitive(tree)` (a
  Primitive class), `replay` into FreeCAD. Checks: `tests/test_prim.py` (every
  primitive records again the same), `tools/replay_check.py` (make = export +
  replay for all 19 at the defaults and 7 branch cases), baseline unchanged

## P2 — Recipes and assemblies

- [x] 2.1 Recipes: fill a length (`spacing.py`, no slot limit), a series (`i`, `n`),
  pick by key, mirror and pair; live in view4d, compiled to slots and `Visibility`
  formulas in FreeCAD; `spacing()` the reference
  - [x] 2.1a Text in expressions, for keys: `<<…>>`, `+`, `==`/`!=`, `name[a:b]`,
    `name[k]`, `mod` (all FreeCAD's), and `len`, `count`, `repeat`, which FreeCAD
    hasn't: `expr.freecad(text, slots)` writes them out over a key's slots. Checked in
    FreeCAD after a save and reopen (`tools/expr_check.py`: 1473 agree), in
    `tests/test_expr.py`, and in view4d's reader (`tools/text_cases.py` into
    `cases.json`). FreeCAD slices only a name (`(key)[0:1]` fails) and gives `key[1:]`
    as empty: so the language slices names only, both ends written
  - [x] 2.1b Recipe documents (`.prim` version 2, `kind: recipe`): the primitives
    they use inside, `parts` (a primitive at bound values, mirrored or not, a colour),
    placed by `instance`, `row` (a key's letters end to end), `series`, `choose`,
    `group` and `move`. Fit lengths and keys are derived names. `primlib/recipe.py`
    (the class, its recorder, `layout` in plain Python: the reference), recipes
    `edge_fill` (a row whose key `spacing()`'s pattern makes: 85 layouts as
    `spacing()` gives them), `edge_run` (the original case's keyed run, its fallback key) and
    `support_pair` (mirror and pair). A part's own checks are the recipe's.
    `primlib export` and `check` take recipes
  - [x] 2.1c view4d reads recipes: each part built once at its values, placed.
    `tools/view4d_fixtures.py` writes the recipes and `recipes.json` (what `layout`
    places at the defaults and other values, the checks that fail); view4d places
    every part as `layout` does
  - [x] 2.1d The FreeCAD target compiles them (`primlib/recipe_freecad.py`,
    `make_recipe`): every name a cell (FreeCAD slices only a name), a master per part
    (mirrored by a Part::Mirroring), links per slot and letter with `Visibility` and
    placement formulas, a cell per row slot's start, a `Status` cell with every check,
    the parts' too. `tools/recipe_check.py`: built at the defaults, then the cells
    changed to other values and recomputed, saved and reopened: 21 layouts as `layout`
    gives them. FreeCAD can't parse conditionals nested ~57 deep (Status goes eight
    checks a cell) and left a cell stale that referred to one below it (the cells refer
    upwards). Turn angles are numbers there; a row or series inside a series isn't
    laid out there yet
- [x] 2.2 Assemblies: instances (primitive, recipe or assembly) with bound
  parameters, placements, colours, the print list and joints; the hybrid case as
  an assembly, rebuilt in FreeCAD with the same shapes
  - [x] 2.2a Assembly documents (`kind: assembly`): a recipe whose parts may be
    recipes or assemblies, a part may take some pieces of a compound (`pieces`: a
    hinge's `side_a`), parts marked to print, and a `joint` placement that turns what
    it holds about an axis by an angle expression (the lid). `layout` flattens it;
    view4d draws it
    - `primlib/assemblies/hinged_lid.py`, the example: two keyed edge runs, a hinge's
      side A with the lid run on a joint, side B and the pins with the base run.
      `leaf_parts` gives each primitive part by path; a recipe part to print prints
      all of it. view4d lays it out as `layout` does at every variant in
      `recipes.json`, and draws only the pieces a part takes
  - [x] 2.2b The FreeCAD target: nested recipes and assemblies, joints (an App::Part
    turned by formulas, as the original case's lid), the print list
    - A recipe part's cells and masters made once, its links laid out wherever it is
      placed (`lid_run/edge_1S`); a joint's App::Part turned by Roll/Pitch/Yaw and
      base formulas; a part of some pieces a Part::Compound of them (the hinge's two
      leaves sum to the whole); the print list a group of masters.
      `tools/recipe_check.py`: 28 layouts, hinged_lid's included, 0 differ
  - [x] 2.2c The hybrid case as an assembly (`primlib/assemblies/hybrid_case.py`):
    corners, panels and the keyed edges, against the parts measured from
    the original case's FreeCAD model (opened, never saved)
    - A `panel` primitive (a sheet cut to size, lying flat; the case turns it into
      its wall). `edge_run` passes box_edge's whole section and screws through, and
      takes `lead_gap` and `end_gap` (the Z runs end flush at the split); its
      defaults lay out as before. Everything above the split is on the `open`
      joint about the hinge line, at `-open_angle` as the original case's lid.
    - `tools/case_check.py`: built in FreeCAD and measured against a copy of the
      case (its rail off), by name, volume and placed bounds: 34 parts at the
      defaults and 50 with the lid open 60, other keys and length 400, 0 differ.
      view4d draws it in under a second
  - [x] 2.2d Its rail: sections by key, the notched and plain bottom edges, the ends
    - `rail_end`, a primitive: the original case's end piece (a notched box_edge fused to a
      topeak_rail tongue, the drop-on entry and screw rows cut), within 0.004 mm3 of
      the original's (its key widths rounded). It needed a `turn` operation (FORMAT.md),
      nested parts recorded in the outer names, and a fix to the FreeCAD target's
      `move` (it replaced an expression already on a base, not added to it: no
      primitive's geometry changed). `rail_run`, a recipe: keyed topeak_rail sections.
    - The case's bottom Y edges become plain, notched and end pieces while the rail
      shows; narrow, the rail drops and the notched pieces go; narrower, it's off.
      `tools/case_check.py`: 43 parts at the defaults, 61 open with other keys,
      34 rail off, 39 dropped, 0 differ
  - [x] 2.2e Its hinge row (T hinges, halves on the lid and the base), latches, and
    the lid on its joint; every shown part as the original case has it
    - `hinge_run`, a recipe: keyed hinges (S, M, L, F and the little T, its own pitch
      and side plates), each in two halves by `pieces`, side A's on a joint of its own
      that the case binds to its lid's angle. The latches are rotary_latch's base,
      knob and cap on the body and its lid plate on the lid.
    - `tools/case_check.py`: every part the original case shows, 57 at the defaults, 75 open
      with other keys (the hinges' too) and length 400, 48 rail off, 53 dropped,
      0 differ. Not yet: the original's tunable parts (odd lengths to print on their own)
      and its print list of whole hinges
- [x] 2.2f The case as published, v11 (BikeBox, 2026-12-15): `tools/case_check.py` now
  compares against `BikeBox.FCStd` at its sizes and keys (300 by 220 by 160, `'SMSFSMS`,
  `'TSMSFSMST`, the latches `length / 2` apart). The assembly's defaults stay the v10 box.
  Against v10 the latches no longer match: fc_lib's rotary_latch was reworked after v10
  was saved (plate 80 to 84 wide, `joint_y` 7.6 to 7.35), and primlib has the rework.
  - [x] 2.2f1 The hinge row holds 9 hinges (`hinge_run.slots`), as v11's: every hinge
    matches, the latches too; 7 parts differ at v11's values, all v11's new ones
  - [x] 2.2f2 The mounting plate (`rail_mount_plate`, `mount_on`) on the rail, centred, its
    flanges stepped down to pass under the plain bottom Y edges; matches v11 in every
    variant. Dropped, it has no step: v11's narrower step fell inside the slot's block and
    failed the plate's check. `recipe_freecad` now expands a part's formula default over
    its fixed values too (`boss_depth`, `=depth + plate_thickness`)
  - [x] 2.2f3 The shoulder strap's catches (`strap_on`): a `strap_anchor` on each end panel
    of the base, `strap_gap` under the split, its rail plate, housing and locked leaves
    placed. `tools/case_check.py` against v11: 100 parts at its values, 82 open with other
    keys and length 400, 90 rail off, 96 dropped, 0 differ
  - [x] 2.2f4 The tunable parts, printed on their own and not placed: an edge piece
    (`edge_odd`), a notched bottom Y edge piece (`notch_odd`), a rail section (`rail_odd`)
    and a T hinge (`hinge_odd`). `recipe_freecad` builds a part to print that is never
    placed at its values (it bound it to its defaults, as a hidden one).
    `tools/case_check.py` compares them with v11's Tunable parts too: 104 parts at its
    values, 86, 94 and 100 in the other variants, 0 differ
  - [x] 2.2f5 The print list: a part may print as other pieces of its compound than it
    takes (`prints`, FORMAT.md; Python, FreeCAD and Rust). Each hinge prints whole from
    its base half; the strap catch's housing with its web support and its leaves as laid
    out to print. `primlib print-check hybrid_case` at v11's values counts what v11's
    Print counts sheet does, all 28 kinds: 8 corners, 16 S, 8 M, the fits, the rail's
    pieces, the plate, 4 S, 2 M, 1 fit and 2 T hinges, the latches' 4 pieces twice, the
    catches' rail plates and housings twice and their leaves, a pair a catch

## P3 — Paths

Outlines that more than one primitive draws, declared once (`core.Path`,
`primlib/paths/`), in Python first: a primitive's points are what they were, so the
format and view4d don't change.

- [x] 3.1 The dovetail path: the rails' section, closed by a base (`base_width`,
  `base_height`), with an optional groove, offset by `grow` and `face` (tongue,
  slot, lead-ins). `tests/test_path.py`: number for
  number the outlines rail15, topeak_rail and both housings draw, with lead-ins,
  offsets and clearances. Its page, `primlib/paths/dovetail.html`, from
  `make_docs.py`, measured on the solids (width, depth, rounds, the slot g off the
  tongue everywhere, base included, the lead-in e inside it)
- [ ] 3.2 rail15, topeak_rail, both housings and rotary_latch draw the dovetail path;
  geometry unchanged (baseline, replay), view4d's fixtures regenerated
- [~] 3.3 In development: the twist lock (`twist_plug`, `twist_socket`, marked so on
  their pages) on a revolved dovetail: one clearance normal to every face,
  the width what calipers read (a geometry change: needs your go-ahead on the
  defaults)

view4d's side (reading `.prim`, the geometry kernel, time, the editor, print formats,
a slicer) is in view4d's `docs/PLAN.md`.

## R — primlib in Rust

The whole library in Rust: std only, plus termmd's crates (as view4d). The Rust core
comes first; FreeCAD last, since the Python covers FreeCAD meanwhile. Each step is
checked against the Python: a Rust primitive or recipe must write the same `.prim`
file, operation for operation, and build the same geometry (`freecad.json`, the
baseline, kept as test data).

- [x] R1 The crate: view4d's `view4d-prim` copied in as `prim/` (crate `primlib-prim`):
  the JSON reader, the expression language, recipe layout, profiles, text and the CSG
  meshes, with their tests and fixtures. A Cargo workspace at the root. view4d is left
  as it is; it switches to depending on primlib (a git dependency, as termmd's crates)
  once this is pushed. 49 tests pass, clippy and fmt clean
- [x] R2 The `.prim` writer (2026-11-18): `json::to_string` writes a value as Python's
  `json.dumps(v, ensure_ascii=False)` (floats as `repr`), and `dumps` lays a document
  out as `primlib/prim.py` does. The reader keeps whole numbers as `Json::Int`, so `1`
  and `1.0` write back as read. Every fixture reads and writes back byte for byte
  (`prim/tests/write.rs`)
- [x] R3 The Builder (2026-11-18): `primitive.rs`, the `Primitive` trait (params,
  fixed, derived, checks, build) with `grouped`, `merge_*`, `nested_checks` and the
  text helpers `expand`, `term`, `total` and `wall_profile`, each as the Python's,
  character for character; `record.rs`, the `Builder` with every operation of the
  record target (box, cylinder, cone, slot, sector, polygon, sphere, prism, loft,
  revolve, `revolved` for walls, loft_about, shapestring, extrude, array, grid, polar,
  choose, series, move, turn, extent, beyond, fuse, common, cut, compound, nested
  `part`) and `record()`, a primitive's document; `Path` and the `dovetail` path.
  Checked against the Python by `tools/rust_fixtures.py`: a test primitive using every
  operation writes the same `.prim` file, and the dovetail declares and draws the same
  (`prim/tests/builder.rs`). A primitive works constants out as the Python does
  (`1.0 / 2f64.sqrt()`, not `FRAC_1_SQRT_2`, a bit apart)
- [x] R4 The primitives (2026-11-18): all 21 that export, one file each in
  `prim/src/primitives/`, with `available()` and `get(key)`. Each writes the Python's
  `.prim` file byte for byte (`prim/tests/primitives.rs`, against `prim/tests/data`),
  and every primitive the Python exports has its Rust twin. `latch` doesn't export
  (it goes around the Builder)
- [x] R5 Recipes and assemblies (2026-11-18): `prim/src/composite.rs` (the `Composite`
  trait, `Placer`, `record_composite`), the five recipes in `prim/src/recipes/` and
  `hinged_lid` and `hybrid_case` in `prim/src/assemblies/`. Each writes the Python's
  `.prim` version 2 byte for byte, the documents it uses inside it
  (`prim/tests/composites.rs`); edge_fill lays out as `spacing` works it out.
  `add_spacing` (live sheet formulas) waits for the FreeCAD target
- [x] R6 The `primlib` binary (2026-11-18), crate `cli/`: `list`, `export` and `check`
  as the Python's (`export` byte for byte, at the defaults and at values,
  `cli/tests/cli.rs`), and `mesh` to binary STL or 3MF (`prim/src/mesh.rs`: a recipe's
  parts placed, mirrored and in pieces; 3MF an object per piece, named and coloured;
  `--print` the print list only). The CSG's T-junctions are welded, so every piece is
  closed (`prim/tests/mesh.rs`). The hybrid case meshes in about 9 s (release).
  `list` leaves out `latch`, which doesn't export
- [x] R7 Docs and checks, on Rust's own solids, in four steps:
  - [x] R7a The check tools (2026-11-18): `primlib baseline` (every primitive at its
    defaults: closed, pieces, volume, box; `--against FILE` exits 1 and lists what
    differs) and `primlib print-check KEY|FILE` (each printed part as modelled, bed at
    its lowest z: steepest overhang, size, volume, mass, time; PASS or FAIL). A
    recipe's printed parts are its print list, each once with its count (all its
    parts if none are on the list). Parts are checked as modelled: the `.prim` format
    has no print orientation yet
  - [x] R7b Page text and tables (2026-11-18): `primlib docs [DIR]` writes
    `index.html` and `primlib/primitives/<key>.html` (`cli/src/docs.rs`). The
    introduction, the parameter (grouped), fixed, derived and check tables and the
    index rows are the Python's byte for byte (`cli/tests/docs.rs`). A primitive's
    `//!` doc is its Python docstring, word for word, and its page's introduction
    (`Primitive::source`, `module_doc`). The header and Use section are the Rust
    files and the `primlib` commands; the FreeCAD objects note waits for R9
  - [x] R7c The drawings (2026-11-18), measured on the meshes (`cli/src/draw.rs`,
    `cli/src/figures.rs`): the dimensioned third angle views (sharp edges and outlines,
    hidden ones by depth), the plan view and sections, the revolved profile with its
    variants and mates, and the slide fits (sections rebuilt as lines and arcs, their
    clearances exact). A primitive declares what its page draws in `Primitive::page`
    (`Page`: views, fits, mates, variants, section_y), from the Python's class
    attributes. Against the Python's pages (`cli/tests/docs.rs`): the headings,
    captions, paragraphs, tables and every label on the drawings are the same; the
    fits list the same faces at the same clearances (numbered from another start; of
    equal least clearances, FreeCAD reports its own); a default section plane agrees
    to 0.01 (the hinge's and half support's meshes stand 0.006 and 0.003 past FreeCAD's
    box). Mesh triangles keep their face's normal (`mesh::watertight_faces`)
  - [x] R7d The path page and the rail spec pages (2026-11-18). `primlib docs` also
    writes `primlib/paths/dovetail.html` (`cli/src/path_page.rs`: the outline built
    three ways as a probe, tongue, slot and lead-in, measured on its section; a `Path`
    carries its `source`, whose `//!` doc is the Python docstring), the index's Paths
    table, and `rail15_spec.html` and `topeak_rail_spec.html` (`cli/src/spec.rs`,
    `cli/src/spec_topeak.rs`: the working, figures sliced from the solids, and the
    verification table). Measures are on sections rebuilt as lines and arcs, overlaps
    by the CSG; any row off its design by more than 0.0005 and `docs` stops, writing
    nothing more. Against the Python's pages (`cli/tests/docs.rs`): word for word, the
    measured column to 0.0005 (FreeCAD's points along a round fall up to 0.0004 short
    of its extent; the rebuilt arcs give it exactly)
  - [x] R7e The pages as Markdown, for GitHub (2026-12-02): `primlib markdown [DIR]`
    (`cli/src/markdown.rs`) writes each `.html` page as `.md` beside it, from the page
    itself, so the two say the same whichever generator wrote it; each drawing an
    `.svg` in `figures/`, with the page's palette (light and dark), a repeated
    attribute given once (XML) and a repeated style as a class. Links between pages go
    to the `.md`. `primlib docs` writes them too; `cli/tests/markdown.rs` fails while
    one is out of date (`--check`)
- [ ] R8 view4d depends on `primlib-prim`, and drops its copy. primlib stays off GitHub
  for now, so in two steps:
  - [x] R8a Locally (2026-11-18): on view4d's branch `primlib-prim` (never pushed),
    `view4d-model` has a path dependency on `../../primlib/prim` (the two cloned side by
    side), and view4d's own `prim` crate is gone. `primlib-prim` was already a superset
    (the same reader, CSG and recipes, with `Json::Int`; the same fixtures, in
    `prim/tests/data`), so nothing moved. view4d's tests, clippy and fmt pass
  - [ ] R8b When primlib is published (the user's call): the path dependency becomes a
    git dependency, and the branch merges into view4d's main and is pushed
- [x] R8c Faster builds (2026-11-18). Measured first: the hybrid case 11.4 s to mesh,
  `hinge_run` 6.3 s of it, its 273 mm fit hinge 2.9 s and built twice (for its base and
  lid parts), on one core of 12. Now `recipe::build_leaves` builds a primitive once per set
  of values and each part takes its pieces from that build, the distinct builds in
  parallel (`par::map`, std threads, each with a 256 MiB stack for the BSP's recursion);
  the meshing runs in parallel too. The welds use a fast hasher (`hash::FastMap`), and
  `watertight_faces` looks only in the neighbouring cells a vertex's tolerance reaches.
  Every primitive's and recipe's STL and 3MF are byte for byte as before, and
  `Solid::mesh` (view4d's) is the same for every primitive. `primlib mesh hybrid_case`
  11.4 s to about 4.5 s; view4d's build and draw of it 15.1 s to 7.2 s, its drawing
  1.8 s of that. (A narrower bucket search in `Solid::mesh` was tried and dropped: it left
  `twist_plug` with 103 open edges.) What is left is one part: the long fit hinge, 2.3 s
  to build, and in view4d its pieces' union 1.2 s and mesh 1.45 s after that
- [x] R8d Shallower BSP trees (2026-11-18). Measured: of the long hinge's 2.3 s build, 2.0 s
  was 58 unions, the slowest a 79,113-polygon solid with a 58-polygon one: its tree was
  built splitting on each node's first polygon, deep and lopsided. A node now takes, of 16
  of its polygons' planes, the one that cuts fewest of a sample of 128 and parts the rest
  most evenly (`csg::choose_plane`). Any of the planes gives a valid tree of the same
  surface, so the geometry is the same: every primitive's volume, bounds and solids as
  before, but `twist_plug`'s volume moves by 7e-6 (its mesh was already open; see TODO),
  and `stencil` is now closed; every recipe closed, as before. The long hinge builds in
  1.2 s of booleans, not 2.3. view4d meshes a part's pieces each on its own instead of
  joining them (they stand apart: a print-in-place hinge's pins and leaves; in the case,
  each union's volume is its pieces' sum). The hybrid case: `primlib mesh` 4.7 s to 3.6 s;
  view4d 7.2 s to 3.6 s. (Splitting only the faces near a cut was weighed and left: a BSP
  of part of a solid misclassifies where it has no faces, so it isn't exact)
- [ ] R9 The FreeCAD writer: `.prim` to `.FCStd` (a sheet of aliases, objects whose
  sizes are expressions over it, constrained sketches, recipes as links with
  `Visibility` formulas, each check a cell showing OK or FAIL), recomputed by stock
  FreeCAD. Tested first on one box bound to a sheet. Found (2026-11-19): FreeCAD
  opens a minimal `Document.xml` (the sheet's cells, each object's type, links and
  expressions; no saved shapes), filling the rest with its defaults, and builds
  whatever is marked `Touched="1"` on recompute, as its own files mark objects waiting
  for one. Each primitive is checked against the Python's FreeCAD target: the same
  objects, sheet and expressions, and after a recompute the same volume and bounds.
  In steps, by the operations each primitive uses:
  - [x] R9a The writer and the sheet (2026-11-19); boxes, cylinders, cones, spheres,
    sectors, polygons, beyond, booleans, compounds, move, turn, choose, series.
    `primlib fcstd KEY|F.prim [--set N=V] [--name NAME] -o F.FCStd` (`cli/src/fcstd.rs`,
    a stored zip in `cli/src/zip.rs`): the sheet laid out as `make` lays it out, each
    size the Python's expression (derived names written out, `xmin(@id)` as the
    object's `Shape.BoundBox.XMin`), a choice and a count fixed by the values when
    written, as the Python's; refused if a check fails. A `GuiDocument.xml` shows only
    the part (without one, FreeCAD's GUI hides everything it opens).
    `tools/fcstd_check.py` opens each file in FreeCAD and holds it to `make()` (or a
    `.prim` file to `replay()`): the same sheet, every object valid, the same solids,
    volume and bounds; and again after a parameter's cell changes by 5% in both, so
    the sizes are live. `panel` and `cli/tests/data/fcstd_ops.prim` (every operation
    above, and at values that take the other branches) agree
  - [x] R9b Sketches pinned to the sheet (2026-11-19): revolve, prism, loft, loft_about,
    as the Python's `pinned_sketch`: each vertex held by `a0`/`b0` (or `r0`/`z0`)
    constraints bound to its expressions, a vertex rounded by a tangent arc whose
    radius `fillet{k}` is bound, a round of 0 now a sharp corner, vertices that meet
    refused. Found: FreeCAD takes a sketch's placement from its saved shape when it
    opens a file, so with no shapes saved it is lost; each sketch out of the xy plane
    holds it by one `.Placement` expression, `placement(vector(…); rotation(…))`, base
    bound as before. Tangencies are written undecided (0) for the solver to settle
    from the geometry as drawn. `hole`, `pin`, `sleeve`, `sleeve_clearance`, `rail15`,
    `rail15_housing`, `topeak_rail_housing`, `rotary_latch`, the replay check's value
    cases and `cli/tests/data/fcstd_sketches.prim` agree with the Python's, before and
    after an edit
  - [x] R9c Draft arrays, text and extrude: every primitive (2026-11-19). An array is a
    fused Draft ortho or polar array (`use_link=False`) and a text a Draft ShapeString,
    as the Python's; extrude a `Part::Extrusion` along +z. Draft objects are Python
    objects of stock FreeCAD whose properties are added when they're made, not when a
    file is opened, so every one is written, from templates FreeCAD saved
    (`cli/src/draft/`), with the base linked, each array's placement list an empty
    file of its own, and an empty shape (with no shape Draft builds an array as soon
    as it is opened, before its base exists, and fails). All 21 primitives, the replay
    check's value cases and `cli/tests/data/fcstd_{ops,sketches,draft}.prim` agree with
    the Python's FreeCAD target, before and after an edit
  - [ ] R9d Recipes and assemblies: masters and links with live formulas
    (`recipe_freecad.py`), each check a cell
- [ ] R10 The FreeCAD wrapper: the addon that opens and imports `.prim` by calling
  `primlib`; its install script
- [ ] R11 The Python moves to `superseded/` (decided 2026-11-22: kept, not deleted): the
  package, tools, tests, FreeCAD toolbar and scripts, in one commit, out of the way of
  the Rust and no longer what FreeCAD loads; nothing new is written there

## G — Drawing on the GPU (with view4d)

Decided 2026-11-19. A `.prim` file is what the drawing app is given, and the app draws
the primitives. A size changed should redraw at once, not after seconds of booleans
(the hybrid case is 3.6 s, nearly all of it cutting meshes), and the CPU drawing stays,
to compare against.

The way: a primitive is leaf shapes, each placed by moves and turns, joined by
booleans. Most value changes only move, turn or scale a leaf; only the booleans need
new geometry. So for display the booleans are never built: the leaves are meshes on the
GPU, placed by their transforms as a game places its meshes, and the booleans are
resolved per pixel (image-space CSG: Goldfeather's method, or depth peeling). A leaf
with a shape of its own (a prism's profile, a loft, a revolve, text) is meshed alone,
cheap without booleans, and again only when its own values change. The CPU meshes stay
the truth for STL and 3MF, volumes, print checks and the baseline.

Weighed and left: distance fields ray-marched in a shader (lofts, `loft_about` and text
need approximations, a second geometry to keep in step with the meshes); building the
meshes on the GPU (not exact; maybe later); booleans themselves on the GPU (BSP doesn't
suit it).

- [x] G1 (2026-11-19) view4d draws meshes on the GPU (view4d's M4.1–4.2); the CPU
  rasterizer kept (`--cpu`, `g` live, `--png … --compare`). The hybrid case at
  1600×1200: 12 ms a frame against the CPU's 215 ms, 0.27% of pixels differing,
  all on edges between triangles
- [x] G2 (2026-11-19) `primlib-prim`: `Prim::tree` (`build/tree.rs`) gives a primitive
  at its values as shapes, each placed by an affine map, joined by union, intersection
  and subtraction never built. `move`, `turn`, `array` and `polar` are placements; every
  box is the one unit cube, scaled. `tests/tree.rs` holds all 21 to `build`: the same
  pieces by name, and 0 of 9,600 sample points inside one and outside the other.
  Recipes (their parts' placements) come with G4
- [x] G3 (2026-11-19) view4d: image-space CSG of that tree (view4d's M4.3). The example
  (chosen 2026-11-19): `view4d --tour`, the primitives one after the other, a size of
  each swept 70–130% while the eye goes round, every frame drawn from the leaves; `g`
  and `--compare` against the CPU meshes. All 21 agree with their CPU meshes (0.1% of
  pixels at most; the stencil's flush letters aside, where the CPU flickers).
  `Prim::tree` clips a tool far bigger than its base (a `beyond` cube) to the base, so
  rays end sooner. A frame at 1200×900 while a size changes: the hinge 11 ms to build
  its tree + 30 ms to draw, against 211 ms to build its mesh + 14 ms to draw; the
  rotary latch 12 + 37 against 393 + 19. Left for G4: the stencil's text is meshed
  every frame (143 ms); fewer passes and barriers a layer
- [x] G4 (2026-11-21) Every primitive and recipe; a value change moves leaves without rebuilding
  where it can
  - [x] G4a (2026-11-20) `primlib-prim`: `Recipe::tree` (`build/placed.rs`) gives a recipe
    at its values as placed pieces, each a primitive's tree mirrored, turned and moved as
    its part is placed, only the pieces a part takes. A primitive's tree is made once for
    each set of values (the hybrid case's 57 placed parts are 17 trees, 60 pieces, 1,240
    leaves). `tests/placed.rs` holds every recipe and assembly to `Document::meshes`: the
    same pieces in the same order, and 0 of 10,800 sample points inside one and outside
    the other
  - [x] G4b (2026-11-20) view4d draws recipes as booleans (view4d's M4.4): a piece of
    unions only is a plain mesh; the rest in batches of whole pieces within the GPU's
    limits (128 leaves, 32 pieces; the largest piece, the long hinge's side, is 101),
    neighbours together, each resolved and laid over the last by depth. The hybrid case:
    13 plain pieces, 47 with booleans in 11 batches, 0.03% of pixels off its CPU meshes.
    `view4d F.prim` draws so on the GPU, edges and the selected part over it
  - [x] G4c (2026-11-21) Speed. The hybrid case on the GPU: open 0.4 s, a value change
    about 0.1 s, a frame 54 ms; it was 3.5 s, 3.5 s and (the CPU) 150–170 ms. Left, if
    wanted: fewer layers (smaller batches, rays ended sooner)
    - [x] (2026-11-20) Each batch its own layers (view4d's stats pass): the hybrid case
      148 ms a frame at 800×600 to 64 ms, the CPU's 173 ms; the same pixels
    - [x] (2026-11-20) A value change builds no meshes: view4d, drawing booleans, makes
      only them when a file is read again (the case 150–220 ms, against 3.5 s for its
      parts); the parts when they're needed (the CPU, the wireframe, a click). It opens
      a recipe so too (the case's first frame 0.5 s); its parts, and so its edges, are
      then built in the background (2026-11-21)
    - [x] (2026-11-21) Only the trees whose values changed are made again
      (`Recipe::tree_reusing`; view4d keeps their meshes too): the case's length
      changed keeps 11 of its 17. A shape is kept once up to a move, and a clip made
      relative to what it cuts (`build/tree.rs`): the long hinge's 34 rings are one
      ring's shapes, 162 to 37, its tree 70 ms to 9. A value change is the booleans in
      25–40 ms (was 150–220) and a frame, about 0.1 s in all
    - [x] (2026-11-21) The stencil's text: in a tree, an extruded text is its outlines'
      prisms less their holes' (`text::prisms`), none of it built, a letter that comes
      again placed again. The stencil's tree and meshes 130 ms to 20, 96,000 triangles
      to 13,000; the same pixels on the GPU
    - [x] (2026-11-21) Fewer passes and layers (view4d): a layer is two passes, not
      three; a ray ends behind what is drawn already, batches nearest first. The
      case's frame 71 ms to 54 (the CPU's about 150), 29 layers at most to 20. Passes
      were not the cost: each layer draws all a batch's leaves again, so what is left
      is fewer layers (smaller batches, or ending rays sooner)

## F — The file names its definitions

- [x] F1 (2026-11-19) `.prim` version 3 (`prim/src/compact.rs`, FORMAT.md): a primitive
  is defined by the library (its code and page), so a file names it and its definition's
  version instead of carrying its operations. A primitive's file is its key, version and
  values; a recipe's or assembly's keeps its names, parts (bound by expressions) and
  placements, all parametric, with `uses` a version per definition. A reader expands
  it from its library and refuses a version it hasn't got. `primlib export` writes
  version 3; `--embed` the self-contained versions 1 and 2 (still byte for byte the
  Python's). The hybrid case: 276 KB to 29 KB, drawn the same in view4d
- [x] F2 (2026-11-19) A part takes the recipe's parameter of its name, unbound (version 3):
  the hybrid case's 153 binds like `"screw_r": "screw_r"` go, 29 KB to 25.5 KB; each
  part lists only its real relations. Its 22 derived names are all used
- [x] F3 (2026-11-19) A recipe's expression reads a part's own names: `rail_end.depth`,
  `hinges.F.face` (EXPRESSIONS.md). Only its profile, what the part doesn't bind, so
  it is known before the recipe's names; in FreeCAD written as its value. Python
  (`part_refs`, the reference) and Rust (`Recipe::refs`). The hybrid case's 7 copied
  values (`rail_w = 61.6`, `latch_joint = 7.6`, ...) now read its parts; its 77
  names come out bit for bit the same. `tools/recipe_check.py` now writes a formula
  default (`latch_spacing`'s `=length / 3`) over the recipe's aliases, as `make_recipe`
  does: it wrote it raw, so the case's Status failed in FreeCAD, before F3 as well. All
  45 layouts agree in FreeCAD
- [x] F4 (2026-11-23) `.prim` version 0.1 replaces version 3: a file is a part, its
  key, title and every parameter's plain value (a number or text, no formulas), for
  primitives, recipes and assemblies alike; how it is built is the library's
  definition. `primlib export` writes it (`--title`), `--embed` the definition
  (versions 1 and 2) as before. Version 3 is no longer read. The hybrid case: 25.5 KB
  to under 1 KB
- [x] F5 (2026-11-23) The basic solids as primitives, in Python and Rust, each with its
  page: `box`, `cylinder`, `cone`, `sphere`, `obround` (the format's slot; "slot" is the
  dovetail's female in the glossary) and `sector`. The polygon prism waits for a count
  of sides that is a parameter (the format has it a number). Each built in FreeCAD at
  its defaults and extremes: valid, one solid, the exact volume, replayed the same; the
  Rust writes the Python's definitions byte for byte. `pin`, `sleeve`,
  `sleeve_clearance`, `plate` and `hole` are no longer marked deprecated: primitives in
  their own right. `HingeTest.3mf` to `archive/`

- [x] F6 (2026-11-25) A recipe file (0.1, FORMAT.md "A recipe file"): a recipe of its own over the
  library's primitives, its values, names, parts and placements, without checks or definitions.
  `primlib export KEY --recipe` writes one, every nested recipe and assembly brought in
  (`prim/src/flat.rs`: names and parts by path, placements under a `move`), then tidied (names that
  repeat another or that nothing reads left out; a part takes the recipe's parameter of its name).
  The hybrid case: 7 parts over 3 levels to 53 primitive parts, 58 names, 89 placements, 268 lines.
  Every recipe and assembly reads back placing the same primitives at the same values and places
  (`tests/flat.rs`), and view4d draws the case from it the same. `primlib export` also writes a part
  file's values a line each, grouped as the definition's page
  - Not yet: Python reads it (FreeCAD); a parameter's formula default kept as a formula
- [ ] F7 (2026-11-25) Cylinder and cone take `start_angle` and `stop_angle` (0 and 360: whole),
  so either makes a sector; the Sector primitive is gone. Cone is the frustum, both diameters
  above 0, the top wider or narrower than the bottom. Both built as a revolve of their (r, z)
  outline, in Python and Rust. Box, cylinder, cone, sphere and obround: isometric dimensions,
  intros by origin, extents, printing; grouped on the index as Simple Mathematical Models

## C — Composites: their kinds, what is placed, FreeCAD kept parametric

Decided with the user 2026-11-24. **An assembly is a fixed set of parts, placed rigidly**
(turned, moved, mirrored, never scaled); its values can move its parts and turn its
joints, but never change how many there are or which. **A recipe's set of parts is
worked out from its values** (`row` by a key, `series`, `choose`). What decides the kind
is what the file has to work out again when a value changes, not the code that wrote it:
the hybrid case's turns, worked out in Rust from which edge of the box a part is on, are
fixed in the file, so they belong in an assembly. Rules that exist only because a
FreeCAD sheet can't grow and its hidden objects still recompute belong to the FreeCAD
target, not the format; **the FreeCAD file stays parametric**: every first order
parameter, changed on the sheet, lays out again on recompute, as Rust's layout does.

- [x] C1 (2026-11-24) `first_order` on a parameter (`.prim` definitions, written only
  when true): the parameters a user tailors a part with (`primlib-doc`'s class), declared as
  `first_order` (Python) and `with_first_order` (Rust), read back into `Param`. The
  hybrid case's 14 marked: its sizes, `open_angle`, `panel_t`, the six keys, `rail_on`,
  `latch_spacing` (to confirm). Fixtures regenerated: only `hybrid_case.prim` changed.
  The FreeCAD sheet lists them first, under "First order" (2026-11-24). Still to do:
  the docs pages' first order section reading them (TODO.md, Docs generator)
- [x] C2 (2026-11-24) `tools/recipe_check.py --first-order` also tries every first
  order parameter's values (`tools/first_order.py`: each key's letters alone and keys of
  2 to `slots` letters, the other side of an on / off, 45° and 90° for an angle, 0.75
  and 1.25 times a number) and, by hand, the values where what is placed changes (a
  width either side of `rail_dropped` and `rail_show`, the rail off with the lid open):
  76 for the hybrid case. At values the layout accepts, every object must recompute,
  hidden masters too. `--shard=K/N` splits a slow recipe's values over N runs (6 for the
  case, about 40 minutes niced). Before C3 the old check passed (45 layouts)
- [x] C3 (2026-11-24) The FreeCAD compiler guards what may be hidden: a part placed
  only under a `choose`, a row's letter or a series' slot gets a `{part}_shown` cell;
  while it is 0 its master is bound to its primitive's defaults and its checks (a
  recipe part's own too) don't count in Status. The case's `max(...; min_fit)` clamps
  are gone. All 7 recipes and assemblies, the case's 91 layouts, and after a save and
  reopen: none differ. (A guarded check is written `+(guard ? (test) : 0) > 0`:
  FreeCAD drops other parentheses when it saves, and `?:` then groups wrongly.) The
  keyed runs' "key is longer than 7 letters" checks are gone (2026-11-24): how long a
  key may be is FreeCAD's `slots`, which the compiler checks itself; `recipe_check`
  takes that refusal as the target's limit, not a difference
- [x] C4 (2026-11-24) Rust and the Python reference check and lay out only the parts
  placed (`failed_checks`, `layout`, `recipe_checks`); a part not placed isn't built,
  drawn or checked. `leaf_parts` and `leaves` still list every part with its values.
  (`primlib check --all-parts`, to see what a hidden part would fail, when it's wanted)
- [x] C5a (2026-11-24) The kind follows the rule, in Rust and Python, on writing and on
  reading: an assembly refuses `row`, `series` and `choose` ("an assembly's parts are
  fixed"); a recipe may hold recipes and assemblies, an assembly recipes. `support_pair`
  is an assembly (`assemblies/`), `hybrid_case_bottom` a recipe (`recipes/`, its rail's
  choices); the rest kept their kind. Fixtures: `support_pair.prim` and
  `hybrid_case.prim` (its bottom's kind) changed
- [x] C5b (2026-11-24) Placement by direction: `facing(z, x)` (Python `primlib.recipe`,
  Rust `composite`) gives the turns that point a part's own +z and +x along two of the
  box's directions, the first found of none, one or two quarter or half turns about x,
  y, z in that order, the same in both. The case's halves, its latches and the hinged
  lid are written in directions; the file still holds turns, so nothing a reader does
  changed. Every turn list came out as written but the hinged lid's hinge (`y 90, x 90`
  is found as `x 90, z 90`, the same rotation): only `hinged_lid.prim` changed
- [x] C6 (2026-11-24) The hybrid case split along its joint into two halves, each in
  its own frame from its floor, in Rust and the Python reference alike:
  `hybrid_case_bottom` (corners, bottom edges, lower Z edges, panels and the rail with
  its choices: a recipe since C5a) and
  `hybrid_case_top` (a fixed set: an assembly). `hybrid_case` holds the bottom, the top
  at `split_height` on the lid's joint with the latch lid plates, the hinge row and the
  latches, which cross the split. Each half binds the case's names (`height` from
  `split_height`, `key_z` from `key_z_lower` or `key_z_upper`); the case keeps its 14
  first-order params, the bottom has 9 and the top 7. New part paths (`Bottom/...`,
  `Top/...`); every part lands where it did (82 value sets, by name). FreeCAD: the
  case's 91 layouts, the halves and the other recipes (139 in all) 0 differ, saved and
  reopened. `tools/case_check.py` strips `Bottom/` and `Top/`; against the original
  model, its four variants 0 differ (57, 79, 48 and 53 parts)
- [ ] C7 Deferred (the user, 2026-11-24): every version stays as it is, the part file
  at 0.1, until the format is one the user is happy with; no version raised for
  `kind`'s new meaning. Then FORMAT.md's proposed section becomes the format
- R9d, the Rust FreeCAD writer for recipes and assemblies, is held to C2's check
