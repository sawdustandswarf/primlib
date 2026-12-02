"""PANEL -- a flat sheet cut to size: a plywood panel."""

from primlib.core import Builder, Param, Primitive


class Panel(Primitive):
    """A flat sheet cut to size: `length` along x, `width` along y,
    `thickness` along z. Sheet stock such as plywood, cut rather than
    printed.

    The origin is the front left corner of its bottom face. The sheet runs
    from 0 to `length` in x, 0 to `width` in y and 0 to `thickness` in z.

    It is cut and listed lying flat; an assembly turns it into place."""

    title = "Panel"
    shape_on_page = False
    params = (
        Param("length", "300", "size along x"),
        Param("width", "200", "size along y"),
        Param("thickness", "6.5", "the sheet's thickness, along z"),
    )
    checks = (
        ("length", "length must be positive"),
        ("width", "width must be positive"),
        ("thickness", "thickness must be positive"),
    )
    iso = (
        (("0", "0", "0"), ("length", "0", "0"), "-y", 1, "length"),
        (("length", "0", "0"), ("length", "width", "0"), "+x", 1, "width"),
        (("0", "0", "0"), ("0", "0", "thickness"), "-x", 1, "thickness"),
    )
    views = (
        ("front", "u", ("0", "0", "0"), ("length", "0", "0"), 1, "length"),
        ("front", "v", ("0", "0", "0"), ("0", "0", "thickness"), 1, "thickness"),
        ("side", "u", ("0", "0", "0"), ("0", "width", "0"), 1, "width"),
    )

    @classmethod
    def build(cls, doc, name, sheet, env):
        b = Builder(doc, name, sheet, env)
        return b.finish(b.box("sheet", ("0", "length"), ("0", "width"), ("0", "thickness")))
