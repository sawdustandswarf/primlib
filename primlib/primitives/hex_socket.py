"""HEX SOCKET -- the space a 1/4 inch hex bit stands in: a cutting tool."""

from primlib.core import Builder, Param, Primitive
from primlib.shank import HEX, HEX_CHECKS, HEX_DERIVED


class HexSocket(Primitive):
    """**In development: not yet printed or proven.**

    The pocket a 1/4 inch hex bit (`hex_shank_c`, `hex_shank_e`) stands in,
    as a solid to cut from a tray or a case: the bit's hex grown by
    `clearance`, its rounded corners included, `depth` deep, with a 45
    degree lead-in `lead_in` deep at the mouth. It holds a bit by its hex
    alone, so it takes either form's groove.

    **Frame:** the surface it is cut from on z = 0, the socket going down to
    its floor at z = -`depth`, its axis along z and its flats facing y. A
    shank standing on the floor has its back end on z = -`depth`.

    **Clearance:** `clearance` is the gap normal to the hex's faces, and to
    its rounded corners. The floor is flat, with no gap: the bit stands on it.

    **Overlap:** the tool reaches `overlap` above z = 0, so it cuts cleanly
    through the surface."""

    title = "Hex socket"
    in_development = True   # not yet printed or proven: not ready for sign-off
    first_order = ("depth", "clearance")
    params = (
        Param("depth", "12", "how deep the socket goes below the surface"),
    ) + HEX + (
        Param("clearance", "0.2", "the gap round the bit's hex, normal to its faces"),
        Param("lead_in", "0.8", "the 45 degree chamfer at the mouth, its depth"),
        Param("overlap", "1", "how far the tool reaches above the surface, for a clean cut"),
    )
    derived = HEX_DERIVED + (
        ("hole_r", "(across_flats + 2 * clearance) / sqrt(3)", "the socket hexagon's sharp corner radius"),
        ("hole_corner_r", "corner_r + clearance", "the socket's rounded corners' radius"),
        ("flat_r", "across_flats / 2 + clearance", "half the socket across its flats"),
    )
    checks = HEX_CHECKS + (
        ("depth", "depth must be positive"),
        ("clearance + 0.000001", "clearance must not be negative"),
        ("lead_in", "lead_in must be positive"),
        ("depth - lead_in", "lead_in must be less than depth"),
        ("overlap", "overlap must be positive"),
    )

    @classmethod
    def build(cls, doc, name, sheet, env):
        b = Builder(doc, name, sheet, env)
        hx = b.polygon("hex", 6, "hole_r", ("-depth", "overlap"))
        rnd = b.cylinder("round", "z", ("0", "0"), "hole_corner_r", ("-depth - 1", "overlap + 1"))
        hole = b.common("hole", [hx, rnd])
        # The lead-in: a 45 degree cone from the socket's flats at -lead_in, out past the surface.
        lead = b.revolve("lead", [("0", "-lead_in"), ("flat_r", "-lead_in"),
                                  ("flat_r + lead_in + overlap", "overlap"), ("0", "overlap")], ("0", "360"))
        return b.finish(b.fuse(None, [hole, lead]))
