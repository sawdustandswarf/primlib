"""HOLE -- screw hole cutting tool: plain, countersunk or counterbored."""

from primlib.core import Param, Revolved


class Hole(Revolved):
    """These are parts typically used to cut screw holes from CSG objects:
    a hole `thickness` deep, plain, countersunk or counterbored, as
    `hole_type` says (0 none, 1 plain, 2 countersunk, 3 counterbored).
    Type 0 is the plain shape.

    Its axis is z, the screw head at the top. The origin is on the axis
    where the head seats: at the top face for none, plain and countersunk,
    where the head sits flush, and on the counterbore's floor for
    counterbored, where the underside of the head rests. The hole is
    `thickness` deep, down from the top face. The tool runs `over` past both
    faces: `over` is a kludge for cleaner cutting in CSG tools, putting its
    ends past the faces, never on them, so the cut is always valid.

    Every face stands `tolerance` off the screw's: the shank and
    counterbore radii are `tolerance` larger, the countersink's flank
    stands `tolerance` off the head's, and the counterbore floor is
    `tolerance` deeper than `head_height`.

    The object it cuts prints with the head side up, so the countersink or
    counterbore opens upwards, with no overhang.
    """

    title = "Screw hole"
    # The page calls the hole's depth `depth`, ahead of the code's `thickness`.
    page_names = {"thickness": "depth"}
    page_notes = {"thickness": "how deep the hole goes, through the object it's cut from",
                  "over": "a kludge for cleaner cutting in CSG tools: the ends reach past both "
                          "faces, never on them, so the cut is always valid; the extra length cuts nothing"}
    profile_on_page = False
    # The profile's corners, measured from the bottom face: construction only.
    page_hidden = ("r_b", "z_a", "z_b")
    # The page puts the origin where the head seats, ahead of the code (which
    # has it at the bottom face).
    page_origin = (
        (None, ("0", "0", "thickness")),
        ("plain", ("0", "0", "thickness")),
        ("countersunk", ("0", "0", "thickness")),
        ("counterbored", ("0", "0", "thickness - cb_depth")),
    )
    params = (
        Param("hole_type", "2",
              "0 none, 1 plain, 2 countersunk, 3 counterbored"),
        Param("thickness", "5", "plate thickness"),
        Param("screw_diam", "3", "screw shank diameter"),
        Param("head_diam", "6", "screw head diameter"),
        Param("head_angle", "90 deg", "countersink included angle"),
        Param("head_height", "3", "counterbore depth (screw head height)"),
        Param("tolerance", "0.1", "clearance, normal to every face"),
    )
    derived = (
        ("over", "0.5", "overshoot past each plate face"),
        ("r_s", "screw_diam / 2 + tolerance", "shank hole radius"),
        ("alpha", "90 deg - head_angle / 2", "countersink flank to the face"),
        ("cs_r", "head_diam / 2 + tolerance / sin(alpha)",
         "countersink radius at the top face"),
        ("cs_depth", "(cs_r - r_s) * tan(alpha)", "countersink depth"),
        ("cb_r", "head_diam / 2 + tolerance", "counterbore radius"),
        ("cb_depth", "head_height + tolerance", "counterbore depth"),
        ("r_b", "hole_type == 2 ? cs_r : (hole_type == 3 ? cb_r : r_s)",
         "radius at the top face"),
        ("z_a", "hole_type == 2 ? thickness - cs_depth : "
                "(hole_type == 3 ? thickness - cb_depth : thickness / 3)",
         "top of the shank"),
        ("z_b", "hole_type == 2 ? thickness : "
                "(hole_type == 3 ? thickness - cb_depth : 2 * thickness / 3)",
         "bottom of the full-width part"),
    )
    checks = (
        ("hole_type < 0 ? 0 : (hole_type > 3 ? 0 : 1)",
         "hole_type must be 0, 1, 2 or 3"),
        ("thickness", "thickness must be positive"),
        ("screw_diam", "screw_diam must be positive"),
        ("head_diam - screw_diam", "head_diam must exceed screw_diam"),
        ("hole_type == 2 ? thickness - cs_depth : 1",
         "the countersink is deeper than the plate"),
        ("hole_type == 3 ? thickness - cb_depth : 1",
         "the counterbore is deeper than the plate"),
    )
    iso = (
        (("0", "0", "thickness + over"), ("cs_r", "0", "thickness + over"), "+z", 1, "cs_r"),
        (("0", "-r_s", "-over"), ("r_s", "-r_s", "-over"), "-y", 1, "r_s"),
    )
    variant_views = (
        ("plain", (
            ("side", "u", ("0", "0", "-over"), ("0", "r_s", "-over"), 1, "r_s"),
            ("side", "v", ("0", "-r_s", "0"), ("0", "-r_s", "thickness"), 1, "thickness"),
            ("side", "v", ("0", "-r_s", "thickness"), ("0", "-r_s", "thickness + over"), 1, "over"),
            ("side", "v", ("0", "-r_s", "-over"), ("0", "-r_s", "0"), 1, "over"),
        )),
        ("countersunk", (
            ("side", "u", ("0", "0", "-over"), ("0", "r_s", "-over"), 1, "r_s"),
            ("side", "u", ("0", "0", "thickness + over"), ("0", "cs_r", "thickness + over"), -1, "cs_r"),
            ("side", "v", ("0", "-r_s", "0"), ("0", "-cs_r", "thickness"), 2, "thickness"),
            ("side", "v", ("0", "-r_s", "z_a"), ("0", "-cs_r", "thickness"), 1, "cs_depth"),
            ("side", "v", ("0", "-cs_r", "thickness"), ("0", "-cs_r", "thickness + over"), 1, "over"),
            ("side", "v", ("0", "-r_s", "-over"), ("0", "-r_s", "0"), 1, "over"),
            ("side", "angle", ("0", "0", "thickness - cs_r * tan(alpha)"),
             (("0", "-cs_r", "thickness"), ("0", "cs_r", "thickness")), 2, "head_angle"),
        )),
        ("counterbored", (
            ("side", "u", ("0", "0", "-over"), ("0", "r_s", "-over"), 1, "r_s"),
            ("side", "u", ("0", "0", "thickness + over"), ("0", "cb_r", "thickness + over"), -1, "cb_r"),
            ("side", "v", ("0", "-r_s", "0"), ("0", "-cb_r", "thickness"), 2, "thickness"),
            ("side", "v", ("0", "-cb_r", "thickness - cb_depth"), ("0", "-cb_r", "thickness"), 1, "cb_depth"),
            ("side", "v", ("0", "-cb_r", "thickness"), ("0", "-cb_r", "thickness + over"), 1, "over"),
            ("side", "v", ("0", "-r_s", "-over"), ("0", "-r_s", "0"), 1, "over"),
        )),
    )
    variants = (
        ("plain", {"hole_type": "1"}),
        ("countersunk", {"hole_type": "2"}),
        ("counterbored", {"hole_type": "3"}),
    )

    @staticmethod
    def walls(x):
        outer = [
            (x.r_s, f"-{x.over}"),                   # shank, below the plate
            (x.r_s, x.z_a),                          # top of the shank
            (x.r_b, x.z_b),                          # head: cone or step
            (x.r_b, f"{x.thickness} + {x.over}"),    # above the plate
        ]
        return outer, None
