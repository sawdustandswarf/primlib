# TODO

Smaller open work. Milestones are in [docs/PLAN.md](docs/PLAN.md).

## 0.4: to do once the definitions are agreed (docs/PRIMITIVES.md, docs/OPERATIONS.md)

- [ ] Rename the combining operations in the node format: `fuse` → `union`, `cut` → `difference`, `common` → `intersection`. Node version 0.4 (docs/NODES.md, Versions): the reader reads 0.4, `node::upgrade` turns 0.3 files' ops into the new names, `primlib upgrade --write` rewrites every file in `~/Projects` (the old kept as `NAME.v0.3`), and `primlib.csg` writes the new names. `--legacy` keeps the old names for the Python and FreeCAD.
- [ ] Named points (docs/ASSEMBLIES.md, Named points): defined on an assembly or a primitive, read in expressions as `part.point.x`, and a placement that puts a point of its own on a part's point.
- [ ] Opacity (docs/ASSEMBLIES.md, Placing an assembly): per placement, 0 to 1, multiplied down, drawn by view4d and primcad, not exported.
- [ ] Inline assemblies used more than once (docs/ASSEMBLIES.md, Filed and inline assemblies): an inline assembly written once in a file and used by several of its parts at different values, without copying it. primcad to make and edit them.
- [ ] Words: "composite" becomes "assembly" in the code, CLI (`primlib list`) and primcad; "recipe" goes.

## Rust: next session (plan R in docs/PLAN.md)

primlib is to be **Rust only**. The Python is a mistake of the copy from fc_lib and stays only as the reference until Rust replaces it. The one exception is the FreeCAD wrapper (R10). R1 is done (2026-11-18): `prim/` is the crate `primlib-prim`, copied from view4d's `view4d-prim`; 49 tests pass, clippy and fmt clean.

- [x] Commit R1 and R2 (2026-11-18)
- [x] Settled with the user (2026-11-18): commit after each R step, as view4d does (`AGENTS.md`, Rules)
- [x] R2, the `.prim` writer (2026-11-18): `primlib_prim::dumps` and `json::to_string`; every file in `prim/tests/data` reads and writes back byte for byte.
- [x] R3, the Builder (2026-11-18): `primlib_prim::primitive`, `record`, `paths::dovetail`
- [x] R4, the primitives (2026-11-18): all 21 that export, in `prim/src/primitives/<key>.rs`, each writing the Python's `.prim` file byte for byte
- [x] R5, recipes and assemblies (2026-11-18): `spacing`, the five recipes, `hinged_lid` and `hybrid_case`, each writing the Python's `.prim` version 2 byte for byte
- [x] R6, the `primlib` binary (2026-11-18): `list`, `export`, `check` as the Python's; `mesh` to closed STL or 3MF
- [x] R7a, the check tools (2026-11-18): `primlib baseline [--against F]` and `primlib print-check`
- [x] R7b, page text and tables (2026-11-18): `primlib docs [DIR]`, the Python's text and tables byte for byte
- [x] R7c, the drawings (2026-11-18): third angle views, plans, sections, profiles, fits, checked against the Python's pages
- [x] R7d, the path page and the rail spec pages (2026-11-18): `dovetail.html`, `rail15_spec.html`, `topeak_rail_spec.html`, refusing to write if the solids disagree
- [ ] Order: the Rust core first (R2–R7); FreeCAD last (R9 writer, R10 FreeCAD wrapper), since the Python covers FreeCAD meanwhile
- [x] R8a (2026-11-18): view4d's local branch `primlib-prim` reads `.prim` with `primlib-prim` by path; view4d-prim gone
- [x] R8c, faster builds (2026-11-18): one build per primitive and values, in parallel, a fast hasher; the hybrid case 11.4 s to about 4.5 s, view4d's 15.1 s to 7.2 s
- [x] R8d (2026-11-18): BSP planes chosen to cut least and balance; view4d meshes pieces apart. The case: primlib 3.6 s, view4d 3.6 s
- [ ] `twist_plug` (alpha, later) isn't closed (20 open edges, 24 before R8d): on z = 0, vertices from split pieces land about 2e-5 mm apart, past the weld's 1e-5. Fix in the splitting or the weld, then hold every primitive closed in the tests
- [ ] R8b, when the user decides to publish primlib: a git dependency, the branch merged into view4d's main. Until then nothing is pushed
- [x] R9a (2026-11-19): `primlib fcstd` writes a primitive of boxes, rounds, booleans, moves, turns, choices and series for stock FreeCAD; `panel` and the test file agree with the Python's FreeCAD target, before and after a cell is edited
- [x] R9b (2026-11-19): sketches pinned to the sheet (revolve, prism, loft, loft_about); 9 primitives agree with the Python's FreeCAD target
- [x] R9c (2026-11-19): Draft arrays, text and extrude; every primitive written for FreeCAD agrees with the Python's
- [ ] (parked) `stencil` written by `primlib fcstd` builds right in `freecadcmd` (volume, sheet, edits agree), but an offscreen FreeCAD GUI run that opens it and saves a picture produced none, cause not looked into (a GUI problem with the ShapeString's view, or the script)
- [ ] (parked 2026-11-19) R9d recipes and assemblies: masters and links with live formulas, each check a cell
- [ ] The FreeCAD checks run as a tool, `tools/run.sh tools/fcstd_check.py`, not in `cargo test` (that would need FreeCAD installed): confirm with the user that's how they want it
- [x] (2026-11-24) Add "FreeCAD wrapper" to `docs/GLOSSARY.md`: the FreeCAD addon that imports `.prim` files by calling the `primlib` binary, with no geometry or format logic of its own

## Screw hole: the code after the document (2026-11-25)

Once the user has finished hole's page and signed it off, make the code match it, and fix everything that breaks. Until then hole's page runs ahead of the code through page-only settings in `hole.py` (`page_names`, `page_notes`, `page_origin`, `page_hidden`); each comes out as the code catches up.

- [ ] Rename `thickness` to `depth` in hole (Python and Rust), with the note "how deep the hole goes, through the object it's cut from"; take out `page_names` and that `page_notes` entry
- [ ] The note for `over`: "a kludge for cleaner cutting in CSG tools: the ends reach past both faces, never on them, so the cut is always valid; the extra length cuts nothing"; take out its `page_notes` entry
- [ ] Move the origin to where the head seats: the top face for none, plain and countersunk, the counterbore floor for counterbored; redo `r_b`, `z_a` and `z_b` from the new origin; take out `page_origin` and `page_hidden`
- [ ] Fix every user of hole for the rename and the new origin, checking each builds the same solid as before: `plate` (shares `thickness` by name; place its holes at the top face, or the counterbore floor), `box_edge`, `support`, `topeak_rail`, in Python and Rust
- [ ] Recipes, assemblies and `.prim` files that place a hole: move them by the same amounts
- [ ] Regenerate the fixtures (`tools/rust_fixtures.py`, `tools/view4d_fixtures.py`, the FreeCAD baseline) and run the tests
- [x] (2026-11-25) Rust page generator up to date with `make_docs.py`: decimal-aligned tables, the new headings, letters in the tables, the sector drawing, per-variant drawings, the datum origin symbol, the page-only settings, the title block's approval, the prim format and recipe sections, sign-off (`cli/src/signoff.rs`, its own SHA-256) and the grouped index; `pages_say_what_the_python_pages_say` passes. Sign-off isn't compared: each generator fingerprints its own page's bytes, so a page signed off as the Python wrote it shows on the Rust page as changed since. Keep the two in step as hole's page changes
- [ ] primlib's version to 0.1.1 with this change (the user, 2026-11-25): `primlib/__init__.py` and the workspace `Cargo.toml`; the part file format stays at 0.1 (PLAN C7). Sign-offs from then on record v0.1.1
- [ ] The isometric view's caption still says "the origin ringed" (`iso_section`, Python and Rust); the origin is now the datum origin symbol, drawn first. Change it to "marked" when every page is rebuilt, since it changes every page's text
- [ ] The datum origin symbol is now always drawn (2026-11-25); each page gets it when next rebuilt, one at a time, and its drawing needs signing off again

## Dual hinge (2026-12-18)

`hinge`'s `axis_spacing`: over 0, two hinges joined in the middle by a `link` (Python and Rust; the baseline unchanged at the defaults).

- [ ] Regenerate hinge's page where FreeCAD is installed: `tools/run.sh make_docs.py hinge`, then `primlib markdown`; `cli/tests/docs.rs` fails until then. Then sign it off again
- [ ] Build a dual in FreeCAD (`primlib.make("hinge", doc, "H", axis_spacing=30)`): no invalid objects, four pieces, none meeting; `tools/run.sh tools/replay_check.py` and `tools/recipe_check.py`
- [ ] Drawings for the dual: `axis_spacing` and the link dimensioned (the page draws the defaults, the single hinge)
- [x] Motion (2026-12-18, Rust meshes, `common` of turned pieces): at 32 (`flip_spacing`) each axis turns past 180° alone, and every pair of turns up to 270° in all is clear; at 30 one axis alone stops at 176° (side A's leaf on the far axis's rings), and 90° + 90° is clear
- [ ] Print test a dual at `flip_spacing`
- [ ] The dual is chosen when the hinge is built (`choose`): in FreeCAD, rebuild after changing `axis_spacing` between 0 and over 0

## Panel

Sheet stock, cut rather than printed. Used for the hybrid case's floor, side and front panels (Python and Rust).

- [ ] An optional direction: the axis its thickness lies along
- [ ] Other properties of a cut part, to be decided

## Publishing

- [ ] Turn on GitHub Pages (from `main`, the root folder) so the reference pages are at `sawdustandswarf.github.io/primlib/`
- [ ] On GitHub, check the README and the Pages site: the warning boxes and the links between pages

## Docs generator

What `make_docs.py` is still missing against the page template (`.claude/skills/primlib-doc/template.md`):

- [x] an isometric view
- [x] (2026-11-28) the template is now hinge's page (primlib-doc `template.md`): the first order parameters, the frame and the print orientation go in the introduction, the drawings and the parameter reference's first group, not sections of their own; `plate` reworked to it
- [ ] the other pages to hinge's pattern (bold-labelled introduction, grouped parameters, section cutaway), page by page (each needs signing off again); latch done (2026-11-28)
- [ ] a detail for each part of a primitive with several parts
- [ ] reading `<key>.doc.md` overrides

## termmd scenes

- [ ] A check that no parameter is named one of termmd's scene keys (`space id def at turns normal spin parent colour hide pick tag m`; termmd docs/SCENE.md, "Reserved keys")
