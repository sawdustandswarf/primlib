"""RAIL MOUNT PLATE -- a topeak_rail_housing on a plate that fixes to a bike rack, by screws or cable ties."""

from primlib.core import Param, grouped
from primlib.primitives.box_edge import away
from primlib.primitives.rail15 import TAPER
from primlib.primitives.topeak_rail_housing import TopeakRailHousing

PLATE = (
    Param("clearance", "0.30", "the gap between the printed rail and the slot, normal to "
                               "every face, per side"),
    Param("length", "150", "along x, the rail's direction"),
    Param("plate_width", "140", "across, y: the flanges reach out to this"),
    Param("block_width", "80", "the slot's block, across y, as thick as the slot needs"),
    Param("plate_thickness", "3", "the attachment plate's thickness under the slot's floor"),
    Param("flange_thickness", "5", "the flanges either side of the block, down from the top face"),
    Param("step_width", "=plate_width", "across y, the middle that stays at the top face; beyond "
                                        "it the flanges step down (the default: no step)"),
    Param("step_drop", "0", "how far the flanges beyond step_width step down, the same thickness, "
                            "to clear what passes over them"),
    Param("step_fillet", "=step_drop", "the 45 degree gusset in the step's top corner, across "
                                       "(at most step_drop); one goes under the step as well, "
                                       "step_drop across"),
    TAPER,
    Param("printer_width_offset", "0", "added to the slot's width in the model, half to "
                                       "each side; not part of the fit"),
)
FIXINGS = (
    Param("fixing", "0", "0 screws, 1 cable ties; switches live"),
    Param("rows", "2", "rows of fixings along x, centred across y"),
    Param("row_spacing", "120", "between the rows, across y"),
    Param("hole_spacing", "50", "along each row: as many as fit, centred"),
    Param("boss_width", "20", "each boss's foot, across: the boss widens from it at 45 deg "
                              "up to the flange"),
    Param("boss_depth", "=depth + plate_thickness", "the least material at each fixing, down "
                                                    "from the top face (the default is level "
                                                    "with the block's underside); a boss grows "
                                                    "deeper where its screw head, or its tie "
                                                    "channel and bar groove, need it"),
)
SCREWS = (
    Param("hole_type", "1", "0 none, 1 countersunk, 2 counterbored; switches live"),
    Param("screw_r", "2.2", "the hole's radius (M4)"),
    Param("head_r", "4.2", "the countersink's radius at the top"),
    Param("bore_r", "4.2", "the counterbore's radius"),
    Param("bore_depth", "4.5", "the counterbore's depth, down from the top face"),
    Param("head_sink", "0.5", "the head's top below the top face, so the rail slides over it"),
)
TIES = (
    Param("bar_type", "0", "the rack's bars: 0 round, 1 square; switches live"),
    Param("bar_size", "10", "the bar's diameter, or its width across"),
    Param("bar_depth", "=bar_size / 3", "how deep the bar sits in its groove: two thirds of its "
                                        "radius by default"),
    Param("bar_squeeze", "0.2", "the bar's groove is this much under the bar, per side, "
                                "so it grips"),
    Param("tie_width", "5", "the tie slots along x (a 4.8 mm tie)"),
    Param("tie_thickness", "2", "the tie slots across y"),
    Param("tie_gap", "1", "between the bar's side and each tie slot"),
    Param("tie_channel", "1.5", "the tie's channel across the top face, deep"),
)
ROOT2 = 2 ** 0.5


class RailMountPlate(TopeakRailHousing):
    """The mate to a `topeak_rail`, made to fix to a bike rack: a
    `topeak_rail_housing` block `block_width` wide on a plate `plate_width`
    wide and `length` long (140 by 150 at the defaults), screwed or tied to
    the rack. A box with the rail slides on along x. Not yet printed.

    **Frame:** the rail's: centred on y = 0, x from 0 to `length`, the rail's
    root at z = 0, so the top face is at z = -`clearance`. A `topeak_rail`
    built at the same origin sits in it, mated.

    **Plate:** the block carries the housing's slot and guide, with
    `plate_thickness` under the slot's floor; the flanges either side are
    `flange_thickness` thick and level with the top face.

    **Step:** beyond `step_width` (the middle, across y) the flanges can step
    down by `step_drop`, keeping their thickness, to clear deeper parts of the
    box that pass over them as it slides on; by default there's no step. A 45
    degree gusset under each step keeps the section through it the full
    depth, and another, `step_fillet` across, fills the step's top corner. If
    the fixings reach beyond the step, every screw head or tie channel is
    sunk by `step_drop` as well.

    **Fixings:** `rows` rows along x, `row_spacing` apart across y, centred,
    each with as many fixings as fit `hole_spacing` apart, centred. Each
    fixing has a boss under the flange: `boss_width` across at its foot, at
    least `boss_depth` down from the top face, deeper where the fixing needs
    it (a screw head and 1 mm, or the tie channel, the bar's groove and 1 mm,
    below any step), its sides at 45 degrees up to the flange. `fixing`
    switches live between screws (0) and cable ties (1). `fixing`,
    `hole_type` and `bar_type` switch by arithmetic (0 or 1, and 0, 1 or 2),
    not conditionals, so a saved file switches the same way.

    **Screws** (`fixing` 0) go down through the bosses into the rack, their
    heads `head_sink` under the top face so the rail slides over them:
    `hole_type` 0 none, 1 countersunk (90 degrees, `head_r`), 2 counterbored
    (`bore_r`, `bore_depth`).

    **Cable ties** (`fixing` 1, no screw holes): each row sits on a bar of
    the rack, in a groove along x under the bosses, round or square
    (`bar_type`), `bar_size` across less `bar_squeeze` per side so it grips,
    sunk `bar_depth` into it (two thirds of its radius by default). Above the
    groove the boss keeps at least `plate_thickness` under the tie channel:
    if the bar sits deeper, the bosses grow deeper. At each fixing two slots
    go down beside the bar, `tie_gap` off it, and a channel `tie_channel`
    deep crosses the top face between them, so the tie stays clear of the
    rail.

    **Print:** standing on its x = 0 end, so the slot prints as the housing
    does. Everything is cut to print that way without supports: the bosses
    are cones, the holes are teardrops pointing up (+x), the tie slots peak
    at 45 degrees, and the tie channel's upper side slopes at 45.
    """

    title = "Rail mount plate"
    params, groups = grouped(("Plate", PLATE), ("Fixings", FIXINGS), ("Screws", SCREWS),
                             ("Cable ties", TIES))
    derived = TopeakRailHousing.derived + (
        ("block_depth", "depth + plate_thickness", "the block, down from the top face"),
        ("top", "-clearance", "the top face"),
        ("per_row", "max(1; floor((length - boss_width) / hole_spacing) + 1)", "fixings per row"),
        ("first_x", "length / 2 - (per_row - 1) * hole_spacing / 2", "the first fixing along x"),
        ("first_y", "-(rows - 1) * row_spacing / 2", "the first row across y"),
        ("inner_y", "mod(rows; 2) > 0 ? 0 : row_spacing / 2", "the innermost row off the centre"),
        ("tie_y", "bar_size / 2 + tie_gap + tie_thickness / 2", "each tie slot's centre off its row"),
        ("reach", "fixing > 0 ? tie_y + tie_thickness / 2 : (hole_type == 2 ? bore_r : head_r)",
         "a fixing's cut, half across y"),
        ("bar_r", "bar_size / 2 - bar_squeeze", "the bar groove's half-width"),
        ("sunk", "(rows - 1) * row_spacing / 2 + reach > step_width / 2 ? step_drop : 0",
         "the fixings' seats below the top face: the step's drop if any reach past it"),
        ("seat", "top - sunk", "the face the screw heads and ties sit under"),
        ("screw_need", "max(head_sink + head_r - screw_r; bore_depth) + 1", "under a seat: a head and 1 mm"),
        ("tie_need", "tie_channel + plate_thickness + bar_depth",
         "under a seat: the tie's channel, plate_thickness, and the bar's groove"),
        ("boss_reach", "max(boss_depth; max(sunk + fixing * tie_need + (1 - fixing) * screw_need; "
                  "step_drop + flange_thickness + 0.5))",
         "the bosses' depth from the top face: boss_depth, or deeper where the fixing needs it"),
        ("foot", "-clearance - boss_reach", "the bosses' feet"),
    )
    checks = TopeakRailHousing.checks + (
        ("plate_width - block_width", "plate_width must be more than block_width"),
        ("flange_thickness", "flange_thickness must be positive"),
        ("block_depth - flange_thickness", "the flanges are thicker than the block"),
        ("boss_depth - flange_thickness", "boss_depth must be more than flange_thickness"),
        ("rows", "rows must be at least 1"),
        ("hole_spacing", "hole_spacing must be positive"),
        ("length - boss_width", "length must be more than boss_width"),
        ("inner_y - reach - mouth_hw - 1", "the innermost row cuts into the slot: raise "
                                           "row_spacing, or use an even number of rows"),
        ("plate_width / 2 - (rows - 1) * row_spacing / 2 - reach - 1",
         "the outer rows' holes or tie slots leave under 1 mm to the plate's edge"),
        ("head_r - screw_r", "head_r must be more than screw_r"),
        ("bore_r - screw_r", "bore_r must be more than screw_r"),
        ("fixing > 0 ? flange_thickness - tie_channel - 1 : 1", "the tie channel is too deep"),
        ("bar_r", "bar_squeeze leaves no groove"),
        ("bar_depth", "bar_depth must be positive"),
        ("bar_r - bar_depth + 0.000001", "bar_depth must be no more than the bar's radius"),
        ("fixing * (1 - fixing) == 0 ? 1 : 0", "fixing must be 0 or 1"),
        ("bar_type * (1 - bar_type) == 0 ? 1 : 0", "bar_type must be 0 or 1"),
        ("hole_type * (1 - hole_type) * (2 - hole_type) == 0 ? 1 : 0", "hole_type must be 0, 1 or 2"),
        ("step_width - block_width", "step_width must be at least block_width"),
        ("plate_width - step_width + 0.000001", "step_width must be no more than plate_width"),
        ("step_drop + 0.000001", "step_drop can't be negative"),
    )
    fits = (("topeak_rail", "a rail slid in, built at the same origin"),)
    shape_on_page = False
    derived_on_page = True
    # The housing's profile corners: construction only (its own page has them).
    page_hidden = ("t_tip", "t_root", "tip_hw", "root_hw", "width_check", "grow", "floor_hw", "mouth_hw", "lip_end")
    # Under "Section", cut across at the first fixings: the slot, the block,
    # the flanges and a boss and its hole in each row.
    section_on_page = True
    section_cutaway = ("first_x", "plate_width")
    iso = (
        (("0", "-plate_width / 2", "top"), ("length", "-plate_width / 2", "top"), "-y", 1, "length"),
        (("length", "-plate_width / 2", "top"), ("length", "plate_width / 2", "top"), "+x", 2, "plate_width"),
    )
    views = (
        # Along x, from the front: the length and the fixings' spacing.
        ("front", "u", ("0", "-plate_width / 2", "foot"), ("length", "-plate_width / 2", "foot"), 2, "length"),
        ("front", "u", ("first_x", "first_y", "foot"), ("first_x + hole_spacing", "first_y", "foot"), 1,
         "hole_spacing"),
        # Across y, from the side: the widths, the rows' spacing, the flange.
        ("side", "u", ("length", "-plate_width / 2", "foot"), ("length", "plate_width / 2", "foot"), 2, "plate_width"),
        ("side", "u", ("length", "first_y", "foot"), ("length", "first_y + row_spacing", "foot"), 1, "row_spacing"),
        ("side", "u", ("length", "-block_width / 2", "top"), ("length", "block_width / 2", "top"), -1, "block_width"),
        ("side", "v", ("length", "plate_width / 2", "top - flange_thickness"), ("length", "plate_width / 2", "top"),
         -1, "flange_thickness"),
    )

    @classmethod
    def body(cls, b):
        made = TopeakRailHousing.body(b)
        if made is None:
            return None
        block, tools = made
        flange = ("-clearance - flange_thickness", "-clearance")
        low = ("-clearance - step_drop - flange_thickness", "-clearance - step_drop")
        flanges = b.fuse("flanges", [
            b.box("flange_mid", ("0", "length"), ("-step_width / 2", "step_width / 2"), flange)] + [
            b.box(f"flange_{k}", ("0", "length"), ys, low) for k, ys in steps()] + gussets(b))
        boss = b.cone("boss", "z", ("0", "0"), "boss_width / 2",
                      "boss_width / 2 + boss_reach - flange_thickness + 0.5",
                      ("foot", "-clearance - flange_thickness + 0.5"))
        bosses = grid(b, "bosses", boss)
        # The bosses widen past the plate's edges and ends: keep what's inside.
        outline = b.fuse("outline", [
            b.box("outline_mid", ("0", "length"), ("-step_width / 2", "step_width / 2"), ("foot - 1", "1"))] + [
            b.box(f"outline_{k}", ("0", "length"), ys, ("foot - 1", "-clearance - step_drop"))
            for k, ys in steps()])
        plate = b.common("plate", [b.fuse("solid", [block, flanges, bosses] + top_gussets(b)),
                                   b.fuse("outline_all", [outline] + [
                                       b.box(f"outline_corner_{k}", ("0", "length"), ys,
                                             ("-clearance - step_drop - 0.01", f"-clearance - step_drop + {CORNER} + 0.02"))
                                       for k, ys in corners()])])
        return plate, tools + [grid(b, "fixings", fixing_tool(b)), grooves(b)]


def gussets(b):
    """Under each step, along x: a 45 degree gusset from the upper flange's underside,
    `step_drop` inside the step, down to the lower flange's underside at the step,
    so the section through the step is the full flange_thickness + step_drop, not
    just where the two flanges overlap. With no step it sits far off."""
    g, off = "max(step_drop; 0.01)", away("step_drop")
    under = "-clearance - flange_thickness"
    out = []
    for k, sign in (("lo", "-"), ("hi", "")):
        y = lambda e: f"{sign}(step_width / 2 + ({e})) + {off}"  # noqa: E731
        out.append(b.prism(f"gusset_{k}", [(y(f"-{g}"), f"{under} + 0.01"), (y("0.01"), f"{under} + 0.01"),
                                           (y("0.01"), f"{under} - {g}")], "yz", ("0", "length")))
    return out


CORNER = "max(min(step_fillet; step_drop); 0.01)"


def corners():
    """Across y, round each step's top corner: what the top gussets may fill."""
    return (("lo", (f"-(step_width / 2 + {CORNER} + 0.01)", "-(step_width / 2 - 0.01)")),
            ("hi", ("step_width / 2 - 0.01", f"step_width / 2 + {CORNER} + 0.01")))


def top_gussets(b):
    """In each step's top corner, along x: a 45 degree gusset `step_fillet` across,
    from the step's face out over the lower flange. With no step it sits far below,
    where the outline drops it."""
    g, off = CORNER, away("step_drop")
    low = f"-clearance - step_drop - {off}"
    out = []
    for k, sign in (("lo", "-"), ("hi", "")):
        y = lambda e: f"{sign}(step_width / 2 + ({e}))"  # noqa: E731
        out.append(b.prism(f"top_gusset_{k}", [(y("-0.01"), f"{low} - 0.01"), (y(g), f"{low} - 0.01"),
                                               (y("-0.01"), f"{low} + {g} + 0.01")], "yz", ("0", "length")))
    return out


def steps():
    """The flanges beyond step_width, each side: overlapping the middle a little, so
    with no step they're never empty."""
    return (("lo", ("-plate_width / 2", "-step_width / 2 + 0.01")),
            ("hi", ("step_width / 2 - 0.01", "plate_width / 2")))


def teardrop(b, suffix, r, span, y="0"):
    """A hole along z, radius `r` at (0, `y`), with a 45 degree point towards +x,
    so it prints standing on its x = 0 end."""
    c = f"({r}) * {1 / ROOT2:.10f}"
    point = b.prism(f"{suffix}_point", [(c, f"({y}) - {c}"), (f"({r}) * {ROOT2:.10f}", y),
                                        (c, f"({y}) + {c}"), ("0", y)], "xy", span)
    return b.fuse(suffix, [b.cylinder(f"{suffix}_round", "z", ("0", y), r, span), point])


def fixing_tool(b):
    """One fixing's cuts at (0, 0): the screw hole and its countersink or
    counterbore, or the two tie slots and their channel. What isn't in use sits
    far off and cuts nothing, so `fixing` and `hole_type` switch live."""
    # Plain arithmetic, no conditional inside the comparison away() makes: FreeCAD
    # drops the brackets round one when it saves, changing what it means.
    screw = "(1 - fixing) * hole_type"
    sink = "(1 - fixing) * hole_type * (2 - hole_type)"
    bore = "(1 - fixing) * hole_type * (hole_type - 1)"
    head_top = "seat - head_sink"
    parts = [
        teardrop(b, "shank", "screw_r", ("foot - 1", "1"), away(screw)),
        teardrop(b, "sink_top", "head_r", (head_top, "1"), away(sink)),
        b.cone("sink", "z", ("0", away(sink)), "screw_r", "head_r",
               (f"{head_top} - (head_r - screw_r)", head_top)),
        teardrop(b, "bore", "bore_r", ("seat - bore_depth", "1"), away(bore)),
    ]
    off = away("fixing")
    for side, sign in (("lo", "-"), ("hi", "")):
        yc = f"{sign}tie_y + {off}"
        parts.append(b.prism(f"tie_{side}", [
            ("-tie_width / 2", f"{yc} - tie_thickness / 2"), ("tie_width / 2", f"{yc} - tie_thickness / 2"),
            ("tie_width / 2 + tie_thickness / 2", yc),
            ("tie_width / 2", f"{yc} + tie_thickness / 2"), ("-tie_width / 2", f"{yc} + tie_thickness / 2")],
            "xy", ("foot - 1", "1")))
    # The channel across the top, in (z, x): its upper (+x) side at 45 degrees.
    ch = "tie_channel"
    parts.append(b.prism("channel", [
        ("seat - tie_channel", "-tie_width / 2"), ("seat - tie_channel", "tie_width / 2"),
        ("seat", f"tie_width / 2 + {ch}"), ("1", f"tie_width / 2 + {ch} + 1 - seat"), ("1", "-tie_width / 2")],
        "zx", (f"-tie_y - tie_thickness / 2 + {off}", f"tie_y + tie_thickness / 2 + {off}")))
    return b.fuse("fixing", parts)


def grid(b, suffix, base):
    """`base`, made at (0, 0), at every fixing: `per_row` along x, `rows` across y."""
    along = b.array(f"{suffix}_row", base, "x", "per_row", "first_x", "hole_spacing")
    return b.array(suffix, along, "y", "rows", "first_y", "row_spacing")


def grooves(b):
    """The bars' grooves along each row, under the bosses: round or square, the
    one not in use far off, so `bar_type` switches live; none with screws."""
    rnd, sq = away("fixing * (1 - bar_type)"), away("fixing * bar_type")
    groove = b.fuse("groove", [
        b.cylinder("groove_round", "x", (rnd, "foot + bar_depth - bar_r"), "bar_r", ("-1", "length + 1")),
        b.box("groove_square", ("-1", "length + 1"), (f"{sq} - bar_r", f"{sq} + bar_r"),
              ("foot - 1", "foot + bar_depth")),
    ])
    return b.array("grooves", groove, "y", "rows", "first_y", "row_spacing")
