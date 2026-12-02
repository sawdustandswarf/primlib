"""HYBRID_CASE_TOP -- the hybrid case above its split: the lid."""

from primlib.assemblies.hybrid_case import CORNER_BIND, PLYWOOD, SIDE, FRONT, edge_run
from primlib.recipe import Assembly, Param, Part, facing

# The corners: (name, far in x, far in y, turns), under the top panel.
CORNERS = [
    ("Corner_Left_Front_Top", False, False, facing("-z", "+y")),
    ("Corner_Right_Front_Top", True, False, facing("-z", "-x")),
    ("Corner_Left_Rear_Top", False, True, facing("-z", "+x")),
    ("Corner_Right_Rear_Top", True, True, facing("-z", "-y")),
]

# The edges: (name, run part, start, turns), as the case's; z from the split.
EDGES = [
    ("Edge_X_Top_Front", "edge_x", ("reach", "0", "height"), facing("+x", "-z")),
    ("Edge_X_Top_Rear", "edge_x", ("reach", "width", "height"), facing("+x", "-y")),
    ("Edge_Y_Left_Top", "edge_y", ("0", "reach", "height"), facing("+y", "+x")),
    ("Edge_Y_Right_Top", "edge_y", ("length", "reach", "height"), facing("+y", "-z")),
] + [
    (f"Edge_Z_{side}_Upper", "edge_z", (x, y, "0"), turns)
    for side, x, y, turns in (("Front_Left", "0", "0", []), ("Rear_Left", "0", "width", facing("+z", "-y")),
                              ("Front_Right", "length", "0", facing("+z", "+y")),
                              ("Rear_Right", "length", "width", facing("+z", "-x")))
]

PANELS = [
    ("Panel_Top", "panel_floor", ("panel_gap", "panel_gap", "height"), []),
    ("Panel_Left_Upper", "panel_side", ("0", "panel_gap", "0"), SIDE),
    ("Panel_Right_Upper", "panel_side", ("length + panel_t", "panel_gap", "0"), SIDE),
    ("Panel_Front_Upper", "panel_front", ("panel_gap", "0", "0"), FRONT),
    ("Panel_Rear_Upper", "panel_front", ("panel_gap", "width + panel_t", "0"), FRONT),
]


class HybridCaseTop(Assembly):
    """The hybrid case above its split (`hybrid_case`'s lid): four corners
    under the top panel, the top X and Y edges, the Z edges down to the
    split and the panels, `length` by `width` by `height` inside, z from
    the split. A fixed set of parts: an assembly under docs/PLAN.md's C5
    rule."""

    title = "Hybrid case, top"
    params = (
        Param("length", "350", "inside, along x"),
        Param("width", "260", "inside, along y"),
        Param("height", "70", "inside, from the split to the top"),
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
        Param("key_z", "'F", "the Z edges' pieces, from the split"),
    )
    first_order = ("length", "width", "height", "panel_t", "key_x", "key_y", "key_z")
    groups = (
        ("Box", ("length", "width", "height", "panel_t")),
        ("Corners", ("corner_size", "skin", "panel_gap", "bevel", "chamfer", "glue", "glue_ridge")),
        ("Screws", ("drill_rows", "drill_spacing", "drill_inset", "screw_r", "head_r", "head_h", "screw_len")),
        ("Edges", ("edge_size", "gap", "min_fit", "nominal_spacing", "min_spacing", "small", "medium", "large",
                   "key_x", "key_y", "key_z")),
    )
    derived = (
        ("reach", "corner_size - (panel_t + skin)", "how far a corner reaches along an edge from the inside face"),
        ("panel_l", "length - 2 * panel_gap", "the top, front and rear panels' length"),
        ("panel_w", "width - 2 * panel_gap", "the top, left and right panels' width"),
        ("side_h", "height - panel_gap", "the side panels' height"),
    )
    checks = (
        ("height - reach", "the top is lower than its corners: raise height"),
    )
    parts = (
        Part("corner", "box_corner", CORNER_BIND, colour=(0.25, 0.30, 0.38), to_print=True),
        Part("edge_x", "edge_run", edge_run("length - 2 * reach", "key_x", "1", "1"), to_print=True),
        Part("edge_y", "edge_run", edge_run("width - 2 * reach", "key_y", "1", "1"), to_print=True),
        Part("edge_z", "edge_run", edge_run("height - reach", "key_z", "0", "1"), to_print=True),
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
            at = ("length" if fx else "0", "width" if fy else "0", "height")
            out.append(r.instance(name, "corner", at=at, turn=turns))
        for name, part, at, turns in PANELS + EDGES:
            out.append(r.instance(name, part, at=at, turn=turns))
        return r.group("top", out)
