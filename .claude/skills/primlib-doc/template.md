# Documentation template

The sections of a primitive's page, in order, as the generators write them
(`make_docs.py`, `cli/src/docs.rs`). **The reference page is `hinge`**
(`primlib/primitives/hinge.py`, `hinge.html`): when in doubt, do what it does.
`plate` follows it for a simple part, `latch` for one of many parts. Every number is generated from the model,
at the defaults. A primitive's `<key>.doc.md` can change this layout, for that
primitive only.

Each section below says what the primitive declares for it, in Python (class
attributes) and in Rust (`Primitive::page`, a `Page`; the same values).

---

## 1. Introduction

The class docstring (Python) and the module's `//!` doc (Rust), **word for
word the same**, one paragraph per blank line:

- **A first paragraph, unlabelled:** what the primitive is and what it's for, in
  one to three sentences, with its overall sizes named (`length` by `width`).
  Where it has been printed or confirmed, say so here (hinge: "the hinge printed
  and confirmed for the hybrid case"). Nothing about how it got there.
- **Then labelled paragraphs**, each starting with a bold label (`**Frame:**`):
  - `**Frame:**` always, second: where the origin is and what x, y and z point
    along, and where the faces that matter sit (`docs/GLOSSARY.md`).
  - One per feature (hinge: `**Rings and pin:**`, `**Screws:**`,
    `**Chamfer:**`; plate: `**Holes:**`): how it is laid out, in the
    parameters' names, derived values with their expressions in brackets, the
    clearance and where it applies.
  - `**Build:**` where how it is built matters to a user (an array moved clear,
    a choice).
  - `**Print:**` how it sits on the bed and why it needs no supports, unless the
    first paragraph has said it (hinge: "Print in place, standing on end").
  - For several solids (`**Sides:**` on hinge): the solids' names
    (`{name}_side_a`, ...), so a project can place them apart.

Names in backticks become code on the page. No brands (primlib-prototype), no
history.

## 2. Isometric View

The whole primitive at its defaults, from front, right and above, the origin
marked, the axes beside it. Dimensioned with the **first order parameters**:
`iso` (Python) / `Page.iso` with `iso_dim(...)` (Rust). Drawn by the generator
whenever `views` is set. How to draw it: `primlib-drawing`.

For several parts, more isometric views can follow it, each of some parts
alone (rotary_latch: its two plates, which the knob hides; rail_catch: the
rail and the housing): `part_isos` / `Page.part_isos`, each (title, part
names as `section_cutaway_parts` names the solids, dimensions as `iso` has
them, and optionally a side).

Where a part's features face -z (rail_catch's rails, under their plate),
see it from below, z still up the page: `iso_side` / `Page.iso_side`, and
the side of a `part_isos` entry, "+x-y below" or "-x-y below".

## 3. 3rd Angle View

Front view, top view above it, right side view to its right, border, title
block with the approval and the projection symbol: `views` / `Page.views` with
`dim(...)`. Hidden edges dashed, centre lines on every round feature, by
themselves.

- **Every first order parameter that can be seen as a length is dimensioned**,
  once, on the view where it shows true. A count is shown by its pitch (hinge's
  `pitch`, plate's `pitch_x`, `pitch_y`), not by a note.
- A feature's sizes go where it meets a face (plate: the countersink's radius
  at the top face, the bore's at the bottom), and hidden features are measured
  on the view that shows them best (hinge: the screw, hidden, from the side).
- Names that don't fit are drawn as letters; the parameter reference gives
  each letter after the name.
- Look at the rendered page: no label over a line, no dimension on the wrong
  edge.

A variant that changes the shape (hole's plain, countersunk, counterbored) gets
its own drawing: `variant_views` and `variants`.

## 4. Parameter reference

Every parameter: name (with its drawing letter), default, note. **Grouped under
headings** where there are more than a handful: `params, groups = grouped(
("Main", ...), ("Rings and pin", ...))` (Python) / `grouped(&[("Main", &[...]),
...])` (Rust). Put the first order parameters first, in the first group. A
nested primitive's parameters (plate's holes) get their own group.

A fixed profile (`fixed`) gets "Fixed parameters" first, read only, and this
section is then "Variable parameters".

## 5. Section

Where the important faces are inside (a bore, a fit, a pin in its rings): an
isometric view, enlarged, with the front right quarter cut away and the cut
faces hatched. `shape_on_page = False`, `section_on_page = True`,
`section_cutaway = (x, y)` (expressions: cut away beyond x, in front of y),
through the feature's centre; `section_cutaway_parts` names each solid, in
order, for a primitive of several parts: solids of the same name are one part,
toned in one colour (up to six parts; latch's base is three solids, all
"base"). A slide
fit (`fits`) or a revolved part's mate (`mates`) gets its own section.

Leave out the plan view ("Shape"): `shape_on_page = False` on every page with
`views`.

## 6. Derived values

Name, expression, value at the defaults, note. Construction values that mean
nothing to a user (a nested primitive's profile corners) are left off:
`page_hidden` (plate and hole hide `r_b`, `z_a`, `z_b`). Keep the table
narrow enough to read without scrolling.

## 7. Valid range

The checks: the expression that must be over 0, and the message.

## 8. FreeCAD, prim format, In a recipe

Generated: how to call it, the part as a `.prim` file, the part in a recipe.
Nothing to declare.

## 9. Notes

Notes from review, each a paragraph: `review_notes` (hinge: a name to change).
Only when there are some.

## 10. Sign-off

Generated from `signoff.json`. Only the user signs off.

---

## Not on the page yet

The template once asked for these as sections of their own. The reference
page puts them in the introduction instead, so they stay there:

- the first order parameters: the isometric view's dimensions, and the first
  group of the parameter reference;
- the orientation (the frame): the `**Frame:**` paragraph;
- the print orientation: the first paragraph or `**Print:**`.

Still to come, for a primitive of several parts: a detail for each part (its
own isometric view and drawing).
