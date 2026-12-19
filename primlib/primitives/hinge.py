"""HINGE -- the library's hinge: VerticalHinge3 / 3b, print in place, with leaves to screw on."""

import math

from primlib.core import Builder, Param, Primitive, grouped

MAIN = (
    Param("length", "40", "along the axis"),
    Param("rings", "4", "rings, side A's the first and every other; at least 2"),
    Param("side_a", "18", "side A's side plate, beyond the tab (VerticalHinge3 18, 3b 7.5)"),
    Param("side_b", "=side_a", "side B's side plate: shorter to clear something on that side"),
    Param("axis_spacing", "0", "0 for one axis; else two axes this far apart along x, joined by a link"),
)
RINGS = (
    Param("pin_d", "6", "pin shaft diameter"),
    Param("pin_gap", "0.5", "pin to ring, radial; pin_gap / √2 across the pin's 45 degree flares"),
    Param("ring_wall", "3", "ring wall"),
    Param("ring_gap", "0.1", "between rings, along the axis"),
    Param("shear", "0.05", "width of a ring's pointed end"),
)
LEAVES = (
    Param("plate", "14", "the two tabs' width together, across the axis"),
    Param("plate_t", "5", "leaf thickness"),
    Param("plate_gap", "1", "between the two leaves' tabs"),
    Param("backset", "1", "added to the rings' outside radius: the axis to the mounting face"),
    Param("chamfer", "0.5", "45 degree chamfer on the leaves' square edges"),
    Param("head_r", "3.05", "countersink radius and depth, at the leaf's face away from the panel"),
    Param("screw_r", "1.7", "screw hole radius"),
    Param("screw_len", "20", "screw hole tool's length"),
)
S = 1 / math.sqrt(2)


class Hinge(Primitive):
    """The library's hinge: VerticalHinge3 (and 3b, the same hinge 13 long with 2 rings
    and 7.5 side plates), the hinge printed and confirmed for the hybrid case. Print
    in place, standing on end: two sides of interleaved rings on a pin, each side
    with a leaf to screw to a panel.

    **Frame:** the axis along z from 0 to `length`. Side A's leaf runs along +x and
    side B's along -x; their mounting faces are at +y, `face` (`r_out` + `backset`)
    from the axis.

    **Rings and pin:** the rings are `pitch` (`length / rings`) apart, side A's the
    first and every other one, `ring_gap` between them. The pin is a stack of flared
    slices, one per ring, `pin_gap` from the rings' bores and `pin_gap / √2` across
    the 45 degree flares: the tightest clearance printed in place. Each leaf is cut
    clear of the other side's rings over half a turn, so the hinge rolls from folded
    flat to open flat.

    **Screws:** one countersunk hole per ring on each leaf, at z = `pitch / 2` and
    every `pitch` on, in the middle of the side plate (`plate / 2 + side_a / 2` from
    the axis on side A), countersunk from the leaf's face away from the panel.

    **Chamfer:** the leaves' square edges carry a 45 degree `chamfer`, cut flat into
    the box, so it holds as the hinge resizes.

    **Sides:** `side_b` defaults to `side_a`; set it shorter where side B's leaf has
    to clear something (the T hinge under a corner). The result is a compound of
    three solids, `{name}_side_a`, `{name}_side_b` and the pins (labelled
    `{name}_pins`), so a project can place the sides apart.

    **Dual:** `axis_spacing` over 0 makes it two of these hinges joined in the
    middle, each leaf turning on its own axis: axis 1 at x =
    `-axis_spacing / 2` and axis 2 at `+axis_spacing / 2`. Side B's leaf turns
    on axis 1 and side A's on axis 2, each the single hinge's leaf about its own
    axis; between them a `link` carries the first ring and every other on axis 1
    and the rest on axis 2, and turns on both. The result is then a compound of
    four solids, the sides, the pins (both stacks, labelled `{name}_pins`) and
    `{name}_link`. 0, the default, is the single hinge. Each axis turns its
    full 180 degrees on its own from `flip_spacing` (the longer leaf's reach
    past its axis, plus the far axis's rings and `pin_gap`) up; closer, a leaf
    folded right over meets the far axis's rings, and the flip is shared
    between the two axes.
    """

    title = "Hinge"
    shape_on_page = False
    # Under "Section", the front right quarter cut away at the axis: the pin
    # in its rings, the flared slices and the gaps, each part in its colour.
    section_on_page = True
    section_cutaway = ("0", "0")
    section_cutaway_parts = ("side A", "side B", "the pins")
    review_notes = ("`plate` is to be renamed: the name is relevant to internal processes only.",)
    iso = (
        (("plate / 2 + side_a", "face", "0"), ("plate / 2 + side_a", "face", "length"), "+x", 2, "length"),
        (("-plate / 2", "face", "length"), ("plate / 2", "face", "length"), "+y", 1, "plate"),
        (("plate / 2", "face", "length"), ("plate / 2 + side_a", "face", "length"), "+y", 1, "side_a"),
        (("-(plate / 2 + side_b)", "face", "length"), ("-plate / 2", "face", "length"), "+y", 1, "side_b"),
    )
    views = (
        # Across the axis, from above.
        ("top", "u", ("-(plate / 2 + side_b)", "face", "length"), ("-plate / 2", "face", "length"), -1, "side_b"),
        ("top", "u", ("-plate / 2", "face", "length"), ("plate / 2", "face", "length"), -1, "plate"),
        ("top", "u", ("plate / 2", "face", "length"), ("plate / 2 + side_a", "face", "length"), -1, "side_a"),
        ("top", "u", ("-plate_gap / 2", "face", "length"), ("plate_gap / 2", "face", "length"), -2, "plate_gap"),
        ("top", "v", ("plate / 2 + side_a", "face - plate_t", "length"), ("plate / 2 + side_a", "face", "length"), -1, "plate_t"),
        ("top", "v", ("plate / 2 + side_a", "r_out", "length"), ("plate / 2 + side_a", "face", "length"), -2, "backset"),
        # Across the pin and through the ring's wall, below the axis, clear of the leaves.
        ("top", "a", ("-r_pin * 0.7071067812", "-r_pin * 0.7071067812", "length"), ("r_pin * 0.7071067812", "r_pin * 0.7071067812", "length"), -3, "pin_d"),
        ("top", "a", ("0", "-r_in", "length"), ("0", "-r_out", "length"), -2, "ring_wall"),
        # The rings, from the front.
        ("front", "v", ("r_out", "-r_out", "0"), ("r_out", "-r_out", "pitch"), -1, "pitch"),
        # A screw, hidden, from the side.
        ("side", "u", ("plate / 2 + side_a", "face - plate_t", "length - pitch / 2"), ("plate / 2 + side_a", "face - plate_t + head_r", "length - pitch / 2"), -1, "head_r"),
        ("side", "u", ("plate / 2 + side_a", "face - plate_t", "length - pitch / 2"), ("plate / 2 + side_a", "face - plate_t + screw_len", "length - pitch / 2"), -2, "screw_len"),
    )
    # The dual, from above at flip_spacing: each leaf about its own axis, the
    # axes apart, and the gap at the link's end.
    variants = (("dual", {"axis_spacing": "32"}),)
    variant_views = (
        ("dual", (
            ("top", "u", ("-(axis_spacing / 2 + plate / 2 + side_b)", "face", "length"),
             ("-(axis_spacing / 2 + plate / 2)", "face", "length"), -1, "side_b"),
            ("top", "u", ("axis_spacing / 2 - plate / 2", "face", "length"),
             ("axis_spacing / 2 + plate / 2", "face", "length"), -1, "plate"),
            ("top", "u", ("axis_spacing / 2 + plate / 2", "face", "length"),
             ("axis_spacing / 2 + plate / 2 + side_a", "face", "length"), -1, "side_a"),
            ("top", "u", ("axis_spacing / 2 - plate_gap / 2", "face", "length"),
             ("axis_spacing / 2 + plate_gap / 2", "face", "length"), -2, "plate_gap"),
            ("top", "u", ("-axis_spacing / 2", "-r_out", "length"), ("axis_spacing / 2", "-r_out", "length"), 1,
             "axis_spacing"),
        )),
    )
    params, groups = grouped(("Main", MAIN), ("Rings and pin", RINGS), ("Leaves and screws", LEAVES))
    derived = (
        ("pitch", "length / rings", "ring pitch"),
        ("r_pin", "pin_d / 2", "pin radius"),
        ("r_in", "pin_d / 2 + pin_gap", "ring bore radius"),
        ("r_out", "pin_d / 2 + pin_gap + ring_wall", "ring outside radius"),
        ("face", "pin_d / 2 + pin_gap + ring_wall + backset", "axis to the mounting faces"),
        ("flip_spacing", "plate / 2 + max(side_a; side_b) + pin_d / 2 + pin_gap + ring_wall + pin_gap",
         "the least axis_spacing at which each axis turns its full 180 degrees on its own"),
    )
    checks = (
        ("rings - 1.5", "a hinge needs at least two rings"),
        ("length / rings - ring_gap - ring_wall", "the rings are too short for their wall"),
        ("plate / 2 - plate_gap / 2 + side_a - 2 * chamfer", "side A's leaf is too short"),
        ("plate / 2 - plate_gap / 2 + side_b - 2 * chamfer", "side B's leaf is too short"),
        ("plate_t - 2 * chamfer", "the leaves are too thin for their chamfer"),
        ("plate_t - head_r", "the countersinks are deeper than the leaves"),
        ("side_a / 2 - head_r - chamfer", "side A's countersinks break out of its leaf's end"),
        ("side_b / 2 - head_r - chamfer", "side B's countersinks break out of its leaf's end"),
        ("length / rings - 2 * head_r", "the countersinks run into each other"),
        ("+(axis_spacing > 0 ? axis_spacing - 2 * (pin_d / 2 + pin_gap + ring_wall + pin_gap) : 1)",
         "the two axes are too close: their rings need axis_spacing over 2 * (r_out + pin_gap)"),
    )

    @classmethod
    def build(cls, doc, name, sheet, env):
        b = Builder(doc, name, sheet, env)
        result = b.choose("axis_spacing > 0", lambda: dual(b), lambda: single(b))
        return result and b.finish(result)


def single(b):
    """One axis, on z: side A's leaf along +x, side B's along -x."""
    j = joint(b, "", None, "a", "b")
    if j is None:
        return None
    tab_a = tab(b, "a", "plate_gap / 2", "(plate / 2 + side_a)", j["cut_a"], "(plate / 2 + side_a / 2)")
    tab_b = tab(b, "b", "-(plate / 2 + side_b)", "-plate_gap / 2", j["cut_b"], "-(plate / 2 + side_b / 2)")
    side_a = b.fuse("side_a", [j["rings_a"], tab_a])
    side_b = b.fuse("side_b", [j["rings_b"], tab_b])
    return b.compound(None, [side_a, side_b, j["pins"]])


def dual(b):
    """Two single hinges `axis_spacing` apart, joined in the middle: axis 1 at
    x = -axis_spacing / 2 (the link its side A, side B's leaf its side B) and
    axis 2 at +axis_spacing / 2 (side A's leaf its side A, the link its side B)."""
    half = "(axis_spacing / 2)"
    one = joint(b, "_1", f"-{half}", "link", "b")
    two = joint(b, "_2", half, "a", "link")
    if None in (one, two):
        return None
    tab_a = tab(b, "a", f"{half} + plate_gap / 2", f"({half} + plate / 2 + side_a)", two["cut_a"],
                f"({half} + plate / 2 + side_a / 2)")
    tab_b = tab(b, "b", f"-({half} + plate / 2 + side_b)", f"-({half} + plate_gap / 2)", one["cut_b"],
                f"-({half} + plate / 2 + side_b / 2)")
    tab_link = tab(b, "link", f"-{half} + plate_gap / 2", f"{half} - plate_gap / 2",
                   one["cut_link"] + two["cut_link"], None)
    side_a = b.fuse("side_a", [two["rings_a"], tab_a])
    side_b = b.fuse("side_b", [one["rings_b"], tab_b])
    pins = b.fuse("pins", [one["pins"], two["pins"]])
    link = b.fuse("link", [one["rings_link"], two["rings_link"], tab_link])
    return b.compound(None, [side_a, side_b, pins, link])


def joint(b, tag, at, first, second):
    """One axis's rings, pin and roll clearances, at x = `at` (None: 0). `first`
    owns the first ring and every other (side A's place, its tab along +x),
    `second` the rest. Returns the rings by owner (`rings_{owner}`), the pins and
    each owner's tab's cuts (`cut_{owner}`): the core and the other's rings'
    roll clearance."""
    pitch, r_pin, r_in, r_out = "(pitch)", "(r_pin)", "(r_in)", "(r_out)"
    r_mid = f"({r_in} + ring_wall / 2)"
    r_clear = f"({r_out} + pin_gap)"
    r_flare = f"({r_pin} + ring_wall / 2)"
    tip = "shear / 2"
    top = f"({pitch} - ring_gap)"
    rise = "(ring_wall / 2)"
    ring = b.revolve(f"ring{tag}", [(r_mid, "0"), (r_out, rise), (r_out, f"{top} - {rise} + {tip}"),
                                    (f"{r_mid} + {tip}", top), (f"{r_mid} - {tip}", top),
                                    (r_in, f"{top} - {rise} + {tip}"), (r_in, rise)], ("0", "360"))
    slice_ = b.revolve(f"pin{tag}", [("0", "0"), (r_flare, "0"), (r_pin, rise), (r_pin, f"{pitch} - {rise}"),
                                     (r_flare, pitch), ("0", pitch)], ("0", "360"))
    # The roll clearance round one ring, half way round: the other side's tab.
    low, high = "(-pin_gap)", f"({top} + pin_gap)"
    flank = f"({r_clear} - {r_mid} + {tip})"
    clearance = [(f"{r_mid} - {tip}", low), (f"{r_mid} + {tip}", low), (r_clear, f"{low} + {flank}"),
                 (r_clear, f"{high} - {flank}"), (f"{r_mid} + {tip}", high), (f"{r_mid} - {tip}", high),
                 (r_pin, f"{high} - {flank}"), (r_pin, f"{low} + {flank}")]
    if None in (ring, slice_):
        return None
    two = f"2 * {pitch}"
    count_1, count_2 = "ceil(rings / 2)", "floor(rings / 2)"
    rings_1 = b.array(f"rings_{first}{tag}", ring, "z", count_1, "0", two)
    rings_2 = b.array(f"rings_{second}{tag}", ring, "z", count_2, pitch, two)
    pins = b.array(f"pins{tag}", slice_, "z", "rings", "0", pitch)
    around_1 = b.array(f"around_{first}{tag}", b.revolve(f"clear_{first}{tag}", clearance, ("90", "270")),
                       "z", count_1, "0", two)
    around_2 = b.array(f"around_{second}{tag}", b.revolve(f"clear_{second}{tag}", clearance, ("-90", "90")),
                       "z", count_2, pitch, two)
    core = b.cylinder(f"core{tag}", "z", ("0" if at is None else at, "0"), r_mid, ("0", "length"))
    if at is not None:
        rings_1, rings_2, pins, around_1, around_2 = (
            b.move(o, (at, None, None)) for o in (rings_1, rings_2, pins, around_1, around_2))
    return {f"rings_{first}": rings_1, f"rings_{second}": rings_2, "pins": pins,
            f"cut_{first}": [core, around_2], f"cut_{second}": [core, around_1]}


def tab(b, side, x0, x1, cuts, screw_x):
    """Side `side`'s tab, x from `x0` to `x1`, cut by `cuts` and chamfered; with
    a countersunk screw hole per ring at x = `screw_x`, unless it is None (the
    link has none)."""
    x = (x0, x1)
    y = ("face - plate_t", "face")
    leaf = b.box(f"leaf_{side}", x, y, ("0", "length"))
    tools = list(cuts)
    if screw_x is not None:
        y0 = "(face - plate_t)"
        screw = b.fuse(f"screw_{side}", [
            b.cylinder(f"screw_{side}_shank", "y", (screw_x, "0"), "screw_r", (y0, f"{y0} + screw_len")),
            b.cone(f"screw_{side}_head", "y", (screw_x, "0"), "head_r", "0", (y0, f"{y0} + head_r"))])
        tools.append(b.array(f"holes_{side}", screw, "z", "rings", "(pitch) / 2", "(pitch)"))
    return b.cut(f"tab_{side}", leaf, tools + chamfers(b, f"leaf_{side}", x, y))


def chamfers(b, name, x, y):
    """The 45 degree `chamfer` on the twelve edges of the box spanning `x`, `y`
    and z 0..length, as flat cuts."""
    spans = {"x": x, "y": y, "z": ("0", "length")}
    tools = []
    for first, second in (("x", "y"), ("y", "z"), ("x", "z")):
        for i, s1 in enumerate((-1, 1)):
            for j, s2 in enumerate((-1, 1)):
                f1, f2 = spans[first][i], spans[second][j]
                normal = [0.0, 0.0, 0.0]
                normal["xyz".index(first)] = s1 * S
                normal["xyz".index(second)] = s2 * S
                d = f"(({s1}) * ({f1}) + ({s2}) * ({f2}) - chamfer) * {S:.10f}"
                tools.append(b.beyond(f"{name}_chamfer_{first}{second}{i}{j}", normal, d, "1000"))
    return tools
