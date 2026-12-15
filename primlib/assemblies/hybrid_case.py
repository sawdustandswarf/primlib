"""HYBRID_CASE -- the hybrid case, the library's worked example, as an
assembly: printed corners and keyed edge runs holding plywood panels, the
part above the split a lid on its hinge line."""

from primlib.recipe import Assembly, Param, Part, facing

# box_edge's and box_corner's section and screws, bound from the case's names.
SECTION = {"panel_t": "panel_t", "skin": "skin", "panel_gap": "panel_gap", "bevel": "bevel",
           "chamfer": "chamfer", "glue": "glue", "glue_ridge": "glue_ridge"}
SCREWS = {"drill_inset": "drill_inset", "screw_r": "screw_r", "head_r": "head_r", "head_h": "head_h",
          "screw_len": "screw_len"}

# A side panel stands with its thickness out along -x, a front or rear one
# along -y; a panel lies flat (length along x, width along y, thickness up
# z) before it is turned. (The halves' panels.)
SIDE, FRONT = facing("-x", "+z"), facing("-y", "+x")

# box_corner bound from a case's (or half's) names.
CORNER_BIND = dict({"size": "corner_size", "drill_rows": "drill_rows", "drill_spacing": "drill_spacing"},
                   **SECTION, **SCREWS)

PLYWOOD = (0.85, 0.72, 0.52)

# With the rail on, each bottom Y edge is these, front to rear: (piece, part,
# start along the left edge from the front). The end piece (rail_end) sits at
# the rail's centre line; the others are box_edge's turned along +y, their -x
# wall down. The right edge is the left turned half round about z.
RAIL_ROW = [
    ("PlainFront", "rail_plain", "reach + gap"),
    ("NotchFront", "rail_notch", "n0 + gap / 2"),
    ("End", "rail_end", None),
    ("NotchRear", "rail_notch", "y0 + rail_w + gap"),
    ("PlainRear", "rail_plain", "width - n0 + gap / 2"),
]
ALONG_Y = facing("+y", "+z")     # box_edge's z along +y, its -x wall down, its -y wall out


def edge_run(run, key, lead_gap, end_gap):
    """An edge run's binds: `run` long, keyed by `key`, its gaps at the ends."""
    return dict({"run": run, "key": key, "fallback": "<<F>>", "small": "small", "medium": "medium",
                 "large": "large", "gap": "gap", "min_fit": "min_fit", "lead_gap": lead_gap,
                 "end_gap": end_gap, "size": "edge_size", "nominal_spacing": "nominal_spacing",
                 "min_spacing": "min_spacing"}, **SECTION, **SCREWS)


# The params the halves share with the case, each bound to the case's own.
_SHARED = ("length", "width", "panel_t", "corner_size", "skin", "panel_gap", "bevel", "chamfer", "glue",
           "glue_ridge", "drill_rows", "drill_spacing", "drill_inset", "screw_r", "head_r", "head_h", "screw_len",
           "edge_size", "gap", "min_fit", "nominal_spacing", "min_spacing", "small", "medium", "large", "key_x",
           "key_y")
_RAIL = ("rail_on", "key_rail", "notch_width", "rack_gap", "notch_clear", "drop_on", "taper", "drop_clear",
         "drop_chamfer", "rail_screws")
_MOUNT = ("mount_on", "mount_length", "mount_width", "mount_fixing", "mount_rows", "mount_row_spacing",
          "mount_hole_spacing", "mount_bar_type", "mount_bar_size")
_STRAP = ("strap_on", "strap_gap", "edge_odd", "notch_odd", "rail_odd")
BOTTOM_BIND = dict({n: n for n in _SHARED}, height="split_height", key_z="key_z_lower",
                   **{n: n for n in _RAIL + _MOUNT + _STRAP})
TOP_BIND = dict({n: n for n in _SHARED}, height="height - split_height", key_z="key_z_upper")


class HybridCase(Assembly):
    """The hybrid case: a box `length` by `width` by `height` inside, of
    plywood panels `panel_t` thick held by eight printed corners
    (box_corner) and sixteen keyed edge runs (edge_run, box_edge pieces),
    split at `split_height` into the base and a lid that opens by
    `open_angle` about the hinge line along the rear.

    Each edge type has its key (`key_x`, `key_y`, `key_z_lower`,
    `key_z_upper`): S, M and L pieces of fixed length, and F fit pieces
    sharing what's left; a key whose fit piece would be under `min_fit`
    falls back to F. The X and Y runs have a joint gap at both corners; the
    Z runs end flush at the split. The panels stop `panel_gap` short of the
    inside corners.

    **The rail** (`rail_on`): a Topeak rail under the bottom panel, centred,
    its middle sections keyed (`key_rail`, rail_run) between two end pieces
    (rail_end) that are one with the bottom Y edges above them. With it on,
    each bottom Y edge is a plain piece from the corner, a piece notched
    `notch_width` wide to clear the rack, the end piece, and the same again
    to the rear. A box too narrow for the notch drops the rail: its support
    deepens until the rack passes `notch_clear` under the edges, which
    aren't cut, and the notched pieces go. Too narrow even for that, the
    rail is left off.

    **The mounting plate** (`mount_on`, rail_mount_plate) is the rail's mate,
    fixed to the bike's rack: centred under the rail while it shows. Its
    flanges step down beyond the notch so the plain bottom Y edges pass
    `notch_clear` over them as the box slides on.

    **The shoulder strap's catches** (`strap_on`, strap_anchor: a rail_catch
    with the strap's back): one on each end panel of the base, centred
    across it, the rails up the panel and the rail plate's top end
    `strap_gap` under the split, so the lid opens with the strap on.

    **Tunable parts**, printed on their own and not placed, each its own
    length: an edge piece (`edge_odd`), a notched bottom Y edge piece
    (`notch_odd`), a rail middle section (`rail_odd`) and a T hinge
    (`hinge_odd`), to fill a gap the keys can't.

    **The hinge row** (`key_hinge`, hinge_run) runs between the rear Z
    edges at the split, its axis the lid's: S, M, L and fit hinges, and T,
    the little corner hinge, whose leaves shorten only to clear a corner.
    Each hinge's lid half turns with the lid. **Two rotary latches** sit on
    the front across the split, `latch_spacing` apart: base, knob and cap on
    the body, the lid plate on the lid.

    Its two halves are assemblies of their own, split at the joint:
    `hybrid_case_bottom` (with the rail) and `hybrid_case_top`, each in its
    own frame from its floor; the top is placed at `split_height` and turns
    with the latch plates. The hinge row and the latches cross the split,
    so they are the case's (docs/PLAN.md, C6).

    As the original case model builds it, its first order sizes the
    same: every part shown (P2.2c-e)."""

    title = "Hybrid case"
    params = (
        Param("length", "350", "inside, along x"),
        Param("width", "260", "inside, along y"),
        Param("height", "180", "inside, along z"),
        Param("split_height", "110", "where the lid splits off, from the inside floor"),
        Param("open_angle", "0", "how far the lid is open, degrees; 0 shut"),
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
        Param("key_z_lower", "'F", "the Z edges' pieces below the split, from the bottom corner"),
        Param("key_z_upper", "'F", "the Z edges' pieces above the split, from the split"),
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
        Param("hinge_odd", "13", "tunable: a T hinge this long (its ring pitch and leaves), printed whole"),
        Param("key_hinge", "'TFT", "the hinge row, from the left rear Z edge: S, M, L, F, and T the little one"),
        Param("hinge_pitch", "10", "the hinges' ring pitch; rings: the length over it, at least 2"),
        Param("hinge_side", "18", "each hinge leaf beyond its tab"),
        Param("hinge_little", "13", "the T hinge's length"),
        Param("hinge_pitch_little", "6.5", "the T hinge's ring pitch"),
        Param("latch_spacing", "=length / 3", "between the two latch knobs' axes, centred"),
    )
    first_order = ("length", "width", "height", "split_height", "open_angle", "panel_t", "key_x", "key_y",
                   "key_z_lower", "key_z_upper", "rail_on", "key_rail", "key_hinge", "latch_spacing")
    groups = (
        ("Box", ("length", "width", "height", "split_height", "open_angle", "panel_t")),
        ("Corners", ("corner_size", "skin", "panel_gap", "bevel", "chamfer", "glue", "glue_ridge")),
        ("Screws", ("drill_rows", "drill_spacing", "drill_inset", "screw_r", "head_r", "head_h", "screw_len")),
        ("Edges", ("edge_size", "gap", "min_fit", "nominal_spacing", "min_spacing", "small", "medium", "large",
                   "key_x", "key_y", "key_z_lower", "key_z_upper")),
        ("Rail", ("rail_on", "key_rail", "notch_width", "rack_gap", "notch_clear", "drop_on", "taper", "drop_clear",
                  "drop_chamfer", "rail_screws")),
        ("Mounting plate", ("mount_on", "mount_length", "mount_width", "mount_fixing", "mount_rows",
                            "mount_row_spacing", "mount_hole_spacing", "mount_bar_type", "mount_bar_size")),
        ("Strap catches", ("strap_on", "strap_gap")),
        ("Tunable parts", ("edge_odd", "notch_odd", "rail_odd", "hinge_odd")),
        ("Hinges and latches", ("key_hinge", "hinge_pitch", "hinge_side", "hinge_little", "hinge_pitch_little",
                                "latch_spacing")),
    )
    fixed = (("hinge_face", "hinges.F.face", "the hinge's axis to its mounting faces: the lid's hinge line behind "
                                             "the rear panels"),
             ("hinge_half", "hinges.F.plate / 2", "a hinge's axis to its leaf's side plate"),
             ("latch_plate", "latch_base.plate_w", "rotary_latch's plate width"),
             ("latch_joint", "latch_base.joint_y", "rotary_latch's split line above its origin"))
    derived = (
        ("reach", "corner_size - (panel_t + skin)", "how far a corner reaches along an edge from the inside face"),
        ("hinge_y", "width + panel_t + hinge_face", "the hinge line, front to back"),
        ("edge_reach", "edge_size - (panel_t + skin)", "how far an edge reaches along a wall from the inside face"),
        ("hinge_run", "length - 2 * edge_reach", "the hinge row, between the rear Z edges"),
        ("hinge_a_little", "min(hinge_side; height - split_height - reach - gap - hinge_half)",
         "the T hinge's lid leaf: as the others, or short of the top corner by the gap"),
        ("hinge_b_little", "min(hinge_side; split_height - reach - gap - hinge_half)",
         "the T hinge's base leaf: as the others, or short of the bottom corner by the gap"),
    )
    checks = (
        ("split_height - reach", "the split is inside the bottom corners: raise split_height"),
        ("height - split_height - reach", "the split is inside the top corners: lower split_height"),
        ("height - split_height - edge_reach - hinge_half - hinge_side >= 0 ? 1 : 0",
         "the lid is too short for the hinge leaves: lower split_height or hinge_side"),
        ("split_height - edge_reach - hinge_half - hinge_side >= 0 ? 1 : 0",
         "the base is too short for the hinge leaves: raise split_height or lower hinge_side"),
        ("hinge_a_little >= 0 ? 1 : 0", "the lid is too short for the T hinge"),
        ("hinge_b_little >= 0 ? 1 : 0", "the base is too short for the T hinge"),
        ("latch_spacing >= latch_plate + gap ? 1 : 0", "the latches overlap: raise latch_spacing"),
        ("(length - latch_spacing - latch_plate) / 2 >= edge_reach ? 1 : 0",
         "a latch reaches a front Z edge: lower latch_spacing"),
    )
    parts = (
        Part("bottom", "hybrid_case_bottom", BOTTOM_BIND),
        Part("top", "hybrid_case_top", TOP_BIND),
        Part("hinges", "hinge_run", {"run": "hinge_run", "key": "key_hinge", "fallback": "<<TFT>>",
                                     "small": "small", "medium": "medium", "large": "large", "little": "hinge_little",
                                     "gap": "gap", "min_fit": "min_fit", "pitch": "hinge_pitch",
                                     "pitch_little": "hinge_pitch_little", "side": "hinge_side",
                                     "side_a_little": "hinge_a_little", "side_b_little": "hinge_b_little",
                                     "open_angle": "-open_angle"}),
        # Tunable: printed on its own, whole, at any length; not placed.
        Part("hinge_odd", "hinge", {"length": "hinge_odd", "rings": "max(2; floor(hinge_odd / hinge_pitch_little + 0.5))",
                                    "side_a": "hinge_a_little", "side_b": "hinge_b_little"}, to_print=True),
        Part("latch_base", "rotary_latch", {}, pieces=("base",), to_print=True),
        Part("latch_knob", "rotary_latch", {}, pieces=("knob",), colour=(0.93, 0.66, 0.18), to_print=True),
        Part("latch_cap", "rotary_latch", {}, pieces=("cap",), to_print=True),
        Part("latch_lid", "rotary_latch", {}, pieces=("lid",), to_print=True),
    )

    @classmethod
    def place(cls, r):
        base = [r.instance("Bottom", "bottom", at=("0", "0", "0"))]
        lid = [r.instance("Top", "top", at=("0", "0", "split_height"))]
        # The hinge row on the hinge line; its lid halves turn on its own joint, as the lid's.
        base.append(r.instance("Hinge", "hinges", at=("edge_reach", "hinge_y", "split_height")))
        for side, sign in (("Left", "-"), ("Right", "+")):
            at = (f"length / 2 {sign} latch_spacing / 2", "-panel_t", "split_height - latch_joint")
            for piece in ("base", "knob", "cap", "lid"):
                placed = r.instance(f"Latch_{side}_{piece}", f"latch_{piece}", at=at, turn=facing("-y", "+x"))
                (lid if piece == "lid" else base).append(placed)
        shut = r.group("lid", lid)
        return r.group("case", base + [r.joint("open", shut, ("0", "hinge_y", "split_height"), "x",
                                              "-open_angle")])
