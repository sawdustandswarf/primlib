"""RAIL CATCH -- parallel dovetail rails on a screwed plate, a housing that slides on and is held by leaf springs.

strap_anchor builds on it: the same catch, a webbing plate on the housing's back."""

import math

from primlib.core import Builder, Param, Primitive, grouped
from primlib.primitives.rail_dovetail import RailDovetail
from primlib.primitives.rail_dovetail_housing import RailDovetailHousing

FIRST = (
    Param("rail_width", "8", "each rail's width, between the tangents to its tip radii (rail_dovetail)"),
    Param("rail_count", "4", "rails side by side, each with its own slot (rebuild after changing)"),
    Param("length", "31", "rail length, x: the housing's open end at x = 0, its end wall past x = length"),
)
FIT = (
    Param("clearance", "0.3", "every gap between the rails and the housing, normal to the faces"),
    Param("leaf_clearance", "0.3", "every gap round the leaves (chamber, window, recess)"),
    Param("preload", "0.3", "the leaf still pressing in the recess, locked"),
)
RAIL = (
    Param("rail_depth", "4", "rail depth, root to tip"),
    Param("lead", "0.8", "45 deg lead-ins at the rails' ends"),
    Param("slot_lead", "0.9", "45 deg lead-ins at the slots' ends, a wider mouth for entry"),
    Param("detent_x", "=length / 2", "the recesses and the leaves' middles, x"),
    Param("recess_depth", "1", "recess depth into the plate's face beside the outer rails (the leaves' notches)"),
    Param("screws_per_end", "2", "screws in from each end of each rail, up its centre, mirrored about its "
                                 "middle (rebuild after changing)"),
    Param("screw_edge", "3.8", "the end screws' centres, x in from the rail's ends"),
    Param("screw_l", "12", "countersunk wood screws, from the rail's tip face into the panel"),
    Param("tip_min", "1", "the screw's tip short of the panel's far face, at least"),
    Param("ply", "6.5", "the panel the plate is screwed to"),
    Param("clear_d", "3", "the clearance hole through the rail (the screw clamps, its thread is in the panel)"),
    Param("head_d", "5.6", "the countersink at the tip face, 90 deg"),
    Param("head_sink", "0.3", "the head's top below the tip face, so the housing and the leaf slide over"),
    Param("rail_base", "=max(1; screw_l + head_sink - rail_depth - ply + tip_min)",
          "the plate joining the rails, root to the mounting face: thick enough that the screw stops "
          "tip_min short of the panel's far face, at least 1"),
)
HOUSING = (
    Param("end_wall", "4", "the end wall closing the housing at x = length"),
    Param("wall", "4.7", "housing walls between the slots"),
    Param("catch_wall", "2", "housing wall between the outer slot and its leaf's chamber"),
    Param("side_wall", "2", "housing wall outside each leaf's chamber"),
    Param("chamfer", "1", "45 deg chamfer on the housing's outside edges"),
    Param("skin", "3", "housing behind the slots' floors"),
)
SPRING = (
    Param("spring_l", "22", "leaf length along it (flat), x"),
    Param("spring_w", "4.4", "leaf width, y"),
    Param("spring_t", "1", "leaf thickness, z"),
    Param("end_lead", "=spring_t / 2", "the 45 deg chamfer under each end: it leads the end in past the window's edge"),
    Param("bump_flat", "2", "the bump's flat top, x"),
)

S2 = 1 / math.sqrt(2)
SEGMENTS = 6  # the leaf's arch as 6 chords, the apex the middle point
CATCHES = (("p", "catch_y"), ("m", "-catch_y"))  # the leaves' centre lines, y


def rail_bind():
    """rail_dovetail's params over this primitive's names."""
    return {"width": "rail_width", "length": "length", "depth": "rail_depth", "base_depth": "rail_base",
            "base_width": "-1", "end_taper": "lead", "printer_width_offset": "0"}


def housing_bind():
    """rail_dovetail_housing's params over this primitive's names: its block
    wide enough to cover every slot's place (only its slot is used, arrayed
    across one block_w wide)."""
    return {"width": "rail_width", "clearance": "clearance", "length": "length + clearance",
            "depth": "rail_depth", "block_width": "block_w + (rail_count - 1) * pitch",
            "block_depth": "block_d", "end_taper": "slot_lead", "printer_width_offset": "0"}


class RailCatch(Primitive):
    """A catch for a fitting that must come off, such as a shoulder strap or a
    handle: `rail_count` dovetail rails `rail_width` wide and `length` long on
    one plate screwed to a panel, a housing with a slot for each that slides on
    until its end wall meets the rails' ends, and two leaf springs that hold it
    there. The fitting is fixed to the housing's back (`strap_anchor` is this
    catch with a plate for a strap's webbing there). Not yet printed.

    **Frame:** the rails' own: x along the rails from 0 to `length`, y across,
    the rails centred on y = 0, `pitch` apart; the rails' root at z = 0, their
    tip faces at z = -`rail_depth`, and the plate's mounting face, on the
    panel, at z = `rail_base`. The housing's open end is at x = 0 and its end
    wall past x = `length`: it goes on over the rails' x = `length` end and
    slides towards x = 0 until the end wall meets them. The parts are built
    locked, `clearance` off the end wall. Mounted on a side, x = 0 is at the
    top: the housing comes on from below, and its end wall, at the bottom,
    takes the fitting's pull upwards.

    **Rail:** `rail_dovetail`s on a plate `rail_base` thick and `block_w` wide,
    one piece, so they stay parallel. Each rail has `screws_per_end`
    countersunk holes in from each end, evenly spaced and mirrored about its
    middle, driven from the tip face into the panel (`ply` thick): the plastic
    is clamped, the thread is in the wood. `rail_base` follows from the screw
    (`screw_l`) so that its tip stops `tip_min` short of the panel's far face.
    Beside the outer rails the plate's face has a **recess** for each leaf at
    `detent_x`, its ends 45 deg ramps, and a 45 deg lead-in at x = `length`
    for the leaf's bump.

    **Housing:** one block `block_w` wide with a `rail_dovetail_housing` slot
    per rail at `clearance`, `wall` between them, `skin` behind their floors,
    closed by `end_wall` at x = `length`, its outside edges chamfered
    `chamfer`. Outside each outer slot, past `catch_wall`, a **chamber** for a
    leaf opens into the face through a **window** over the plate's strip: in
    section a trapezoid, its back (the seat) longer than the window, its ends
    45 deg walls, so each end of the window is a ledge the leaf's end lies
    under. Every gap round a leaf is `leaf_clearance`.

    **Leaves:** `spring_l` long, `spring_w` wide, `spring_t` thick, an arch
    rising `rise0` as printed, with a 45 deg bump at its apex and 45 deg
    chamfers at its ends. Pressed into the window, the ends pass the ledges
    and spring out beneath them; riding the plate they lie flat on the seat;
    at `detent_x` the bump drops into the recess, still pressing by
    `preload`.

    **Parts:** four objects in the result compound: `{name}_rail`, `_housing`,
    and the leaves twice, `_leaf` as printed and `_leaf_locked` as they lie in
    the recesses.

    **Print:** the rail plate on its mounting face; the housing standing on
    its end wall, the slots' flanks and the chambers' walls at 45 deg or
    steeper; the leaves on their edges.
    """

    title = "Rail catch"
    shape_on_page = False
    # Under "Section", cut away beyond the leaves' middles and in front of
    # the +y leaf's centre line: the rails in their slots across, and a leaf
    # along, its bump in the recess.
    section_on_page = True
    section_cutaway = ("detent_x", "catch_y")
    section_cutaway_parts = ("rail", "housing", "leaf as printed", "leaf locked")
    # From below and the open end: the rails in their slots.
    iso_side = "-x-y below"
    iso = (
        (("0", "-block_w / 2", "rail_base"), ("length", "-block_w / 2", "rail_base"), "-y", 1, "length"),
        (("0", "y0 - rail_width / 2", "1 - rail_depth"), ("0", "y0 + rail_width / 2", "1 - rail_depth"), "-x", 2,
         "rail_width"),
        (("0", "y0", "-rail_depth"), ("0", "y0 + pitch", "-rail_depth"), "-x", 3, "pitch"),
    )
    # The rail alone from below, its rails' tip faces up the page; the housing
    # alone from above, its face, slots and windows.
    part_isos = (
        ("Rail", ("rail",), (), "+x-y below"),
        ("Housing", ("housing",), ()),
    )
    views = (
        # Along the rails, from the front.
        ("front", "u", ("0", "-block_w / 2", "rail_base"), ("length", "-block_w / 2", "rail_base"), -1, "length"),
        # Across the rails, from the side (the end wall's), the rails hidden.
        ("side", "u", ("top", "y0 - rail_width / 2", "1 - rail_depth"), ("top", "y0 + rail_width / 2", "1 - rail_depth"),
         2, "rail_width"),
        ("side", "u", ("top", "y0", "-rail_depth"), ("top", "y0 + pitch", "-rail_depth"), 3, "pitch"),
    )
    params, groups = grouped(("First order", FIRST), ("Fit", FIT), ("Rail", RAIL), ("Housing", HOUSING),
                             ("Leaf spring", SPRING))
    derived = (
        ("tip_flat", "rail_width - 2", "each rail's tip face between its radii (tip radius 1)"),
        ("neck_w", "rail_width + 2 * (1 / tan(30) - 1) - 2 * rail_depth / tan(60)",
         "each rail's root, sharp, where the screw passes"),
        ("neck_wall", "(neck_w - clear_d) / 2", "rail left each side of a screw hole at the root"),
        ("pitch", "rail_width + 2 * clearance + wall", "rail to rail, y"),
        ("y0", "-(rail_count - 1) / 2 * pitch", "the first rail's centre line, y"),
        ("catch_w", "catch_wall + spring_w + 2 * leaf_clearance + side_wall", "each leaf's share of the width, y"),
        ("block_w", "rail_count * (rail_width + 2 * clearance) + (rail_count - 1) * wall + 2 * catch_w",
         "the housing's and the plate's width, y"),
        ("catch_y", "(rail_count - 1) / 2 * pitch + rail_width / 2 + clearance + catch_wall + spring_w / 2"
                    " + leaf_clearance", "each leaf's centre line, +-y"),
        ("face_z", "-clearance", "the housing's face over the plate, z: the windows open in it"),
        ("rise0", "recess_depth + preload", "the leaf's arch rise as printed"),
        ("chord0", "spring_l - pi * pi * rise0 * rise0 / (4 * spring_l)", "the arch's chord as printed"),
        ("slot_half", "spring_l / 2 + end_lead + leaf_clearance * sqrt(2)",
         "the seat's ends from detent_x: the flat leaf's ends in the corners"),
        ("under", "recess_depth + spring_t + leaf_clearance", "the chamber's depth below the face"),
        ("window_half", "slot_half - under", "the window, half its length"),
        ("engage", "chord0 / 2 - window_half", "how far each end lies under its ledge, as printed"),
        ("seat_z", "face_z - under", "the seat, z"),
        ("back", "-rail_depth - clearance - skin", "the housing's back, z"),
        ("block_d", "-back - clearance", "the housing's depth below its face"),
        ("bump_h", "face_z + clearance - seat_z - spring_t", "the bump's height off the leaf"),
        ("recess_floor", "bump_flat + 2 * leaf_clearance", "the recess's flat floor, x"),
        ("flat_strain", "pi * pi * rise0 * spring_t / (2 * spring_l * spring_l) * 100", "the leaf's strain pressed flat, %"),
        ("insert_chord", "sqrt((slot_half + window_half - leaf_clearance) * (slot_half + window_half - leaf_clearance) + under * under)",
         "going in one end first: that end in its corner, the other passing the far window edge"),
        ("insert_rise", "sqrt(4 * spring_l * max(0; spring_l - insert_chord) / (pi * pi))",
         "the arch's rise squeezed to pass the window"),
        ("insert_strain", "pi * pi * insert_rise * spring_t / (2 * spring_l * spring_l) * 100", "the leaf's strain going in, %"),
        ("screw_pitch", "(length - 2 * screw_edge) / (2 * screws_per_end - 1)", "screw to screw along a rail"),
        ("screw_bite", "screw_l - (rail_depth + rail_base - head_sink)", "each screw's length in the panel"),
        ("tip_short", "ply - screw_bite", "the screw's tip short of the panel's far face"),
        ("screws", "2 * screws_per_end * rail_count", "screws through the rails, all"),
        ("top", "length + clearance + end_wall", "the end wall's outer face, x"),
    )
    checks = (
        ("rail_count - 1 + 0.000001", "rail_count must be at least 1"),
        ("screws_per_end - 1 + 0.000001", "screws_per_end must be at least 1"),
        ("1.5 - flat_strain", "the leaf is over 1.5 % strain pressed flat"),
        ("3 - insert_strain", "the leaf is over 3 % strain going in"),
        ("spring_t - 0.3 - end_lead + 0.000001", "the end chamfers leave under 0.3 of leaf"),
        ("engage - 0.5 + 0.000001", "the leaf's ends are less than 0.5 under the ledges"),
        ("detent_x - slot_half - 1 - slot_lead - chamfer", "the chamber reaches the housing's open end"),
        ("length - detent_x - slot_half", "the chamber reaches the end wall"),
        ("tip_short - tip_min + 0.001", "the screws reach within tip_min of the panel's far face"),
        ("screw_bite - 4 + 0.000001", "the screws have under 4 of thread in the panel"),
        ("screw_edge - head_d / 2 - lead - 0.2 + 0.000001", "a countersink isn't 0.2 inside the rails' lead-ins"),
        ("tip_flat - head_d + 0.000001", "the countersink is wider than the rail's tip face"),
        ("neck_wall - 0.9 + 0.000001", "under 0.9 of rail each side of a screw hole at the root"),
        ("wall - 2 + 0.000001", "under 2 of housing wall between the slots"),
        ("catch_wall - 2 + 0.000001", "under 2 of housing wall beside the outer slots"),
        ("side_wall - 1.5 + 0.000001", "under 1.5 of housing wall outside the leaves"),
        ("rail_base - recess_depth - preload - 0.2 - 1 + 0.000001", "the plate keeps under 1 below the leaves' lead-in"),
        ("spring_w - 3 + 0.000001", "the leaf is under 3 wide"),
    ) + RailDovetail.nested_checks(rail_bind()) + RailDovetailHousing.nested_checks(housing_bind())

    @classmethod
    def build(cls, doc, name, sheet, env):
        b = Builder(doc, name, sheet, env)
        parts = make_parts(b)
        return parts and b.finish(b.compound(None, parts))


def make_parts(b, back=None):
    """The rail, the housing (with `back` on it: see make_housing) and the
    leaves, printed and locked, or None."""
    rail, leaf, locked = make_rail(b), make_leaf(b, "leaf", "rise0"), make_leaf(b, "leaf_locked", "recess_depth")
    slots = make_slots(b)
    if None in (rail, leaf, locked, slots):
        return None
    housing = make_housing(b, slots, back)
    return None if housing is None else [rail, housing, leaf, locked]


def zx(pts):
    """(x, z) points as the "zx" plane wants them, (z, x)."""
    return [(z, x) for x, z in pts]


def rail_y(i):
    """Rail i's centre line, y: the rails centred on y = 0, `pitch` apart."""
    return f"(({i}) - (rail_count - 1) / 2) * pitch"


def chamfer(b, suffix, corner, size="chamfer"):
    """A 45 deg chamfer `size` on the edge at `corner`, {axis: (sign, coord)}:
    everything beyond the plane through the points `size` in from it."""
    n = [0.0, 0.0, 0.0]
    terms = []
    for axis, (sign, coord) in corner.items():
        n["xyz".index(axis)] = sign * S2
        terms.append(f"{'+' if sign > 0 else '-'}({coord})")
    return b.beyond(suffix, tuple(n), f"({' '.join(terms)} - {size}) * {S2:.10f}", "300")


def make_rail(b):
    """The rails on one plate, with their screw holes and the leaves' recesses."""
    rail = b.part(RailDovetail, "rail_body", rail_bind())
    if rail is None:
        return None
    parts = [b.array("rail_bodies", rail, "y", "rail_count", rail_y(0), "pitch"),
             b.box("rail_plate", ("0", "length"), ("-block_w / 2", "block_w / 2"), ("0", "rail_base"))]
    r, w = "recess_floor / 2", "spring_w / 2 + leaf_clearance"
    tools = []
    for s, y in CATCHES:  # each leaf's recess in the plate's face, and a 45 deg lead-in at its x = length end
        tools.append(b.prism(f"recess_{s}", zx([(f"detent_x - {r} - recess_depth - 1", "-1"),
                                                (f"detent_x + {r} + recess_depth + 1", "-1"),
                                                (f"detent_x + {r}", "recess_depth"),
                                                (f"detent_x - {r}", "recess_depth")]),
                             "zx", (f"{y} - ({w})", f"{y} + {w}")))
        lead = "recess_depth + preload + 0.2"  # deeper than the leaf's bump stands out, free
        tools.append(b.prism(f"plate_lead_{s}", zx([(f"length - ({lead})", "-0.01"), ("length + 1", "-0.01"),
                                                    ("length + 1", f"{lead} + 1")]),
                             "zx", (f"{y} - ({w})", f"{y} + {w}")))
    # one screw's hole, from the tip face (z = -rail_depth) through to the mounting face, gridded
    # screws_per_end along each rail from each end, and across the rails
    for end, x, step in (("a", "screw_edge", "screw_pitch"), ("b", "length - screw_edge", "-screw_pitch")):
        screw = b.fuse(f"screw_{end}", [
            b.cylinder(f"hole_{end}", "z", (x, "0"), "clear_d / 2", ("-rail_depth - 1", "rail_base + 1")),
            b.cylinder(f"sink_{end}", "z", (x, "0"), "head_d / 2", ("-rail_depth - 1", "-rail_depth + head_sink")),
            b.cone(f"csk_{end}", "z", (x, "0"), "head_d / 2", "clear_d / 2",
                   ("-rail_depth + head_sink", "-rail_depth + head_sink + (head_d - clear_d) / 2"))])
        tools.append(b.grid(f"screws_{end}", screw, {"x": ("screws_per_end", "0", step),
                                                     "y": ("rail_count", rail_y(0), "pitch")}))
    return b.cut("rail", b.fuse("rail_rails", parts), tools)


def leaf_outline(rise):
    """The leaf's profile in (x, z) at arch rise `rise` (an expression), its
    chord following from its length; clockwise from the bottom-left chamfer."""
    n = SEGMENTS
    chord = f"(spring_l - pi * pi * ({rise}) * ({rise}) / (4 * spring_l))"
    xs = [f"detent_x + {chord} * ({i} / {n} - 0.5)" for i in range(n + 1)]
    zs = [f"seat_z + ({rise}) * sin(180 * {i} / {n})" for i in range(n + 1)]
    t, e, f, h = "spring_t", "end_lead", "bump_flat / 2", "bump_h"
    top = f"seat_z + ({rise}) + {t}"
    pts = [(f"{xs[0]} + {e}", zs[0])]
    pts += [(xs[i], zs[i]) for i in range(1, n)]
    pts += [(f"{xs[n]} - {e}", zs[n]), (xs[n], f"{zs[n]} + {e}"), (f"{xs[n]} - ({t} - {e})", f"{zs[n]} + {t}")]
    pts += [(xs[i], f"{zs[i]} + {t}") for i in range(n - 1, n // 2, -1)]
    pts += [(f"detent_x + {f} + {h}", top), (f"detent_x + {f}", f"{top} + {h}"),
            (f"detent_x - {f}", f"{top} + {h}"), (f"detent_x - {f} - {h}", top)]
    pts += [(xs[i], f"{zs[i]} + {t}") for i in range(n // 2 - 1, 0, -1)]
    pts += [(f"{xs[0]} + ({t} - {e})", f"{zs[0]} + {t}"), (xs[0], f"{zs[0]} + {e}")]
    return pts


def make_leaf(b, suffix, rise):
    """Both leaves, at arch rise `rise` (an expression), as one object."""
    leaves = [b.prism(f"{suffix}_{s}", zx(leaf_outline(rise)), "zx", (f"{y} - spring_w / 2", f"{y} + spring_w / 2"))
              for s, y in CATCHES]
    return b.fuse(suffix, leaves)


def make_slots(b):
    """A rail_dovetail_housing's slot, as a cut tool, arrayed across y: one per rail."""
    env = RailDovetailHousing.bound(b.sheet, b.env, housing_bind())
    made = RailDovetailHousing.body(Builder(b.doc, f"{b.name}_housing_slot", b.sheet, env))
    if made is None:
        return None
    block, (slot,) = made
    b.made.append(block)  # not used: the housing's block is made here
    return b.array("housing_slots", slot, "y", "rail_count", rail_y(0), "pitch")


def make_housing(b, slots, back=None):
    """One block `block_w` wide, as a rail_dovetail_housing's block is, with
    the `slots` cut in it. `back`, for a primitive that builds on the
    housing's back (strap_anchor), is a function (b, tools) giving what it
    adds there and the z of its outer face: it adds its cut tools to `tools`,
    and its own for the end at x = `top` (else that edge is chamfered)."""
    kind = "plain" if back is None else "back"
    block = b.box(f"housing_block_{kind}", ("0", "length + clearance"), ("-block_w / 2", "block_w / 2"),
                  ("-clearance - block_d", "-clearance"))
    xe = "length + clearance + end_wall"
    wall = b.box("housing_end_wall", ("length + clearance", xe), ("-block_w / 2", "block_w / 2"),
                 ("back", "-clearance"))
    w = "spring_w / 2 + leaf_clearance"
    # each chamber a trapezoid: the seat the leaf's length, then straight 45 deg walls to the window's edges
    # (and on 1 past the face); printed standing on its end wall, both 45 deg
    shape = [("detent_x - slot_half", "seat_z"), ("detent_x + slot_half", "seat_z"),
             ("detent_x + window_half - 1", "face_z + 1"), ("detent_x - window_half + 1", "face_z + 1")]
    tools = [b.prism(f"chamber_{s}", zx(shape), "zx", (f"{y} - ({w})", f"{y} + {w}")) for s, y in CATCHES]
    body = [b.cut(f"housing_slotted_{kind}", block, [slots]), wall]
    outer = "back"
    if back is not None:
        more, outer = back(b, tools)
        body += more
    z_face, z_back = (1, "-clearance"), (-1, outer)
    x_open, x_end = (-1, "0"), (1, xe)
    for side, y in (("p", (1, "block_w / 2")), ("m", (-1, "-block_w / 2"))):
        for name, corner in ((f"back_{side}", {"y": y, "z": z_back}), (f"face_{side}", {"y": y, "z": z_face}),
                             (f"open_{side}", {"x": x_open, "y": y}), (f"end_{side}", {"x": x_end, "y": y})):
            tools.append(chamfer(b, f"ch_{name}", corner))
    for name, corner in (("open_back", {"x": x_open, "z": z_back}), ("end_face", {"x": x_end, "z": z_face})):
        tools.append(chamfer(b, f"ch_{name}", corner))
    if back is None:
        tools.append(chamfer(b, "ch_end_back", {"x": x_end, "z": z_back}))
    return b.cut("housing", b.fuse("housing_body", body), tools)

