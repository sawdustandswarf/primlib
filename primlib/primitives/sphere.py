"""SPHERE -- a ball."""

from primlib.core import Builder, Param, Primitive


class Sphere(Primitive):
    """A ball `diameter` across.

    The origin is its centre.
    It runs from -`radius` to `radius` in x, y and z.

    A sphere can't print without support: its lower half overhangs more
    than 45 degrees, and it touches the bed at a point. Print it on a
    support, or cut it in half and print each half on its flat face."""

    title = "Sphere"
    shape_on_page = False
    params = (
        Param("diameter", "30", "across, in every direction"),
    )
    derived = (
        ("radius", "diameter / 2", "half the diameter"),
    )
    checks = (
        ("diameter", "diameter must be positive"),
    )
    iso = (
        (("-0.7071 * radius", "-0.7071 * radius", "-radius"), ("-0.7071 * radius", "-0.7071 * radius", "radius"),
         "-x-y", 1, "diameter"),
    )
    views = (
        ("side", "u", ("0", "-radius", "-radius"), ("0", "radius", "-radius"), 1, "diameter"),
    )

    @classmethod
    def build(cls, doc, name, sheet, env):
        b = Builder(doc, name, sheet, env)
        return b.finish(b.sphere("solid", ("0", "0", "0"), "radius"))
