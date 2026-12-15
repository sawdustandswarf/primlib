---
name: primlib-doc
description: >
  How to document a primitive in primlib: one generated page per primitive
  (primlib/primitives/<key>.html, from make_docs.py
  and from cli/src/docs.rs, the same), describing only its current state, laid out as the
  reference page, hinge, is: an introduction with bold-labelled paragraphs (Frame, each
  feature, Print), the isometric view and the third angle drawing dimensioned with the
  first order parameters, the parameter reference grouped under headings, a section
  cutaway, derived values, valid range; with per-primitive overrides in <key>.doc.md.
  Use whenever a primitive's documentation is written, regenerated, reviewed or changed,
  and before handing a primitive over as done.
---

# Documenting a primitive

Every primitive has **one documentation page**, and it describes the primitive
**as it is now**. Read this whole skill, then the primitive's override file
(below), before writing or changing a page.

## Rules

1. **One page per primitive:** `primlib/primitives/<key>.html`, beside
   `<key>.py`. Everything about the primitive goes in that one page. Don't
   start a second page for the same primitive. The two spec pages
   (`rail15_spec.html`, `topeak_rail_spec.html`) are exceptions to fold in
   when their primitive is next documented, not patterns to copy.
2. **Current state only.** The page says what the primitive is, not how it got
   there. No history, no "was 25, now 35", no dropped options, no dates
   of changes. The record of how it developed belongs in git, `docs/PLAN.md`
   and the notes of the projects that use it. One **Status** line is allowed,
   because it is current: designed, printed, fits, or in use.
3. **Generated, never hand-edited.** `tools/run.sh make_docs.py` builds every
   page, and `index.html`, from the primitives; `primlib markdown` then writes
   each page as `<key>.md` beside it, its drawings in `figures/`, for GitHub to
   show (`primlib docs` does both). The `.md` is made from the `.html`, so it
   says the same; `cargo test -p primlib --test markdown` fails while one is
   out of date. Every number on the page comes
   from the model. The spec scripts (`make_rail15_spec.py`,
   `make_topeak_rail_spec.py`) also measure the real solids, and refuse to
   write if they disagree with the parameters.
4. **Follow the template** (`template.md` in this skill), unless the primitive's
   override file says otherwise. **`hinge` is the reference page**
   (`primlib/primitives/hinge.py` and `hinge.html`): a new or reworked page
   should read and look like it. `plate` is the same pattern for a simple
   part. Before writing a page, render hinge's and keep it beside yours.
5. **A third angle drawing is always there**, for the whole primitive and for
   each part of an assembly. No page is finished without it. How it is drawn
   (which way the views face, line types, dimensions, titles, the projection
   symbol) and the isometric view are in `primlib-drawing`.
6. **No brands or trademarks.** Don't name a brand, a trademark, or anything
   that could be linked to one company's products. Use the generic term (a
   sailboard, not a Windsurfer), unless the brand name has become the common
   word. Describe where an idea came from by the idea itself. The Topeak
   exception is in `primlib-prototype`.

## The importance of parameters

Not every parameter matters equally, and the documentation must say which
matter most. Each parameter belongs to one class:

| Class | What it is |
|---|---|
| **First order** | What a user tailors the part with: overall sizes, counts, the size of the thing it mates with or holds (hardware, panel thickness), and `clearance`. Few, and each one meaningful on its own. |
| **Second order** | The detail that shapes the part but rarely changes: chamfers, lead-ins, minimum walls, rib widths, a size offset. Defaults come from a print. |
| **Fixed** | Set by something outside the design (the profile of a rack the part fits, a hinge that has been confirmed). Read only. |
| **Derived** | Worked out from the others. Shown so they can be checked. |

The page shows the first order parameters first: they are the isometric view's
dimensions, they are dimensioned on the third angle drawing, and they open the
parameter reference, in its first group. Second order, fixed and derived values
come after them.

How each parameter's class is recorded in the code is a separate, open question.
Today `Param` has no class field, and primitives group their parameters by part
(`grouped(...)`) instead. Until that is settled:
- Decide the first order set for the primitive yourself, from the class above.
- Show it as hinge does (the isometric view, the drawing, the first group),
  and tell the author which set you chose, so they can confirm it.
- Don't change `core.py` or `make_docs.py` to store the class unless that work
  is asked for.

## Overrides for one primitive

The author can change the documentation of one primitive without changing this
skill. Their requests are kept in an override file beside the primitive:
`primlib/primitives/<key>.doc.md` (`stencil.doc.md` is one).

- **Read it first.** Where it disagrees with this skill or the template, the
  override wins, for that primitive only.
- **When the author asks for a change to one primitive's page,** record it
  there, in their words with the date, before regenerating. Don't edit this
  skill for a single primitive. If the same override keeps coming up across
  primitives, suggest moving it into the skill.
- It holds requests, not page text: sections to add, drop or reorder, which
  dimensions to show on a view, names to use, the first order set, extra notes.
  Text that should appear on the page word for word goes under a heading
  "Text", and the generator includes it.
- `override.md` in this skill is the starting layout for a new file.

## Writing a new page

Work in Python and Rust together: every setting is declared in both, the
same (`primlib/primitives/<key>.py` and `prim/src/primitives/<key>.rs`).

1. Read the primitive's code and docstring, and its override file if there is
   one. Render hinge's page (step 5) and read `hinge.py`'s class header: its
   docstring and its page settings are the pattern.
2. **The introduction:** rewrite the docstring as hinge's is: an unlabelled
   first paragraph (what it is, for what, its overall sizes, printed or
   confirmed where it has been), then bold-labelled paragraphs: `**Frame:**`,
   one per feature, `**Build:**` where it matters, `**Print:**` unless the
   first paragraph says how it prints. Copy it word for word into the Rust
   module's `//!` doc (the page test compares them).
3. **The page settings** (template.md, section by section):
   - `shape_on_page = False` (`fn shape_on_page` false in Rust);
   - `iso`: the first order parameters on the isometric view;
   - `views`: the third angle drawing, every first order length on it, counts
     by their pitch;
   - `params, groups = grouped(...)`: the parameter reference under headings,
     the first order group first (Rust: `grouped(&[...])`);
   - `section_on_page = True` and `section_cutaway = (x, y)` through the
     feature that matters (and `section_cutaway_parts` for several solids);
   - `page_hidden` for construction-only derived values;
   - `variants` and `variant_views`, `fits`, `mates` where they apply (see
     `primlib/core.py` and `Page` in `prim/src/primitive.rs`).
4. Generate it: `tools/run.sh make_docs.py <key>` for the page in the
   repository, then `cargo run --release -p primlib -- markdown` for its `.md`,
   and `cargo run --release -p primlib -- docs DIR` for Rust's. The
   two must say the same: compare their text (headings, paragraphs, tables)
   and run `cargo test -p primlib --test docs`. A change to `params` or
   `groups` changes the `.prim` file: regenerate the fixtures
   (`python3 tools/view4d_fixtures.py prim/tests/data`,
   `python3 tools/rust_fixtures.py prim/tests/builder`) and run every test.
5. **View the page as rendered**, never only its HTML or text, beside hinge's:
   draw it to an image and look at every figure and table, top to bottom, for
   example
   `chromium --headless --hide-scrollbars --window-size=1100,5200 --screenshot=page.png file://$PWD/primlib/primitives/<key>.html`
   (cut into parts to read). Faults in the drawings (lines drawn over each
   other, labels that collide, a dimension on the wrong edge, a dimension too
   small to read) only show this way. Make sure:
   - it has hinge's sections, in hinge's order (template.md), or the override
     drops one;
   - every first order parameter appears on the drawing;
   - the tables fit without scrolling;
   - no history crept in.
6. Tell the author what's on the page, the first order set you chose, what you
   saw wrong in the rendered page, and anything the template asks for that the
   generator can't draw yet.

## What the generator does today

`make_docs.py` (and `cli/src/docs.rs`, which writes the same page) gives each
primitive one page, and `index.html` lists them (with the paths). For
non-revolved primitives with `views`, it draws a shaded isometric view
(`iso_svg`) and a dimensioned third angle drawing (`views_svg`), both to
`primlib-drawing`, and the section cutaway (`cutaway_figure`). It also gives the
grouped parameter table with the drawings' letters, the derived values, the
checks, the FreeCAD, prim format and recipe sections, review notes and the
sign-off: everything on hinge's page.

Against the template it is still missing:
- a detail for each part of a primitive with several parts (its own isometric
  view and drawing);
- reading `<key>.doc.md`.

Adding these is generator work. Do it when asked, keep it general to every
primitive, keep Python and Rust the same, and keep pages of primitives that
don't use a new feature the same. Until then, say which sections are missing
whenever you report a page.
