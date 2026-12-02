"""ROTARY LATCH -- a hex knob on the body turning over an arc of 15 mm rail on the lid."""

import math

from primlib.core import Builder, Param, Primitive, grouped
from primlib.primitives.rail15 import FIXED as RAIL15_FIXED
from primlib.primitives.rail15 import SHAPE as RAIL15_SHAPE
from primlib.primitives.rail15 import left, rail_points, right

LATCH = (
    Param("knob_af", "56", "knob, a hexagon: across the flats (a flat at 12 o'clock, open)"),
    Param("knob_len", "11", "the plate's face to the knob's front face, z"),
    Param("knob_corner_r", "4", "knob: its six corners rounded to this, seen from the front"),
    Param("knob_front_r", "2", "knob: the front edge's round, up to 45 deg, then a 45 deg chamfer (prints on the bed)"),
    Param("knob_back_r", "1", "knob: the back edge's round, a full quarter"),
    Param("rail_r", "15", "the rail's centre line, radius about the pin"),
    Param("rail_span", "60", "the rail's arc, centred at 12 o'clock, deg"),
    Param("turn", "90", "knob turn from open to locked, either way, deg"),
    Param("joint_y", "7.35", "axis to the lid joint: the middle of the gap between the plates"),
    Param("clearance", "0.2", "every gap between parts, normal to the faces"),
)
BASE = (
    Param("plate_t", "3", "both plates' thickness, z"),
    Param("plate_w", "84", "both plates' width, x"),
    Param("plate_edge", "0.5", "both plates: the square edge left under the 45 deg chamfer on their outer edges"),
    Param("plate_bot", "-28", "base plate's lower edge, y"),
    Param("screw_x", "36", "axis to every screw, x (both plates: the screws line up)"),
    Param("screw_y1", "0", "base plate's upper screws, y"),
    Param("screw_y2", "-20", "base plate's lower screws, y"),
    Param("screw_d", "3.4", "M3 clearance hole"),
    Param("head_d", "6", "M3 countersink diameter at the face"),
    Param("root_r", "1", "pin root, 45 deg"),
    Param("wall_in", "1.5", "knob wall between bore and groove: sets the pin, as big as fits"),
    Param("pilot_d", "2.5", "pilot hole in the pin for the M3 cap screw"),
    Param("pilot_l", "6", "pilot hole depth"),
    Param("ring_r1", "7", "inner V rib's tip radius"),
    Param("ring_r2", "23.5", "outer V rib's tip radius (outside the groove; on both plates)"),
    Param("ring_h", "1", "V rib height (45 deg flanks)"),
    Param("tip_w", "0.2", "V rib tip's flat"),
    Param("cap_d", "15", "cap diameter"),
    Param("cap_t", "2", "cap thickness"),
)
RAIL = (
    Param("depth", "4", "rail15 depth, root to tip"),
    Param("base_depth", "1", "rail15 support under the root, down into the lid plate"),
)
LID = (
    Param("lid_h", "25", "lid plate height, y, up from its lower edge"),
    Param("lid_screw_in", "6", "lid plate's screws, in from its lower and upper edges, y"),
)
PRINT = (
    Param("bridge_t", "0.2", "alignment bridge: one layer"),
    Param("bridge_lap", "1", "alignment bridge: how far it runs under each plate"),
)


class RotaryLatch(Primitive):
    """A rotary latch for a box lid: a hex knob on the body reaches over the lid
    joint and turns over an arc of 15 mm rail on the lid. Two plates `plate_w` wide
    screw to the case, one either side of the joint; the knob is `knob_af` across the
    flats and stands `knob_len` off the case. Five parts, each its own object in the
    result compound (`{name}_base`, `_knob`, `_cap`, `_lid`, `_bridge`).

    **Frame:** the case surface is z = 0, the knob's axis is z (out of the case), y
    is up towards the lid and x across; the pin's axis is the origin, the joint at y
    = `joint_y`.

    **Base** (on the body): a plate `plate_w` wide and `plate_t` thick from
    `plate_bot` up to the gap at the joint, four countersunk M3 at x = ±`screw_x`,
    the pin (as big as fits: `wall_in` of knob between its bore and the groove, with
    a 45 deg root and a pilot hole for the cap screw) and two V ribs the knob's flat
    back runs on, cut off at the plate's edge. Both plates' outer edges (all but
    those at the joint) are chamfered at 45 deg from `plate_edge` up to the face.

    **Knob:** one piece, a hexagon `knob_af` across the flats, its corners rounded
    to `knob_corner_r` and its edges round to the touch: the back edge a quarter
    round `knob_back_r`, the front edge a round `knob_front_r` up to 45 deg and a 45
    deg chamfer from there to the face. The rounds are a ruled loft through rounded
    hexagons inset along the round, every 15 deg. Its back carries the
    `rail15_housing` slot at `clearance`, revolved all round about the pin at radius
    `rail_r`, with one notch through the slot's outer wall at 12 o'clock, `notch_x`
    either side, where the rail drops in. The slot is concentric with the pin all
    round, so the knob locks turned `turn` either way.

    **Cap:** a disc `cap_d` across and `cap_t` thick in the knob's counterbore,
    countersunk for an M3 into the pin's pilot hole: it holds the knob on the pin.

    **Lid** (on the box lid): a plate `plate_w` wide, `lid_h` high and `plate_t`
    thick like the base's, with four countersunk M3 lined up with the base's and the
    outer V rib (`ring_r2`) where it crosses the plate, so the knob runs on it too.
    It carries the `rail15` profile revolved over `rail_span` at radius `rail_r`,
    standing on its support (the rail's root is level with the ribs' tips less
    `clearance`), cut off at the plate's lower edge. Rail and rib are concentric
    with the pin. The fixed parameters are the rail's (`rail15`).

    **Bridge:** a print aid, one layer (`bridge_t`) across the gap between the
    plates and `bridge_lap` under each, so the two plates print as one piece in
    their mounted places. Screw both on, then cut it along the joint.

    **Print:** the plates back face down, joined by the bridge. The knob front face
    down: the slot's flanks lean 30 deg and the front edge's chamfer is 45 deg, so
    it needs no supports. The cap flat.
    """

    title = "Rotary latch"
    shape_on_page = False
    # Under "Section", cut away right of the axis and in front of the rail's
    # outside: the knob on its pin, the rail in its slot and the cap.
    section_on_page = True
    section_cutaway = ("0", "rail_r + width")
    section_cutaway_parts = ("base", "knob", "cap", "lid", "bridge")
    page_hidden = ("printer_width_offset", "t_tip", "t_root", "tip_hw", "root_hw", "width_check")
    iso = (
        (("-plate_w / 2", "plate_bot", "0"), ("plate_w / 2", "plate_bot", "0"), "-y", 1, "plate_w"),
        (("plate_w / 2", "plate_bot", "0"), ("plate_w / 2", "plate_bot", "plate_t"), "+x", 1, "plate_t"),
        (("knob_rc", "0", "plate_t"), ("knob_rc", "0", "z_front"), "+x", 2, "knob_len"),
    )
    # The two plates alone, as they screw on and print: the ribs, the pin
    # and the rail, which the knob hides.
    part_isos = (("Base and lid plates", ("base", "lid"), (
        (("-plate_w / 2", "plate_bot", "0"), ("plate_w / 2", "plate_bot", "0"), "-y", 1, "plate_w"),
        (("plate_w / 2", "lid_bot", "0"), ("plate_w / 2", "lid_bot + lid_h", "0"), "+x", 1, "lid_h"),
    )),)
    views = (
        # The plates and the knob, from above.
        ("top", "u", ("-plate_w / 2", "plate_bot", "0"), ("plate_w / 2", "plate_bot", "0"), 2, "plate_w"),
        ("top", "u", ("0", "plate_bot", "0"), ("screw_x", "screw_y2", "0"), 1, "screw_x"),
        ("top", "v", ("plate_w / 2", "plate_bot", "0"), ("plate_w / 2", "0", "0"), -2, "plate_bot"),
        ("top", "v", ("plate_w / 2", "lid_bot", "0"), ("plate_w / 2", "lid_bot + lid_h", "0"), -2, "lid_h"),
        ("top", "v", ("plate_w / 2", "0", "0"), ("plate_w / 2", "joint_y", "0"), -3, "joint_y"),
        ("top", "v", ("knob_af / 2 * tan(30)", "-knob_af / 2", "z_front"),
         ("knob_af / 2 * tan(30)", "knob_af / 2", "z_front"), -1, "knob_af"),
        # The rail, hidden under the knob: its radius and its arc.
        ("top", "a", ("0", "0", "z_front"), ("rail_r * sin(rail_span / 2)", "rail_r * cos(rail_span / 2)", "z_front"),
         -1, "rail_r"),
        ("top", "angle", ("0", "0", "z_front"),
         (("-rail_r * sin(rail_span / 2)", "rail_r * cos(rail_span / 2)", "z_front"),
          ("rail_r * sin(rail_span / 2)", "rail_r * cos(rail_span / 2)", "z_front")), 2, "rail_span"),
        # Heights, from the front.
        ("front", "v", ("-plate_w / 2", "plate_bot", "0"), ("-plate_w / 2", "plate_bot", "plate_t"), 1, "plate_t"),
        ("front", "v", ("knob_rc", "0", "plate_t"), ("knob_rc", "0", "z_front"), -1, "knob_len"),
    )
    params, groups = grouped(("Latch", LATCH), ("Base and knob", BASE), ("Rail", RAIL),
                             ("Lid plate", LID), ("Print", PRINT))
    fixed = RAIL15_FIXED
    derived = (("printer_width_offset", "0", "rail15: no offset (its print measured 14.95)"),) + RAIL15_SHAPE + (
        ("base_hw", "root_hw + t_root", "rail15: support half-width"),
        ("pin_d", "2 * (rail_r - width / 2 - clearance - wall_in - clearance)",
         "pin diameter: the largest leaving wall_in between bore and slot"),
        ("knob_rc", "knob_af / 2 / cos(30)", "knob's corners, radius (its sweep)"),
        ("gap_r", "clearance * sqrt(2)", "radial gap that is clearance normal to a 45 deg face"),
        ("z_body", "plate_t + ring_h", "the knob's back face"),
        ("z_front", "plate_t + knob_len", "the knob's front face"),
        ("z_pin_top", "z_front - cap_t", "the pin's end"),
        ("z_shoulder", "z_pin_top - clearance * (sqrt(2) - 1)", "counterbore floor at its wall"),
        ("bore_r", "pin_d / 2 + clearance", "knob bore radius"),
        ("cap_wall", "cap_d / 2 - bore_r", "cap overlap on the counterbore's floor"),
        ("grow", "clearance / tan(angle / 2)", "slot: how far clearance moves the sharp corners"),
        ("floor_hw", "tip_hw + grow", "slot floor half-width, sharp"),
        ("mouth_hw", "root_hw + grow", "slot mouth half-width, sharp"),
        ("root_z", "z_body - clearance", "rail root: the lid plate's face"),
        ("z_floor", "root_z + depth + clearance", "slot floor"),
        ("groove_in", "rail_r - width / 2 - clearance", "slot's inner wall at its widest"),
        ("groove_out", "rail_r + width / 2 + clearance", "slot's outer wall at its widest"),
        ("mouth_in", "rail_r - mouth_hw", "slot mouth, inner edge"),
        ("mouth_out", "rail_r + mouth_hw", "slot mouth, outer edge (the lip)"),
        ("notch_x", "(rail_r + width / 2) * sin(rail_span / 2) + clearance", "notch half-width"),
        ("notch_a", "asin(notch_x / mouth_out) / 1deg", "notch edge's angle from 12 o'clock at the lip"),
        ("margin", "turn - notch_a - rail_span / 2", "locked: the rail's end past the notch's edge, deg"),
        ("base_top", "joint_y - clearance", "base plate's upper edge"),
        ("lid_bot", "joint_y + clearance", "lid plate's lower edge"),
        ("rail_low", "(rail_r - base_hw) * cos(rail_span / 2)", "the rail root's lowest point"),
    )
    checks = (
        ("knob_af / 2 - 0.3 - ring_r2 - tip_w / 2", "the outer rib isn't under the knob"),
        ("ring_r2 - tip_w / 2 - mouth_out - 0.3", "the outer rib isn't outside the slot"),
        ("mouth_in - 0.3 - ring_r1 - tip_w / 2", "the inner rib isn't inside the slot"),
        ("ring_r1 - tip_w / 2 - pin_d / 2 - gap_r - 0.5", "the inner rib doesn't clear the bore"),
        ("cap_wall - 1.5 + 0.000001", "the cap overlaps the floor by less than 1.5"),
        ("z_pin_top - plate_t - pilot_l", "the pilot hole reaches the plate"),
        ("wall_in", "wall_in must be positive"),
        ("knob_af / 2 - groove_out - 2.5 + 0.000001", "less than 2.5 of wall outside the slot"),
        ("z_front - z_floor - 2 + 0.000001", "less than 2 of knob in front of the slot"),
        ("rail_low - lid_bot + 0.000001", "the rail's root reaches below the lid plate"),
        ("base_top - pin_d / 2 - root_r - 0.5 + 0.000001", "the base plate doesn't reach 0.5 past the pin's root"),
        ("margin - 3 + 0.000001", "locked, the rail isn't 3 deg past the notch"),
        ("screw_x - head_d / 2 - knob_rc", "the screw heads are under the knob's corners"),
        ("-plate_bot - ring_r2 - tip_w / 2 - ring_h - 0.5 + 0.000001", "the base plate doesn't carry the outer rib"),
        ("screw_y2 - head_d / 2 - plate_bot", "the lower base screws are off the plate"),
        ("base_top - screw_y1 - head_d / 2", "the upper base screws are off the plate"),
        ("lid_bot + lid_h - ring_r2 - tip_w / 2 - ring_h - 0.5 + 0.000001",
         "the lid plate doesn't carry the outer rib"),
        ("base_depth - (root_z - plate_t)", "the rail's support doesn't reach the lid plate"),
        ("lid_h - 2 * lid_screw_in - head_d", "the lid plate's screws overlap"),
        ("lid_screw_in - head_d / 2", "the lid plate's screws are off its edge"),
        ("knob_front_r", "knob_front_r must be positive"),
        ("knob_back_r", "knob_back_r must be positive"),
        ("knob_corner_r - knob_front_r", "knob_corner_r must be more than knob_front_r"),
        ("knob_corner_r - knob_back_r", "knob_corner_r must be more than knob_back_r"),
        ("z_front - z_floor - knob_front_r", "the front round reaches the slot's floor"),
        ("plate_edge + 0.000001", "plate_edge can't be negative"),
        ("plate_t - plate_edge", "plate_edge must be less than plate_t"),
        ("plate_w / 2 - (plate_t - plate_edge) - screw_x - head_d / 2 - 0.5 + 0.000001",
         "the side chamfers come within 0.5 of the screw heads"),
        ("screw_y2 - head_d / 2 - plate_bot - (plate_t - plate_edge) - 0.5 + 0.000001",
         "the base plate's lower chamfer comes within 0.5 of its screw heads"),
        ("lid_screw_in - head_d / 2 - (plate_t - plate_edge) - 0.5 + 0.000001",
         "the lid plate's upper chamfer comes within 0.5 of its screw heads"),
        ("-plate_bot + plate_edge - z_body - ring_r2 - tip_w / 2 - 0.3",
         "the base plate's lower chamfer comes within 0.3 of the outer rib"),
        ("lid_bot + lid_h + plate_edge - z_body - ring_r2 - tip_w / 2 - 0.3",
         "the lid plate's upper chamfer comes within 0.3 of the outer rib"),
        ("bridge_t", "bridge_t must be positive"),
    )

    @classmethod
    def build(cls, doc, name, sheet, env):
        b = Builder(doc, name, sheet, env)
        parts = [make_base(b), make_knob(b), make_cap(b), make_lid(b), make_bridge(b)]
        if None in parts:
            return None
        return b.finish(b.compound(None, parts))


def countersunk(b, suffix, top, x, y):
    """An M3 clearance hole along z through a part whose face is at `top`,
    countersunk at that face."""
    sink = f"({top}) - (head_d - screw_d) / 2"
    return [b.cylinder(f"{suffix}_shank", "z", (x, y), "screw_d / 2", ("-1", f"({top}) + 1")),
            b.cone(f"{suffix}_sink", "z", (x, y), "screw_d / 2", "head_d / 2 + 1", (sink, f"({top}) + 1"))]


def edge_chamfers(b, suffix, far_y, sign):
    """Cut tools for a plate's 45 deg chamfers: its two sides and its far
    edge (at y = `far_y`, `sign` 1 above the joint, -1 below), each from
    `plate_edge` up to the face."""
    k = math.sqrt(0.5)
    return [b.beyond(f"{suffix}_chamfer_r", (k, 0, k), f"(plate_w / 2 + plate_edge) * {k}"),
            b.beyond(f"{suffix}_chamfer_l", (-k, 0, k), f"(plate_w / 2 + plate_edge) * {k}"),
            b.beyond(f"{suffix}_chamfer_far", (0, sign * k, k), f"({sign} * ({far_y}) + plate_edge) * {k}")]


def v_rib(b, suffix, r):
    """A rib of V section, its tip (tip_w flat) at radius `r` on z_body;
    45 deg flanks down into the plate."""
    span = ("plate_t - 0.01", "z_body")
    return b.cut(suffix, b.cone(f"{suffix}_out", "z", ("0", "0"), f"{r} + tip_w / 2 + ring_h + 0.01",
                                f"{r} + tip_w / 2", span),
                 [b.cone(f"{suffix}_in", "z", ("0", "0"), f"{r} - tip_w / 2 - ring_h - 0.01",
                         f"{r} - tip_w / 2", span)])


def to_rz(pts):
    """rail15 (y, z[, radius]) points, root at z = 0 and tip at -depth, to
    (r, z) about the pin: y along the radius from rail_r, the tip out of the case."""
    return [(f"rail_r + ({p[0]})", f"root_z - ({p[1]})") + tuple(p[2:]) for p in pts]


def slot_points(b):
    """The rail15_housing slot at `clearance` (end_taper 0): the rail grown
    by the clearance normal to every face, the floor radius concentric, the
    lip sharp from a clearance of 0.2 up; reaching 1 past the mouth."""
    lip_end = "mouth_hw + t_root + 1"
    lip = ("root_radius - clearance",)
    floor = ("-depth - clearance", "tip_radius + clearance")
    return to_rz([(left("floor_hw"),) + floor, (right("floor_hw"),) + floor,
                  (right("mouth_hw"), "-clearance") + lip, (right(lip_end), "-clearance"),
                  (right(lip_end), "-clearance + 1"), (left(lip_end), "-clearance + 1"),
                  (left(lip_end), "-clearance"), (left("mouth_hw"), "-clearance") + lip])


def make_base(b):
    plate = b.box("base_plate", ("-plate_w / 2", "plate_w / 2"), ("plate_bot", "base_top"), ("0", "plate_t"))
    pin = b.cut("base_pin", b.fuse("base_pin_body", [
        b.cylinder("base_pin_shaft", "z", ("0", "0"), "pin_d / 2", ("plate_t - 0.5", "z_pin_top")),
        b.cone("base_pin_root", "z", ("0", "0"), "pin_d / 2 + root_r + 0.5", "pin_d / 2",
               ("plate_t - 0.5", "plate_t + root_r"))]),
        [b.cylinder("base_pilot", "z", ("0", "0"), "pilot_d / 2", ("z_pin_top - pilot_l", "z_pin_top + 1"))])
    ribs = b.common("base_ribs", [
        b.fuse("base_rib_rings", [v_rib(b, "base_rib1", "ring_r1"), v_rib(b, "base_rib2", "ring_r2")]),
        b.box("base_rib_clip", ("-plate_w", "plate_w"), ("plate_bot", "base_top"), ("0", "z_body + 1"))])
    holes = []
    for i, (sx, y) in enumerate((("-", "screw_y1"), ("", "screw_y1"), ("-", "screw_y2"), ("", "screw_y2"))):
        holes += countersunk(b, f"base_hole{i}", "plate_t", f"{sx}screw_x", y)
    return b.cut("base", b.fuse("base_body", [plate, pin, ribs]), holes + edge_chamfers(b, "base", "plate_bot", -1))


def knob_outline(d):
    """The knob's outline inset by `d`: a hexagon `d` in from knob_af on every
    flat, corners on +-x (a flat at 12 o'clock), rounded concentrically."""
    a = f"(knob_af / 2 - ({d}))"
    c, r = f"{a} / cos(30)", f"knob_corner_r - ({d})"
    return [(c, "0", r), (f"{c} / 2", a, r), (f"-{c} / 2", a, r),
            (f"-{c}", "0", r), (f"-{c} / 2", f"-{a}", r), (f"{c} / 2", f"-{a}", r)]


def make_knob(b):
    # Back to front: the back round (a quarter, every 15 deg), the sides,
    # the front round to 45 deg and its 45 deg chamfer to the face.
    sections = [(knob_outline(f"knob_back_r * (1 - cos({t}))"), f"z_body + knob_back_r * (1 - sin({t}))")
                for t in range(90, -1, -15)]
    sections += [(knob_outline(f"knob_front_r * (1 - cos({t}))"), f"z_front - knob_front_r * (1 - sin({t}))")
                 for t in range(0, 46, 15)]
    sections.append((knob_outline("knob_front_r * (2 - sqrt(2))"), "z_front"))
    hexagon = b.loft("knob_body", sections, "xy")
    if hexagon is None:
        return None
    centre = ("0", "0")
    cuts = [b.cylinder("knob_bore", "z", centre, "bore_r", ("plate_t - 1", "z_front + 1")),
            b.cone("knob_bore_chamfer", "z", centre, "pin_d / 2 + root_r + gap_r + 1", "pin_d / 2 + gap_r",
                   ("plate_t - 1", "plate_t + root_r")),
            b.cylinder("knob_counterbore", "z", centre, "cap_d / 2 + clearance", ("z_shoulder", "z_front + 1")),
            b.cone("knob_counterbore_floor", "z", centre, "bore_r - 0.5", "cap_d / 2 + clearance",
                   ("z_shoulder - (cap_d / 2 + clearance - bore_r) - 0.5", "z_shoulder")),
            b.revolve("knob_slot", slot_points(b), ("0", "360"))]
    if None in cuts:
        return None
    big = "knob_rc + 2"
    # Notch: the band the rail drops through, keeping the slot's inner side
    # (the rail only ever moves towards the axis).
    cuts.append(b.cut("knob_notch", b.box("knob_notch_box", ("-notch_x", "notch_x"), ("0", big),
                                          ("z_body - 1", "z_floor")),
                      [b.cylinder("knob_notch_keep", "z", centre, "mouth_in", ("z_body - 2", "z_floor + 2"))]))
    return b.cut("knob", hexagon, cuts)


def make_cap(b):
    return b.cut("cap", b.cylinder("cap_disc", "z", ("0", "0"), "cap_d / 2", ("z_pin_top", "z_front")),
                 countersunk(b, "cap_hole", "z_front", "0", "0"))


def make_lid(b):
    """The lid plate, its rail and its outer rib, concentric with the pin."""
    arc = b.revolve("lid_rail_arc", to_rz(rail_points("base_hw + 1")),
                    ("90 - rail_span / 2", "90 + rail_span / 2"))
    if arc is None:
        return None
    rail = b.cut("lid_rail", arc, [b.box("lid_rail_clip", ("-knob_af", "knob_af"), ("-knob_af", "lid_bot"),
                                         ("-1", "root_z"))])
    plate = b.box("lid_plate", ("-plate_w / 2", "plate_w / 2"), ("lid_bot", "lid_bot + lid_h"), ("0", "plate_t"))
    rib = b.common("lid_rib", [
        v_rib(b, "lid_rib2", "ring_r2"),
        b.box("lid_rib_clip", ("-plate_w", "plate_w"), ("lid_bot", "lid_bot + lid_h"), ("0", "z_body + 1"))])
    holes = []
    for i, (sx, y) in enumerate((("-", "lid_bot + lid_screw_in"), ("", "lid_bot + lid_screw_in"),
                                 ("-", "lid_bot + lid_h - lid_screw_in"), ("", "lid_bot + lid_h - lid_screw_in"))):
        holes += countersunk(b, f"lid_hole{i}", "plate_t", f"{sx}screw_x", y)
    return b.cut("lid", b.fuse("lid_body", [plate, rail, rib]),
                 holes + edge_chamfers(b, "lid", "lid_bot + lid_h", 1))


def make_bridge(b):
    return b.box("bridge", ("-plate_w / 2", "plate_w / 2"), ("base_top - bridge_lap", "lid_bot + bridge_lap"),
                 ("0", "bridge_t"))
