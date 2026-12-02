"""CONE -- a cone, or a cone with its tip cut off."""

from primlib.core import Builder, Param, Primitive


class Cone(Primitive):
    """A cone `diameter_bottom` across at its base and `diameter_top` across
    at its top, `height` tall: a frustum (its tip cut off), or with either
    diameter 0 (not both), a cone to a point. The top may be wider than the
    bottom. Or the part of one from `start_angle` round to `stop_angle` (a
    sector).

    Its axis is z. The origin is the centre of its bottom face.
    It runs from z = 0 to `height`, and round z from `start_angle` to
    `stop_angle`, anticlockwise from +x seen from above: 0 to 360 is the
    whole cone.

    It prints standing on its bottom face. A top wider than the bottom
    overhangs: keep its side within 45 degrees of vertical (the `side_angle`
    derived value) to print without supports."""

    title = "Cone"
    shape_on_page = False
    params = (
        Param("diameter_bottom", "30", "across the bottom face (z = 0); 0 for a point"),
        Param("diameter_top", "10", "across the top face (z = height); 0 for a point"),
        Param("height", "25", "size along z"),
        Param("start_angle", "0", "where it starts round z, in degrees anticlockwise from +x"),
        Param("stop_angle", "360", "where it stops round z, in degrees anticlockwise from +x"),
    )
    derived = (
        ("radius_bottom", "diameter_bottom / 2", "half the bottom diameter"),
        ("radius_top", "diameter_top / 2", "half the top diameter"),
        ("side_angle", "atan2(radius_top - radius_bottom; height)",
         "the side from vertical, outwards at the top when positive (over 45 overhangs)"),
    )
    checks = (
        ("diameter_bottom + 0.000001", "diameter_bottom must be 0 or more"),
        ("diameter_top + 0.000001", "diameter_top must be 0 or more"),
        ("diameter_bottom + diameter_top", "diameter_bottom and diameter_top can't both be 0"),
        ("height", "height must be positive"),
        ("stop_angle - start_angle", "stop_angle must be more than start_angle"),
        ("360.000001 - (stop_angle - start_angle)", "start_angle to stop_angle must be 360 or less"),
        ("abs(diameter_top - diameter_bottom)",
         "diameter_top and diameter_bottom must differ: use a cylinder"),
    )
    sector_example = ({"start_angle": "45", "stop_angle": "165"}, "max(radius_bottom; radius_top)")
    iso = (
        (("-radius_bottom", "-radius_bottom", "0"), ("radius_bottom", "-radius_bottom", "0"), "-y", 1,
         "diameter_bottom"),
        (("-radius_top", "0", "height"), ("radius_top", "0", "height"), "+z", 1, "diameter_top"),
        (("-0.7071 * radius_bottom", "-0.7071 * radius_bottom", "0"),
         ("-0.7071 * radius_bottom", "-0.7071 * radius_bottom", "height"), "-x-y", 1, "height"),
    )
    views = (
        ("side", "u", ("0", "-radius_bottom", "0"), ("0", "radius_bottom", "0"), 1, "diameter_bottom"),
        ("side", "u", ("0", "-radius_top", "height"), ("0", "radius_top", "height"), -1, "diameter_top"),
        ("side", "v", ("0", "-radius_bottom", "0"), ("0", "-radius_bottom", "height"), 1, "height"),
        ("side", "angle", ("0", "radius_bottom", "0"),
         (("0", "radius_bottom", "height"), ("0", "radius_top", "height")), 5, "side_angle"),
    )

    @classmethod
    def build(cls, doc, name, sheet, env):
        b = Builder(doc, name, sheet, env)
        return b.finish(b.sector("solid", "radius_bottom", ("0", "height"), "start_angle",
                                 "stop_angle - start_angle", r2="radius_top"))
