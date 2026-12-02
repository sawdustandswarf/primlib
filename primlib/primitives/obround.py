"""OBROUND -- a bar with round ends."""

from primlib.core import Builder, Param, Primitive


class Obround(Primitive):
    """A bar with half-round ends: `length` along x end to end, `width`
    along y, `height` along z. Each end is a half circle `width` across.

    The origin is the centre of its bottom face.
    It runs from -`length`/2 to `length`/2 in x, -`width`/2 to `width`/2 in
    y, and 0 to `height` in z.

    It prints standing on its bottom face, with no overhangs."""

    title = "Obround"
    shape_on_page = False
    params = (
        Param("length", "50", "end to end, along x"),
        Param("width", "20", "across, along y: the ends' diameter"),
        Param("height", "10", "size along z"),
    )
    derived = (
        ("radius", "width / 2", "the ends' radius"),
        ("straight", "length - width", "the length of the straight sides"),
    )
    checks = (
        ("width", "width must be positive"),
        ("height", "height must be positive"),
        ("straight", "length must be more than width: use a cylinder"),
    )
    iso = (
        (("-length / 2", "-radius", "0"), ("length / 2", "-radius", "0"), "-y", 1, "length"),
        (("length / 2", "-radius", "0"), ("length / 2", "radius", "0"), "+x", 1, "width"),
        (("-straight / 2 - 0.7071 * radius", "-0.7071 * radius", "0"),
         ("-straight / 2 - 0.7071 * radius", "-0.7071 * radius", "height"), "-x-y", 1, "height"),
    )
    views = (
        ("side", "u", ("0", "-radius", "0"), ("0", "radius", "0"), 1, "width"),
        ("side", "v", ("0", "-radius", "0"), ("0", "-radius", "height"), 1, "height"),
        ("front", "u", ("-length / 2", "0", "0"), ("length / 2", "0", "0"), 1, "length"),
    )

    @classmethod
    def build(cls, doc, name, sheet, env):
        b = Builder(doc, name, sheet, env)
        return b.finish(b.slot("solid", "z", ("0", "0"), "radius", "x", "straight", ("0", "height")))
