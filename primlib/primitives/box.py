"""BOX -- a rectangular block."""

from primlib.core import Builder, Param, Primitive


class Box(Primitive):
    """A rectangular block: `length` along x, `width` along y, `height`
    along z.

    The origin is the front left corner.
    The block runs from 0 to `length` in x, 
        0 to `width` in y and 
        0 to `height` in z. 

    It prints standing on its bottom
    face (z = 0), with no overhangs."""

    title = "Box"
    shape_on_page = False
    params = (
        Param("length", "40", "size along x"),
        Param("width", "30", "size along y"),
        Param("height", "20", "size along z"),
    )
    checks = (
        ("length", "length must be positive"),
        ("width", "width must be positive"),
        ("height", "height must be positive"),
    )
    iso = (
        (("0", "0", "0"), ("length", "0", "0"), "-y", 1, "length"),
        (("length", "0", "0"), ("length", "width", "0"), "+x", 1, "width"),
        (("0", "0", "0"), ("0", "0", "height"), "-x", 1, "height"),
    )
    views = (
        ("front", "u", ("0", "0", "0"), ("length", "0", "0"), 1, "length"),
        ("front", "v", ("0", "0", "0"), ("0", "0", "height"), 1, "height"),
        ("side", "u", ("0", "0", "0"), ("0", "width", "0"), 1, "width"),
    )

    @classmethod
    def build(cls, doc, name, sheet, env):
        b = Builder(doc, name, sheet, env)
        return b.finish(b.box("solid", ("0", "length"), ("0", "width"), ("0", "height")))
