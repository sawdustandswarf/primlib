# AGENTS.md

Guidance for AI coding assistants (and people) working in this repository.

## What this is

primlib is a library of parametric primitives for 3D-printed parts. Each primitive is one general part (a hinge, a rail, a latch, a box edge) whose sizes are expressions over named parameters. It has two targets:

- **FreeCAD 1.1:** primitives are built from spreadsheet aliases, and the folder installs as a FreeCAD add-on (`./install.sh` links `~/.local/share/FreeCAD/v1-1/Mod/primlib` here).
- **A file format:** any primitive exports as a `.prim` file (JSON, `docs/FORMAT.md`) that other programs can build without FreeCAD. view4d (https://github.com/sawdustandswarf/view4d) reads it with this repository's own `primlib-prim` crate.

## Commands

primlib is moving to Rust (`docs/PLAN.md`, R). The Rust workspace is at the root; std only, plus termmd's crates:

```bash
cargo test --workspace                 # primlib-prim (the .prim reader and writer, meshes) and the primlib binary
cargo run --release -p primlib -- list                       # what exports as .prim
cargo run --release -p primlib -- export KEY [--set N=V] [--title T] [--embed] [-o F.prim]   # the part, version 0.1; --embed writes the definition
cargo run --release -p primlib -- check F.prim [--set N=V]
cargo run --release -p primlib -- mesh KEY|F.prim [--set N=V] [--print] -o F.stl|F.3mf
cargo run --release -p primlib -- baseline -o before.json     # every primitive at its defaults
cargo run --release -p primlib -- baseline --against before.json
cargo run --release -p primlib -- print-check KEY|F.prim [--max-overhang 45]
cargo run --release -p primlib -- docs DIR                    # every page: primitives, paths, rail specs, index.html
cargo run --release -p primlib -- fcstd KEY|F.prim [--set N=V] [--name NAME] -o F.FCStd   # for stock FreeCAD (a primitive; recipes come in R9d)
cargo clippy --workspace --all-targets
cargo fmt --all
python3 tools/view4d_fixtures.py prim/tests/data   # regenerate its test data from the Python reference
python3 tools/rust_fixtures.py prim/tests/builder  # the Builder's test data: every operation, the dovetail, exports at values
```

The Python, the reference until Rust replaces it:

```bash
python3 -m unittest discover tests     # plain Python, no FreeCAD needed
python3 -m primlib list                # what exports as .prim
python3 primlib/csg.py                 # primlib.csg's self-test: scriptable CSG for parts outside the library, written as .prim and meshed by primlib (the primcad-modelling skill)
tools/run.sh make_docs.py              # regenerate every primitive's .html and index.html, after any change
tools/run.sh make_docs.py box          # only the pages named (and index.html)
cargo run --release -p primlib -- markdown   # then: each page as .md for GitHub, its drawings in figures/ (primlib docs does this itself)
python3 tools/signoff.py               # every page's sign-off; `signoff.py box` signs off box (the user does this, not an agent)
tools/run.sh make_rail15_spec.py       # rail15_spec.html: measures the solids, won't write if they disagree
tools/run.sh make_topeak_rail_spec.py  # topeak_rail_spec.html, likewise
tools/run.sh tools/baseline.py         # every primitive at its defaults, to $BASELINE_OUT or baseline.json
python3 tools/baseline_diff.py before.json after.json
tools/run.sh tools/record_check.py     # which primitives record (build only through Builder)
tools/run.sh tools/expr_check.py       # the expression language agrees with FreeCAD
tools/run.sh tools/replay_check.py     # a .prim file builds the same as make()
tools/run.sh tools/fcstd_check.py [KEY|F.prim ...]  # primlib fcstd's file, opened in FreeCAD, builds the same as make() (or replay())
tools/run.sh tools/recipe_check.py     # recipes and assemblies compiled for FreeCAD
python3 tools/check_portable.py F.FCStd  # outside code a saved file needs (stock FreeCAD only?)
FILE=F.FCStd GROUP=Print tools/run.sh tools/print_check.py  # each part on the bed: overhang, volume, time
```

**Run FreeCAD scripts with `tools/run.sh`, never `freecadcmd SCRIPT`.** freecadcmd loads a script by its module name with FreeCAD's add-on folders first on the path, so another installed add-on with a script of the same name (`make_docs.py`) would run instead. `tools/run.sh` runs the file itself.

**Proving geometry unchanged:** `tools/baseline.py` records validity, solids, volume and bounding box for every primitive at its defaults. A change that should leave geometry alone (a refactor, a new target) must leave the baseline unchanged. Compare against the last commit (for example `git archive HEAD primlib` into a scratch folder).

**view4d reads with this crate:** view4d's `view4d-model` depends on `primlib-prim` by path (`../../primlib/prim`; R8a). After a change to the expressions, the format or a primitive's operation tree, regenerate the test data and run view4d's tests too, with view4d cloned beside this repository:

```bash
python3 tools/view4d_fixtures.py prim/tests/data
(cd ../view4d && cargo test --workspace)
```

**Published** (0.2, 2026-12-02), with view4d's `primlib-prim` branch as its main. The dependency stays a path one until R8b.

## How it fits together

- `primlib/core.py`:
  - `Primitive`, the base class, declares `params` (`Param` name, default, note), `derived`, `checks` (expressions that must be over 0), and optionally `fixed` parameters (read only).
  - `Primitive.make(doc, name, sheet=, prefix=, bind=)` writes a sheet row for each parameter not in `bind`, checks, and builds.
  - `Revolved` primitives give `walls()`, a profile that becomes a sketch fully constrained to the sheet and is revolved.
  - `Machined` primitives give `body(b)`, which returns a body and its cut tools, made with `Builder`.
  - `Builder` makes bound boxes, cylinders, cones, sectors, polygon prisms, sketch prisms, ruled lofts, revolves, arrays and grids, moves, nested primitives (`part`), booleans and `beyond` cuts, each size an expression over the primitive's names. A choice between shapes is `b.choose(guard, a, b)` and a counted run `b.series(suffix, count, make)`; a rounded vertex whose radius is 0 or less is sharp.
  - `Builder(doc, ...)` picks a target in `primlib/targets/` by what `doc` is: `freecad.py` binds each size to the sheet; `record.py` keeps the operations as a tree for a file.
- **Build only through `Builder`:** no `doc.addObject`, `b.add`/`b.bind` or `value(...)` on the way, or the primitive can't be recorded.
- **Expressions** are the language in `docs/EXPRESSIONS.md` (`primlib/expr.py`): use nothing outside it.
- **`core` loads without FreeCAD** (for export): keep FreeCAD imports inside functions elsewhere.
- Values are plain numbers in the library. A project sheet in mm binds them as `Alias / 1 mm`.
- `primlib/primitives/<key>.py`: one primitive class per file, with its generated `<key>.html` beside it. An optional `<key>.doc.md` holds overrides for that page (first order parameters, wording), each with its date.
- `primlib/paths/<key>.py`: a `Path` (in `core.py`) is an outline more than one primitive draws, declared once. `dovetail` is the rails' section; `tests/test_path.py` holds it to the rails' outlines.
- `primlib.make(key, doc, name, ...)` is the entry point. `primlib/spacing.py` lays pieces along a length as live sheet formulas.
- **Recipes** (`primlib/recipe.py`, `primlib/recipes/`) place primitives as parts: a row by key, a series, a choice. They export as `.prim` version 2. In FreeCAD, `primlib/recipe_freecad.py` compiles them to masters and links with live formulas.
- **Assemblies** (`primlib/assemblies/`) take recipes as parts, with pieces of a compound, the print list and joints. `hybrid_case` is the worked example, a plywood case with printed edges, hinges and latches. `tools/case_check.py CASE.FCStd` compares it part by part with the original FreeCAD model of that case (not in this repository).
- `primlib/gui.py` and `InitGui.py` are the FreeCAD toolbar.

## Docs map

| Read | For |
|---|---|
| `README.md` | what each primitive does, using the library, adding a primitive |
| `docs/GLOSSARY.md` | the frame (axes and angles) and the words for sizes and shapes; **names follow it** |
| `docs/EXPRESSIONS.md` | the expression language |
| `docs/FORMAT.md` | the `.prim` file format |
| `docs/PLAN.md` | what is done and what is next |
| `TODO.md` | smaller open work, as a checklist |
| `index.html`, `primlib/primitives/*.html` | generated reference pages (also on GitHub Pages) |

## Skills

Step-by-step guides for the work here, in `.claude/skills/<name>/SKILL.md`. Claude Code loads them by itself; any other agent should read the one for its step.

| Skill | When |
|---|---|
| `primlib-prototype` | first, for any new part or feature: new prototype or not, the rules every printed part keeps, the check tools |
| `primlib-primitive` | writing or changing a primitive, and the project script around it |
| `primlib-doc` | a primitive's generated page: the template and `<key>.doc.md` overrides |
| `primlib-drawing` | the drawings on a page: third angle projection and the isometric view, drawn one way everywhere |
| `primlib-composite` | recipes and assemblies: primitives placed together, compiled for FreeCAD |
| `primlib-configurator` | a dialog in FreeCAD to configure a composite (draft) |

## Rules

- **Names follow `docs/GLOSSARY.md`:** x length (left to right), y width (front to rear), z height (up), right-handed; angles in degrees, positive anticlockwise by the right-hand rule; a path's (u, v) is width and height; depth only for how far something goes into a face. Older names that differ keep their meaning.
- **No brands or trademarks** in names, code, comments, sheets, file names or documentation. Use the generic term (a sailboard, not a Windsurfer) unless the brand name has become the common word. The one exception is Topeak, and only in the prototype's name (`topeak_rail`, `topeak_rail_housing`) and in documentation where it refers to the rack system the rail fits.
- **General purpose:** one general `Primitive` per file. Shared building blocks go in `core.py`; anything specific to one design stays in the project that uses it.
- **Docs are generated:** run `tools/run.sh make_docs.py` after a change, then `primlib markdown` (its `.md` and `figures/`, which GitHub shows; a test fails while they are out of date). Never edit the `.html` or `.md` by hand.
- **Sign-off:** `signoff.json` records who signed off each page's document and drawing, when, and a fingerprint of what they signed. A page or drawing that changes afterwards shows as changed, on the page, in the title block (NOT APPROVED) and on the index, until signed off again. Only the user signs off: never write to `signoff.json`.
- **Saved files need no outside code.** A primitive's result must be plain FreeCAD objects (Part, PartDesign, Sketcher, Spreadsheet, Draft), so the file recomputes in stock FreeCAD.
  - Build small chamfers into the shape: lofts through inset sections, or `Builder.beyond` cuts, as `box_edge` and `box_corner` do.
  - Never use `Part::Chamfer` on edges picked by number, and no `Part::FeaturePython`.
- **Tolerances:**
  - One `clearance`, normal to every surface: the female part is the male grown by it, and rounds stay concentric.
  - A size offset (such as `printer_width_offset`) only where absolute size is critical, kept apart from the clearance.
- **Fixed profiles:** `topeak_rail` fits a real rack; `rail15` is the library's own fixed 15.00 rail. Keep them separate, and don't change their fixed parameters.
- **Keep the defaults stable.** Printed parts depend on them, so a new option must default to the old geometry. Prove it with the baseline.
- **Commits:** only when asked, with one standing exception: each finished step of the Rust plan (`docs/PLAN.md`, R) is committed when it is done, tests, clippy and fmt clean.
