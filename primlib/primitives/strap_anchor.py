"""STRAP ANCHOR -- a rail_catch whose housing carries a plate a strap's webbing loops round, without sewing or a buckle."""

from primlib.core import Builder, Param, Primitive
from primlib.primitives.rail_catch import RailCatch, chamfer, make_parts, zx

STRAP = (
    Param("web_w", "50", "webbing width"),
    Param("web_t", "2", "webbing thickness (one layer)"),
    Param("plate_t", "4", "the strap plate's thickness, z"),
    Param("web_slot_x", "4", "the webbing's slot through the plate: its edge at the plate's inner face, x from x = 0"),
    Param("web_slot_h", "5", "the slot's height along x (it runs through at 45 deg)"),
    Param("wrap_chamfer", "2", "45 deg chamfers on the plate's end at x = length, where the webbing wraps round"),
    Param("pinch_chamfer", "1", "45 deg chamfer on the plate's inner edge at x = 0, where the standing part bends over the tail"),
    Param("support_inset", "1.5", "the slot's roof cut back at 45 deg this far from the plate's outer face (its knife edge off)"),
    Param("support_t", "0.4", "a temporary wall, one line wide, across the slot under the roof's lowest edge: break it out"),
)


class StrapAnchor(Primitive):
    """A strap anchor: a shoulder strap's end, held on a case by a `rail_catch`
    so that it comes off. The catch's rails screw to the panel; its housing
    carries a plate on its back that the strap's webbing (`web_w` wide) loops
    round and pinches itself under, so it needs no sewing or buckle. The
    catch's size (`block_w` by `length`), deeper by the strap plate. Five
    parts, each its own object in the result compound (`{name}_rail`,
    `_housing`, `_leaf`, `_leaf_locked`, `_web_support`). Not yet printed.

    **Frame:** `rail_catch`'s: x along the rails from 0 to `length`, y across,
    the rails' root at z = 0 and their tip faces at z = -`rail_depth`. Mounted
    on a side, x = 0 is at the top: the housing comes on from below, and its
    end wall, at the bottom, takes the strap's pull upwards.

    **Catch:** the rails, the housing and the leaf springs are `rail_catch`'s,
    with its parameters; its page describes them.

    **Strap's back:** a plate `plate_t` thick, `web_gap` off the housing's back
    on two side pads, with a slot through it at 45 deg near x = 0. The webbing
    goes down the gap, round the plate's end at x = `length`, up the outside and
    in through the slot, and up the gap beside itself: pulled, the standing part
    pinches the tail over the plate's inner edge (`pinch_chamfer`). The plate's
    end is chamfered `wrap_chamfer` both sides, where the webbing wraps round.

    **Print:** the rail plate on its mounting face; the housing standing on its
    end wall, the strap plate with it; `_web_support`, a one-line wall under the
    slot's roof, is printed with it and broken out; the leaves on their edges.
    """

    title = "Strap anchor"
    shape_on_page = False
    # Under "Section", the front half cut away along the middle: the webbing's
    # path, down the gap, round the plate's end and in through the slot.
    section_on_page = True
    section_cutaway = ("0", "0")
    section_cutaway_parts = ("rail", "housing", "leaf as printed", "leaf locked", "web support")
    # From below and the open end: the strap plate, its slot and the gap.
    iso_side = "-x-y below"
    iso = (
        (("0", "-web_w / 2", "zo"), ("0", "web_w / 2", "zo"), "-x", 2, "web_w"),
        (("0", "-block_w / 2", "rail_base"), ("length", "-block_w / 2", "rail_base"), "-y", 1, "length"),
    )
    views = (
        # Along the rails, from the front: the plate and the slot.
        ("front", "u", ("0", "-block_w / 2", "rail_base"), ("length", "-block_w / 2", "rail_base"), -1, "length"),
        ("front", "v", ("top", "-block_w / 2", "zo"), ("top", "-block_w / 2", "zi"), -1, "plate_t"),
        ("front", "v", ("top", "-block_w / 2", "zi"), ("top", "-block_w / 2", "back"), -2, "web_gap"),
        # Across, from the end wall's side.
        ("side", "u", ("top", "-web_w / 2", "zo"), ("top", "web_w / 2", "zo"), 1, "web_w"),
    )
    params = RailCatch.params + STRAP
    groups = RailCatch.groups + (("Strap's back", tuple(p.name for p in STRAP)),)
    derived = RailCatch.derived + (
        ("web_gap", "2 * web_t + 0.5", "the webbing's gap between the housing's back and the strap plate"),
        ("pad_w", "(block_w - web_w) / 2 - 0.5", "the side pads joining the strap plate to the housing, each, y"),
        ("zi", "back - web_gap", "the strap plate's inner face, z"),
        ("zo", "zi - plate_t", "the strap plate's outer face, z"),
    )
    checks = RailCatch.checks + (
        ("plate_t - 1 - support_inset - support_t",
         "the slot's cut and its support wall don't stay inside the strap plate"),
        ("web_w / 2 + 0.5 - ((rail_count - 1) / 2 * pitch + rail_width / 2 + clearance) + 0.000001",
         "the strap's pads don't stand on the walls outside the outer slots"),
    )

    @classmethod
    def build(cls, doc, name, sheet, env):
        b = Builder(doc, name, sheet, env)
        parts = make_parts(b, strap_back)
        return parts and b.finish(b.compound(None, parts + [make_web_support(b)]))


def strap_back(b, tools):
    """The strap's back, for rail_catch's make_housing: a plate `plate_t`
    thick, standing `web_gap` off the housing's back on two side pads, the
    full length; a slot through it at 45 deg near x = 0. Adds the slot and
    its chamfers to `tools`; returns the plate and the pads, and the plate's
    outer face, z."""
    xe = "length + clearance + end_wall"
    web = ("-web_w / 2 - 0.5", "web_w / 2 + 0.5")
    plate = b.box("strap_plate", ("0", xe), ("-block_w / 2", "block_w / 2"), ("zo", "zi"))
    pads = [b.box(f"strap_pad_{s}", ("0", xe), y, ("zi - 0.01", "back + 0.01"))
            for s, y in (("p", ("web_w / 2 + 0.5", "block_w / 2")), ("m", ("-block_w / 2", "-web_w / 2 - 0.5")))]
    tools.append(b.prism("web_slot", zx([("web_slot_x - 1", "zi + 1"), ("web_slot_x + web_slot_h - 1", "zi + 1"),
                                         ("web_slot_x + web_slot_h + plate_t + 1", "zo - 1"),
                                         ("web_slot_x + plate_t + 1", "zo - 1")]), "zx", web))
    # the roof's knife edge at the outer face cut back at 45 deg, so its lowest edge is
    # support_inset in, where the temporary wall (_web_support, print only) holds it
    xr = "web_slot_x + plate_t - support_inset"
    tools.append(b.prism("web_slot_corner", zx([(xr, "zo + support_inset"), (f"{xr} + support_inset + 1", "zo - 1"),
                                                (f"{xr} - support_inset - 1", "zo - 1")]), "zx", web))
    # the standing part's bend over the tail: the plate's inner edge at x = 0 at 45 deg
    tools.append(b.prism("ch_pinch", zx([("pinch_chamfer", "zi + 0.01"), ("-1", "zi + 0.01"),
                                         ("-1", "zi + 0.01 - pinch_chamfer - 1")]), "zx", web))
    # a lead-in for threading: the housing's back edge at x = 0 at 45 deg, between the pads
    tools.append(b.prism("ch_web_lead", zx([("chamfer", "back - 0.01"), ("-1", "back - 0.01"),
                                            ("-1", "back + chamfer + 1")]), "zx", web))
    # the webbing wraps round the plate's end at x = length: 45 deg both sides
    tools.append(chamfer(b, "ch_wrap_out", {"x": (1, xe), "z": (-1, "zo")}, "wrap_chamfer"))
    tools.append(b.prism("ch_wrap_in", zx([(f"{xe} - wrap_chamfer", "zi + 0.01"), (f"{xe} + 1", "zi + 0.01"),
                                            (f"{xe} + 1", "zi + 0.01 - wrap_chamfer - 1")]),
                         "zx", web))  # the gap only, not through the pads
    return [plate] + pads, "zo"


def make_web_support(b):
    """The temporary wall: `support_t` thick (one line), across the whole slot,
    from its floor up to the roof's lowest edge. Printed with the housing and
    broken out after; not part of the housing in use."""
    xr = "web_slot_x + plate_t - support_inset"
    return b.box("web_support", (f"{xr} - support_t", f"{xr} + web_slot_h + 0.01"),
                 ("-web_w / 2 - 0.5", "web_w / 2 + 0.5"), ("zo + support_inset", "zo + support_inset + support_t"))
