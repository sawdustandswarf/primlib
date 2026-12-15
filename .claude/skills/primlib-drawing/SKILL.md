---
name: primlib-drawing
description: >
  The drafting standard for the drawings on primlib's primitive pages: the isometric view
  (just below the introduction, dimensioned with the first order parameters) and the third
  angle projection (front from -y, top above, right side to the right, per
  docs/GLOSSARY.md), drawn to ISO 128/129 practice: line types, centre lines on every round
  feature, dimensions labelled with the parameter's name or reference letter, ⌀ and R,
  view titles, border and title block with the projection symbol, and the parameter table
  under each drawing. Covers how a primitive declares its dimensions (`iso` and `views` in
  Python, `Page.iso` and `Page.views` in Rust) and where the generators draw them
  (make_docs.py, cli/src/figures.rs). Use whenever a drawing on a primitive's page is
  added, changed, reviewed or looks wrong, or a primitive's `iso` or `views` are written.
---

# Drawings: the isometric view and third angle projection

Every primitive page with a drawing has two:

1. **The isometric view**, just below the introduction. It shows the part at
   its defaults, dimensioned with its **first order parameters**, the most
   important ones (`primlib-doc`). Their table is directly under it.
2. **The third angle projection** under "Views". It dimensions every
   parameter the views can show. Their table is directly under it.

Both are drawn to one drafting standard, modelled on ISO 128 (lines) and
ISO 129 (dimensions). `primlib-doc` says what else is on the page.

## 1. The views

The views face the way `docs/GLOSSARY.md` defines the axes: x is length (left
to right), y is width (front to rear), z is height (up).

| View | Looks from | Across (u) | Up (v) | Placed |
|---|---|---|---|---|
| `front` | the front, -y | x | z | the reference view |
| `top` | above, +z | x | y (the rear at the top) | above the front view, in line with it |
| `side` | the right, +x | y (the front on the left) | z | to the right of the front view, in line with it |

- In third angle, each view is placed on the side it is seen from: the top above,
  the right side to the right.
- The views share one scale and stay in line.
- The primitive's frame is stated in its docstring (`primlib-primitive`), and the
  drawing follows it. Don't turn the drawing to suit a part.
- A path's page draws its outline alone, as the `side` view, with no border,
  titles or title block.

The **isometric view** looks from the front, right and above, so its three
visible faces are the front, the right side and the top. These are the same
faces the front, right side and top views show.

## 2. Lines and lettering

| Element | Drawn as |
|---|---|
| Visible edges | continuous, wide (1.6) |
| Hidden edges | dashed (6 2), narrow (0.8) |
| Centre lines | long dash, dot (16 2.5 1.5 2.5), narrow (0.6) |
| Dimension and extension lines | continuous, narrow (0.6) |
| Arrowheads | closed, filled, narrow (about 20°), 9 long |
| Lettering | one upright sans serif (`osifont`, ISO 3098 style, where installed), 11 high |
| View titles | bold capitals under each view: `FRONT VIEW`, `TOP VIEW`, `RIGHT SIDE VIEW` |

- Everything is the text colour (black on a light page). The only colour is
  the red of the origin (and the axes on the isometric view).
- Wide lines are twice the width of narrow ones (ISO 128).
- Projection lines between views are not drawn, as on a finished drawing.

## 3. Centre lines

They are drawn by themselves, from the model. Don't declare them.

- Every whole circle in the model (a hole's rim, a boss's or pin's end, a
  cylinder's faces) is a round feature. Circles on one axis are one feature.
- **Where the axis points at the viewer:** a centre cross through the circle,
  running past it by 6.
- **Where the axis lies across the view:** a centre line along the axis, over
  the feature's length and past it by 6. A single circle (a cone to a point)
  gets a line across the whole part.
- `mark` and `line` dimensions (section 5) add centre marks and lines that
  aren't round features: a hinge axis, a line of symmetry.

### The origin

Every view, the isometric views included, marks the origin with the **datum origin symbol** of ordinate
dimensioning: a circle 6 in radius quartered by a cross, the upper right and
lower left quarters filled, narrow (0.8), in the origin's red. It goes where
the origin projects in that view. It is drawn first, behind everything
else: the edges, centre lines and dimensions are drawn over it.
It is always shown; there is no setting to leave it out. It goes at the
primitive's origin, or where `page_origin` puts it on the page.

## 4. Dimensions

- **Label:** the parameter's name (`length`), or its **reference letter**
  (`A`) where the name doesn't fit along the dimension line. The value is not
  written on the drawing, nor in the table under it: the defaults are in
  the page's parameter table.
- **Letters:** each dimensioned parameter on the page gets one letter, A, B,
  C, ... (no I or O). The isometric view's parameters come first, then the
  views'. A parameter keeps its letter in both tables.
- **Diameters** are written `⌀ name` (or `⌀A`): any parameter whose name
  contains `diam`.
- **Radii** (an `a` dimension of a parameter whose name contains `radius`)
  are drawn with a leader: a line from the centre to the arc, an arrowhead on
  the arc, then out to a short shelf and `R name`.
- **Extension lines** start 2 off the part and run 3 past the dimension line.
- **Placement:**
  - The first row is 18 from the view, and each further row 18 further out.
  - Put dimensions outside the views, each on the view where the size is
    seen true, and once only.
  - Smaller dimensions go nearer the part. Lines don't cross.
- **Text** sits above its dimension line, along it. Vertical text reads from
  the right (bottom to top).
- **The table** under each drawing gives, for each dimensioned parameter:
  `ref`, `parameter`, `note`. No defaults: they are in the parameter table.

## 5. Declaring the dimensions

A primitive lists them once in Python and once in Rust, the same in both.

**Isometric view** (`iso` on the class; `Page.iso` with `iso_dim(...)` in
Rust): the first order parameters only. Each is `(p1, p2, side, at, label)`:
- the size runs from p1 to p2, model points as expressions;
- the dimension line is `at` rows off towards `side` (`"+x"`, `"-y"`, ...);
- extension lines run along `side`.

Measure along the model's axes, on edges that can be seen.

**Third angle views** (`views` on the class; `Page.views` with `dim(...)`):
`(view, kind, p1, p2, at, label)`.

| Kind | Measures | `at` |
|---|---|---|
| `u` | along the view's u, from p1 to p2 | rows out from the view: + below, - above |
| `v` | along the view's v | rows out: + left, - right |
| `a` | straight from p1 to p2 (a slanted size); a radius from its centre p1 to the arc p2, drawn as a leader | rows to the left of the line from p1 to p2; 0 on it |
| `angle` | the angle at p1 between the lines to the two points in p2 | the arc's radius, in rows |
| `mark` | a centre mark at p1 (no label) | – |
| `line` | a centre line from p1 to p2 (no label) | – |

The box is the plainest case:

```python
iso = (
    (("0", "0", "0"), ("length", "0", "0"), "-y", 1, "length"),        # front bottom edge
    (("length", "0", "0"), ("length", "width", "0"), "+x", 1, "width"),  # right bottom edge
    (("0", "0", "0"), ("0", "0", "height"), "-x", 1, "height"),        # front left edge
)
views = (
    ("front", "u", ("0", "0", "0"), ("length", "0", "0"), 1, "length"),  # below the front view
    ("front", "v", ("0", "0", "0"), ("0", "0", "height"), 1, "height"),  # left of it
    ("side", "u", ("0", "0", "0"), ("0", "width", "0"), 1, "width"),     # below the side view
)
```

Follow it for other parts: overall length on the front, overall height on the
front's left, overall width on the side.

## 6. The sheet

- **Border:** a rectangle round the views, 4 in from the edge.
- **Title block** in the border's lower right corner:
  - the part's title in bold capitals;
  - its key;
  - `DIMENSIONS IN mm`;
  - the third angle projection symbol, with `3rd ANGLE PROJECTION` under it.
- **The symbol:** a truncated cone's end view (two circles) on the left, and
  its side view on the right with the narrow end towards the circles, both on
  centre lines.
- **No scale is given:** the page is read on a screen.

## 7. Where it is drawn

| What | Python (`make_docs.py`) | Rust (`cli/src/`) |
|---|---|---|
| The views' axes | `VIEW_AXES`, `VIEW_TITLES` | `figures.rs` `VIEWS` |
| The third angle drawing | `views_svg`, `views_section` | `figures.rs` `views_svg`, `docs.rs` `views_section` |
| Centre lines | `centre_axes` (FreeCAD's circles) | `draw.rs` `circles` (the mesh's), `figures.rs` `centre_axes` |
| Labels and letters | `dim_label`, `letters_for`, `page_letters` | `figures.rs` `dim_label`, `letters_for`; `docs.rs` `page_letters` |
| Title block, symbol | `title_block`, `projection_symbol` | `figures.rs`, the same names |
| The isometric view | `iso_svg`, `iso_section` | `figures.rs` `iso_svg`, `docs.rs` `views_section` |
| Line types | `LINE_*`, `FONT`, `ROW` | `figures.rs`, the same names |

- The two must stay the same. `cli/tests/docs.rs` compares every heading,
  caption, table and label on the drawings, so a change to one is a change to
  both.
- After a change, regenerate (`tools/run.sh make_docs.py`) and run
  `cargo test -p primlib --test docs`.
- **Look at the result**, every time. Render a page with
  `chromium --headless --screenshot=out.png --window-size=900,1800 file://$PWD/primlib/primitives/<key>.html`
  and read the picture: crowded or crossing dimensions, text running off,
  labels on lines.

## Checklist for a drawing

- [ ] The isometric view is just below the introduction. Every first order
  parameter is dimensioned on it, and its table follows.
- [ ] The front view looks from -y. The top view is above it and the right side
  view to its right, all in line.
- [ ] Visible edges are wide, hidden ones dashed, and every round feature has
  its centre lines.
- [ ] Every parameter the views can show is dimensioned once, outside the
  views. Each label is its name or its letter, with `⌀` or `R` where it
  applies. Nothing crowds or crosses.
- [ ] Every view marks the origin with the datum origin symbol.
- [ ] The border and title block are there, with the projection symbol.
- [ ] Both tables give the ref, parameter and note, and no defaults.
- [ ] The Python and Rust pages agree (`cargo test -p primlib --test docs`).
