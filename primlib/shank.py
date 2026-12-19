"""The 1/4 inch hex drive end that hex_shank_c, hex_shank_e and hex_socket share (ISO 1173).

Not a primitive: primlib/primitives/ holds one Primitive per file, keyed by the
file's name, so the declarations and the shape the shanks share live here, and
each primitive's file names its own defaults.

ISO 1173 (1975, tables 3.1 and 3.2), size 6.3 (1/4 inch): across the flats
6.292 to 6.350, across the corners 7.11 to 7.18 (a sharp hexagon would be 7.33).
"""

from primlib.core import Param, Primitive

HEX = (
    Param("across_flats", "6.35", "the hex across its flats; ISO 1173 gives 6.292 to 6.350 (1/4 inch)"),
    Param("corner_d", "7.15", "across the corners, which are rounded; ISO 1173 gives 7.11 to 7.18 "
                              "(a sharp hexagon is across_flats / cos 30, 7.33)"),
)

HEX_DERIVED = (
    ("hex_r", "across_flats / sqrt(3)", "the sharp hexagon's corner radius"),
    ("corner_r", "corner_d / 2", "the rounded corners' radius"),
)

HEX_CHECKS = (
    ("across_flats", "across_flats must be positive"),
    ("corner_d - across_flats", "corner_d must be more than across_flats"),
    ("across_flats / cos(30) - corner_d + 0.000001",
     "corner_d is more than a sharp hexagon's corners (across_flats / cos 30)"),
)


def shank_params(length, groove_at, groove_d, groove_r, groove_flat, groove_note):
    """A shank's parameters, at its own defaults."""
    return (
        Param("length", length, "the hex's length along z, from its back end"),
    ) + HEX + (
        Param("chamfer", "0.5", "the back end's 45 degree chamfer, at the corners"),
        Param("groove_at", groove_at, f"the groove's centre, from the back end; {groove_note}"),
        Param("groove_d", groove_d, "the groove's diameter at its bottom"),
        Param("groove_r", groove_r, "the radius of the groove's sides"),
        Param("groove_flat", groove_flat, "the flat at the groove's bottom, between its rounded sides"),
    )


SHANK_DERIVED = HEX_DERIVED + (
    ("groove_lo", "groove_at - groove_flat / 2 - groove_r", "where the groove starts, from the back end"),
    ("groove_hi", "groove_at + groove_flat / 2 + groove_r", "where the groove ends"),
    ("cut_r", "corner_r + groove_r + 1", "the groove tool's outside radius, past the corners"),
)

SHANK_CHECKS = HEX_CHECKS + (
    ("length", "length must be positive"),
    ("chamfer + 0.000001", "chamfer must not be negative"),
    ("corner_r - chamfer", "chamfer is as wide as the shank"),
    ("groove_d", "groove_d must be positive"),
    ("corner_d - groove_d", "groove_d must be under corner_d, or the groove cuts nothing"),
    ("groove_r", "groove_r must be positive"),
    ("groove_flat", "groove_flat must be positive: the groove's two rounds can't meet in a point"),
    ("groove_lo - chamfer", "the groove runs into the back chamfer: larger groove_at"),
    ("length - groove_hi", "the groove runs past the top: longer length or smaller groove_at"),
)


class HexShank(Primitive):
    """A hex drive end, built by the shank primitives (hex_shank_c, hex_shank_e)."""

    first_order = ("length",)
    in_development = True   # not yet printed or proven: not ready for sign-off
    derived = SHANK_DERIVED
    checks = SHANK_CHECKS

    @classmethod
    def build(cls, doc, name, sheet, env):
        from primlib.core import Builder
        b = Builder(doc, name, sheet, env)
        hx = b.polygon("hex", 6, "hex_r", ("0", "length"))
        # Rounds the corners to corner_d and chamfers the back end at 45 degrees.
        rnd = b.revolve("round", [("0", "-1"), ("corner_r - chamfer - 1", "-1"), ("corner_r", "chamfer"),
                                  ("corner_r", "length + 1"), ("0", "length + 1")], ("0", "360"))
        body = b.common("body", [hx, rnd])
        # The groove: its bottom a flat of groove_flat, its sides rounds of groove_r.
        groove = b.revolve("groove", [("groove_d / 2", "groove_lo", "groove_r"),
                                      ("groove_d / 2", "groove_hi", "groove_r"),
                                      ("cut_r", "groove_hi"), ("cut_r", "groove_lo")], ("0", "360"))
        return b.finish(b.cut(None, body, [groove]))
