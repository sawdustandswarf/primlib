"""HYBRID_CASE_BOTTOM -- the hybrid case below its split: the base, with
the rail under it."""

from primlib.assemblies.hybrid_case import (
    ALONG_Y, CORNER_BIND, PLYWOOD, RAIL_ROW, SECTION, SCREWS, SIDE, FRONT, edge_run,
)
from primlib.recipe import Recipe, Param, Part, facing

# The corners: (name, far in x, far in y, turns), on the floor.
CORNERS = [
    ("Corner_Left_Front_Bottom", False, False, []),
    ("Corner_Right_Front_Bottom", True, False, facing("+z", "+y")),
    ("Corner_Left_Rear_Bottom", False, True, facing("+z", "-y")),
    ("Corner_Right_Rear_Bottom", True, True, facing("+z", "-x")),
]

# The edges: (name, run part, start, turns), as the case's.
EDGES = [
    ("Edge_X_Bottom_Front", "edge_x", ("reach", "0", "0"), facing("+x", "+y")),
    ("Edge_X_Bottom_Rear", "edge_x", ("reach", "width", "0"), facing("+x", "+z")),
] + [
    (f"Edge_Z_{side}_Lower", "edge_z", (x, y, "reach"), turns)
    for side, x, y, turns in (("Front_Left", "0", "0", []), ("Rear_Left", "0", "width", facing("+z", "-y")),
                              ("Front_Right", "length", "0", facing("+z", "+y")),
                              ("Rear_Right", "length", "width", facing("+z", "-x")))
]
# Plain bottom Y edges, where the rail isn't.
EDGES_Y = [
    ("Edge_Y_Left_Bottom", "edge_y", ("0", "reach", "0"), facing("+y", "+z")),
    ("Edge_Y_Right_Bottom", "edge_y", ("length", "reach", "0"), facing("+y", "-x")),
]

PANELS = [
    ("Panel_Bottom", "panel_floor", ("panel_gap", "panel_gap", "-panel_t"), []),
    ("Panel_Left_Lower", "panel_side", ("0", "panel_gap", "panel_gap"), SIDE),
    ("Panel_Right_Lower", "panel_side", ("length + panel_t", "panel_gap", "panel_gap"), SIDE),
    ("Panel_Front_Lower", "panel_front", ("panel_gap", "0", "panel_gap"), FRONT),
    ("Panel_Rear_Lower", "panel_front", ("panel_gap", "width + panel_t", "panel_gap"), FRONT),
]


class HybridCaseBottom(Recipe):
    """The hybrid case below its split (`hybrid_case`'s base): four corners
    on the floor, the bottom X edges, the Z edges up to `height` (the
    split) and the panels, `length` by `width` by `height` inside.

    **The rail** (`rail_on`): a Topeak rail under the bottom panel, centred,
    its middle sections keyed (`key_rail`, rail_run) between two end pieces
    (rail_end) that are one with the bottom Y edges above them. With it on,
    each bottom Y edge is a plain piece from the corner, a piece notched
    `notch_width` wide to clear the rack, the end piece, and the same again
    to the rear. A box too narrow for the notch drops the rail: its support
    deepens until the rack passes `notch_clear` under the edges, which
    aren't cut, and the notched pieces go. Too narrow even for that, or with
    the rail off, the bottom Y edges are plain edge runs. The mounting plate
    (`mount_on`, rail_mount_plate) sits on the rail, centred. The strap's
    catches (`strap_on`, strap_anchor) sit on the end panels, `strap_gap`
    under the top. These choices make
    what is placed depend on the values: it is a recipe under docs/PLAN.md's
    C5 rule."""

    title = "Hybrid case, bottom"
    params = (
        Param("length", "350", "inside, along x"),
        Param("width", "260", "inside, along y"),
        Param("height", "110", "inside, from the floor to the split"),
        Param("panel_t", "6.5", "the plywood's thickness"),
        Param("corner_size", "40", "a corner across each wall, from the outside face"),
        Param("skin", "5", "the wall over the panels' outsides"),
        Param("panel_gap", "3", "how far the panels stop short of the inside corner"),
        Param("bevel", "15", "the 45 degree bevel across each outside edge"),
        Param("chamfer", "0.5", "on the outward square edges"),
        Param("glue", "0", "pockets this deep behind the ridges; 0 for none (plywood)"),
        Param("glue_ridge", "0.6", "the ridges the panels sit on"),
        Param("drill_rows", "2", "a corner's rows of holes each way, on each face"),
        Param("drill_spacing", "12", "between a corner's holes, each way"),
        Param("drill_inset", "6", "the first hole from the inside corner, past the panel gap"),
        Param("screw_r", "1.4", "the screw hole"),
        Param("head_r", "2.75", "the countersink at the outside face"),
        Param("head_h", "2.7", "the countersink's depth"),
        Param("screw_len", "20", "the hole's length from the outside face"),
        Param("edge_size", "27", "an edge across its section, from the outside face"),
        Param("gap", "0.2", "between edge pieces, and between a piece and a corner"),
        Param("min_fit", "10", "the shortest fit piece"),
        Param("nominal_spacing", "30", "the longest screw pitch along an edge"),
        Param("min_spacing", "7", "under this between an edge's end holes, one middle hole"),
        Param("small", "20", "an S edge piece"),
        Param("medium", "35", "an M edge piece"),
        Param("large", "50", "an L edge piece"),
        Param("key_x", "'F", "the X edges' pieces (along the length), from the left corner"),
        Param("key_y", "'F", "the Y edges' pieces (along the width), from the front corner"),
        Param("key_z", "'F", "the Z edges' pieces, from the bottom corner"),
        Param("rail_on", "1", "1 shows the rail, 0 leaves it off"),
        Param("key_rail", "'F", "the rail's middle sections, from the left end piece"),
        Param("notch_width", "125", "across the bottom Y edges, centred, to clear the rack"),
        Param("rack_gap", "0.15", "the rack's top face below the rail's root, seated"),
        Param("notch_clear", "1", "the notch's face above the rack's top face"),
        Param("drop_on", "15", "at each end, after the bevel: the tongue cut back to a key that drops into the rack"),
        Param("taper", "10", "after the drop-on: the tongue widens back to full size"),
        Param("drop_clear", "0.5", "the key inside the tongue's neck, each side"),
        Param("drop_chamfer", "1", "45 degrees on the key's tip edges"),
        Param("rail_screws", "1", "1: two rows of screws up through the rail into the bottom panel; 0 none"),
        Param("mount_on", "1", "1 puts the mounting plate on the rail, 0 leaves it off"),
        Param("mount_length", "150", "the mounting plate, along the rail"),
        Param("mount_width", "140", "the mounting plate, across: its flanges reach out to this"),
        Param("mount_fixing", "0", "the mounting plate to the rack: 0 screws, 1 cable ties"),
        Param("mount_rows", "2", "the mounting plate's rows of fixings, along the rail, centred"),
        Param("mount_row_spacing", "120", "between the mounting plate's rows"),
        Param("mount_hole_spacing", "50", "along each row: as many fixings as fit, centred"),
        Param("mount_bar_type", "0", "cable ties: the rack's bars, 0 round, 1 square"),
        Param("mount_bar_size", "10", "cable ties: the bar's diameter, or its width"),
        Param("strap_on", "1", "1 puts a strap catch on each end panel of the base, 0 leaves them off"),
        Param("strap_gap", "1", "each catch's rail plate, its top end below the split"),
        Param("edge_odd", "12.5", "tunable: an edge piece this long, printed on its own, not placed"),
        Param("notch_odd", "=edge_odd", "tunable: a notched bottom Y edge piece (the rack's notch, no bottom screws)"),
        Param("rail_odd", "=edge_odd", "tunable: a rail middle section, to go with the edge piece"),
    )
    first_order = ("length", "width", "height", "panel_t", "key_x", "key_y", "key_z", "rail_on", "key_rail")
    groups = (
        ("Box", ("length", "width", "height", "panel_t")),
        ("Corners", ("corner_size", "skin", "panel_gap", "bevel", "chamfer", "glue", "glue_ridge")),
        ("Screws", ("drill_rows", "drill_spacing", "drill_inset", "screw_r", "head_r", "head_h", "screw_len")),
        ("Edges", ("edge_size", "gap", "min_fit", "nominal_spacing", "min_spacing", "small", "medium", "large",
                   "key_x", "key_y", "key_z")),
        ("Rail", ("rail_on", "key_rail", "notch_width", "rack_gap", "notch_clear", "drop_on", "taper", "drop_clear",
                  "drop_chamfer", "rail_screws")),
        ("Mounting plate", ("mount_on", "mount_length", "mount_width", "mount_fixing", "mount_rows",
                            "mount_row_spacing", "mount_hole_spacing", "mount_bar_type", "mount_bar_size")),
        ("Strap catches", ("strap_on", "strap_gap")),
        ("Tunable parts", ("edge_odd", "notch_odd", "rail_odd")),
    )
    fixed = (("rail_w", "rail_end.rail_w", "the rail's modelled width (printed narrower by its printer_width_offset)"),
             ("rail_depth", "rail_end.depth", "the rail's tongue, root to tip"),
             ("mount_clear", "mount_plate.clearance", "the mounting plate's gap round the rail"),
             ("catch_reach", "strap_rail.screw_l + strap_rail.head_sink - strap_rail.rail_depth + strap_rail.tip_min",
              "a strap catch's screw, from its rails' tips to the panel's far face, short by its tip_min"),
             ("rail_key_hw", "rail_end.width / 2 + rail_end.tip_radius / tan(30) - rail_end.tip_radius "
                             "- rail_end.depth / tan(60) + 1 / tan(30) - 1",
              "the rail's root half-width with its radius: the drop-on key's at the neck"))
    derived = (
        ("reach", "corner_size - (panel_t + skin)", "how far a corner reaches along an edge from the inside face"),
        ("panel_l", "length - 2 * panel_gap", "the bottom, front and rear panels' length"),
        ("panel_w", "width - 2 * panel_gap", "the bottom, left and right panels' width"),
        ("side_h", "height - panel_gap", "the side panels' height"),
        ("rail_dropped", "(width - notch_width) / 2 - reach - 1.5 * gap < min_fit ? 1 : 0",
         "1: too narrow for the notch; the rail drops below the edges, which aren't cut"),
        ("rail_base", "rail_dropped > 0 ? max(2; skin - rack_gap + notch_clear) : 2",
         "the rail's support: dropped, deep enough that the rack passes notch_clear under the edges"),
        ("rail_span", "rail_dropped > 0 ? rail_w + gap : notch_width",
         "the notch; dropped, no notch pieces: plain pieces from the corners to the end piece"),
        ("rail_plain", "(width - rail_span) / 2 - reach - 1.5 * gap", "a plain piece, from the corner to the notch"),
        ("rail_show", "rail_on > 0 ? (rail_plain < min_fit - 0.001 ? 0 : 1) : 0",
         "rail_on, unless the box is too narrow for even the dropped rail's pieces"),
        ("rail_notch", "(rail_span - rail_w) / 2 - 1.5 * gap", "a notched piece, from the notch's end to the end piece"),
        ("notch_depth", "rail_dropped > 0 ? 0 : skin - rail_base - rack_gap + notch_clear",
         "cut from the bottom Y edges' underside"),
        ("end_length", "max(corner_size; bevel * cos(45) + rail_base + rail_depth - skin + drop_on + taper + 1)",
         "an end piece's tongue, from the outside face"),
        ("rail_run", "length + 2 * (panel_t + skin) - 2 * end_length", "between the end pieces"),
        ("rail_screw_y", "(19.95 / 2 + rail_key_hw - drop_clear - drop_chamfer) / 2",
         "each screw row off the centre line: midway between the groove and the drop-on key's side"),
        ("n0", "(width - rail_span) / 2", "the notch's front end"),
        ("catch_base", "max(1; catch_reach - panel_t)",
         "a strap catch's rail plate, thick enough that its screws stop short of the panel's far face"),
        ("catch_x", "panel_t + catch_base", "a strap catch's rails' root, out from the inside face"),
        ("y0", "(width - rail_w) / 2", "the end piece's front side"),
    )
    checks = (
        ("height - reach", "the bottom is lower than its corners: raise height"),
    )
    parts = (
        Part("corner", "box_corner", CORNER_BIND, colour=(0.25, 0.30, 0.38), to_print=True),
        Part("edge_x", "edge_run", edge_run("length - 2 * reach", "key_x", "1", "1"), to_print=True),
        Part("edge_y", "edge_run", edge_run("width - 2 * reach", "key_y", "1", "1"), to_print=True),
        Part("edge_z", "edge_run", edge_run("height - reach", "key_z", "1", "0"), to_print=True),
        Part("rail_end", "rail_end", dict({"size": "edge_size", "notch": "notch_depth", "corner_size": "corner_size",
                                           "nominal_spacing": "nominal_spacing", "min_spacing": "min_spacing",
                                           "screws": "rail_screws", "base_depth": "rail_base", "drop_on": "drop_on",
                                           "taper": "taper", "drop_clear": "drop_clear",
                                           "drop_chamfer": "drop_chamfer"}, **SECTION, **SCREWS), to_print=True),
        Part("rail_plain", "box_edge", dict({"length": "rail_plain", "size": "edge_size",
                                             "nominal_spacing": "nominal_spacing", "min_spacing": "min_spacing"},
                                            **SECTION, **SCREWS), colour=(0.80, 0.80, 0.78), to_print=True),
        Part("rail_notch", "box_edge", dict({"length": "rail_notch", "size": "edge_size",
                                             "relief": "notch_depth", "holes_x": "0",
                                             "nominal_spacing": "nominal_spacing", "min_spacing": "min_spacing"},
                                            **SECTION, **SCREWS), colour=(0.80, 0.80, 0.78), to_print=True),
        Part("sections", "rail_run", {"run": "rail_run", "key": "key_rail", "fallback": "<<F>>", "small": "small",
                                      "medium": "medium", "large": "large", "gap": "gap", "min_fit": "min_fit",
                                      "base_depth": "rail_base", "screws": "rail_screws", "screw_y": "rail_screw_y",
                                      "drill_inset": "drill_inset", "nominal_spacing": "nominal_spacing",
                                      "min_spacing": "min_spacing", "screw_r": "screw_r", "head_r": "head_r",
                                      "head_h": "head_h"}, to_print=True),
        # The box slides on over the plate: beside the rail the notched pieces clear its top
        # face already; beyond them its flanges step down so the plain pieces pass
        # notch_clear over them, the step's gusset only as wide as the room before them.
        # Dropped, nothing is notched and the step is 0 deep: no step (a narrower one
        # would fall inside the slot's block).
        Part("mount_plate", "rail_mount_plate", {"length": "mount_length", "plate_width": "mount_width",
                                                 "fixing": "mount_fixing", "rows": "mount_rows",
                                                 "row_spacing": "mount_row_spacing",
                                                 "hole_spacing": "mount_hole_spacing", "bar_type": "mount_bar_type",
                                                 "bar_size": "mount_bar_size",
                                                 "step_width": "rail_dropped > 0 ? mount_width : min(mount_width; rail_span - 2 * notch_clear)",
                                                 "step_fillet": "notch_clear + gap / 2",
                                                 "step_drop": "max(0; skin + notch_clear - rail_base - mount_clear)"},
             to_print=True),
        # The strap's catches: strap_anchor's rail plate, housing (with the strap's back) and leaves locked.
        Part("strap_rail", "strap_anchor", {"ply": "panel_t", "rail_base": "catch_base"}, pieces=("rail",),
             to_print=True),
        # The housing prints with its web support; the leaves print as laid out to print.
        Part("strap_housing", "strap_anchor", {"ply": "panel_t", "rail_base": "catch_base"}, pieces=("housing",),
             to_print=True, prints=("housing", "web_support")),
        Part("strap_leaves", "strap_anchor", {"ply": "panel_t", "rail_base": "catch_base"}, pieces=("leaf_locked",),
             to_print=True, prints=("leaf",)),
        # Tunable: printed on their own at any length; not placed.
        Part("edge_odd", "box_edge", dict({"length": "edge_odd", "size": "edge_size",
                                           "nominal_spacing": "nominal_spacing", "min_spacing": "min_spacing"},
                                          **SECTION, **SCREWS), to_print=True),
        Part("notch_odd", "box_edge", dict({"length": "notch_odd", "size": "edge_size", "relief": "notch_depth",
                                            "holes_x": "0", "nominal_spacing": "nominal_spacing",
                                            "min_spacing": "min_spacing"}, **SECTION, **SCREWS), to_print=True),
        Part("rail_odd", "topeak_rail", {"length": "rail_odd", "base_width": "-1", "end_taper": "0",
                                         "base_depth": "rail_base", "printer_width_offset": "0.2",
                                         "screws": "rail_screws", "screw_y": "rail_screw_y",
                                         "drill_inset": "drill_inset", "nominal_spacing": "nominal_spacing",
                                         "min_spacing": "min_spacing", "screw_r": "screw_r", "head_r": "head_r",
                                         "head_h": "head_h"}, to_print=True),
        Part("panel_floor", "panel", {"length": "panel_l", "width": "panel_w", "thickness": "panel_t"},
             colour=PLYWOOD),
        Part("panel_side", "panel", {"length": "side_h", "width": "panel_w", "thickness": "panel_t"},
             colour=PLYWOOD),
        Part("panel_front", "panel", {"length": "panel_l", "width": "side_h", "thickness": "panel_t"},
             colour=PLYWOOD),
    )

    @classmethod
    def place(cls, r):
        out = []
        for name, fx, fy, turns in CORNERS:
            at = ("length" if fx else "0", "width" if fy else "0", "0")
            out.append(r.instance(name, "corner", at=at, turn=turns))
        for name, part, at, turns in PANELS + EDGES:
            out.append(r.instance(name, part, at=at, turn=turns))
        plain_y = [r.instance(name, part, at=at, turn=turns) for name, part, at, turns in EDGES_Y]
        rail = [r.instance("Rail", "sections", at=("end_length - (panel_t + skin)", "width / 2", "-panel_t - rail_base"))]
        plate = r.instance("MountPlate_on_rail", "mount_plate",
                           at=("length / 2 - mount_length / 2", "width / 2", "-panel_t - rail_base"))
        rail.append(r.choose("mount_on", plate))
        for side in ("Left", "Right"):
            notched = []
            for piece, part, start in RAIL_ROW:
                if side == "Right":
                    piece = piece.replace("Front", "R_").replace("Rear", "Front").replace("R_", "Rear")
                if part == "rail_end":
                    at, turns = ("0", "width / 2", "0"), []
                else:
                    at, turns = ("0", start, "0"), list(ALONG_Y)
                if side == "Right":
                    at = ("length", "width / 2" if start is None else f"width - ({start})", "0")
                    turns = facing("-y", "+z") if turns else facing("+z", "-x")
                placed = r.instance(f"Rail_{side}_{piece}", part, at=at, turn=turns)
                (notched if part == "rail_notch" else rail).append(placed)
            # Dropped, the notched pieces go: the plain pieces reach the end piece.
            rail.append(r.choose("1 - rail_dropped", r.group(f"notched_{side.lower()}", notched)))
        out.append(r.choose("rail_show", r.group("rail", rail), r.group("bottom_y", plain_y)))
        # A catch on each end panel: its z (from the rails' tips to the panel) out of the
        # case, its x (down the rails from their top end) down; the right half round.
        catches = []
        for side, x, turns in (("Left", "-catch_x", facing("+x", "-z")),
                               ("Right", "length + catch_x", facing("-x", "-z"))):
            for piece, part in (("rail", "strap_rail"), ("housing", "strap_housing"),
                                ("leaf_locked", "strap_leaves")):
                catches.append(r.instance(f"StrapCatch_{side}_{piece}", part,
                                          at=(x, "width / 2", "height - strap_gap"), turn=turns))
        out.append(r.choose("strap_on", r.group("strap", catches)))
        return r.group("bottom", out)
