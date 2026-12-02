"""CYLINDER -- a round rod."""

from primlib.core import Builder, Param, Primitive


class Cylinder(Primitive):
    """A round rod `diameter` across and `height` tall, or the part of one
    from `start_angle` round to `stop_angle` (a sector).

    Its axis is z. The origin is the centre of its bottom face.
    It runs from z = 0 to `height`, and round z from `start_angle` to
    `stop_angle`, anticlockwise from +x seen from above: 0 to 360 is the
    whole cylinder.

    It prints standing on its bottom face, with no overhangs."""

    title = "Cylinder"
    shape_on_page = False
    params = (
        Param("diameter", "20", "across, in x and y"),
        Param("height", "30", "size along z"),
        Param("start_angle", "0", "where it starts round z, in degrees anticlockwise from +x"),
        Param("stop_angle", "360", "where it stops round z, in degrees anticlockwise from +x"),
    )
    derived = (
        ("radius", "diameter / 2", "half the diameter"),
    )
    checks = (
        ("diameter", "diameter must be positive"),
        ("height", "height must be positive"),
        ("stop_angle - start_angle", "stop_angle must be more than start_angle"),
        ("360.000001 - (stop_angle - start_angle)", "start_angle to stop_angle must be 360 or less"),
    )
    sector_example = ({"start_angle": "45", "stop_angle": "165"}, "radius")
    iso = (
        (("-radius", "-radius", "0"), ("radius", "-radius", "0"), "-y", 1, "diameter"),
        (("-0.7071 * radius", "-0.7071 * radius", "0"), ("-0.7071 * radius", "-0.7071 * radius", "height"),
         "-x-y", 1, "height"),
    )
    views = (
        ("side", "u", ("0", "-radius", "0"), ("0", "radius", "0"), 1, "diameter"),
        ("side", "v", ("0", "-radius", "0"), ("0", "-radius", "height"), 1, "height"),
    )

    @classmethod
    def build(cls, doc, name, sheet, env):
        b = Builder(doc, name, sheet, env)
        return b.finish(b.sector("solid", "radius", ("0", "height"), "start_angle", "stop_angle - start_angle"))
