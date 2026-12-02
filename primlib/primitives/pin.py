"""PIN -- retained pin: a shaft with a conical flare at both ends."""

from primlib.core import Param, Revolved


class Pin(Revolved):
    """A retained pin: a straight shaft capped at each end by a conical flare.
    A sleeve snapped over the shaft is trapped between the flares.

    **Frame:** the axis along z, the end faces at z = 0 and `height`; the
    origin is the centre of the bottom end face.

    **Flares:** each opens from the shaft (`diam`) out to `diam_end` at its
    end face, the flank at `angle` to the end face, `cone` high.

    **Clearance:** `clearance` grows every face along its own outward normal,
    giving the envelope the pin must clear in a bore. The grown flares keep the
    flank angle, so the flare diameter grows by 2c / tan(angle / 2), and the
    envelope stays centred on the nominal pin: it spans z = -c .. height + c.
    """

    title = "Retained pin"
    profile_on_page = False
    # The flares' insides, which the views show only as hidden lines.
    section_cutaway = ("0", "0")
    iso = (
        (("-0.7071 * diam_end / 2", "-0.7071 * diam_end / 2", "0"),
         ("-0.7071 * diam_end / 2", "-0.7071 * diam_end / 2", "height"), "-x-y", 1, "height"),
        (("-diam_end / 2", "0", "height"), ("diam_end / 2", "0", "height"), "+z", 1, "diam_end"),
    )
    views = (
        ("front", "u", ("-diam_end / 2", "0", "height"), ("diam_end / 2", "0", "height"), -1, "diam_end"),
        ("front", "u", ("-diam / 2", "0", "height / 2"), ("diam / 2", "0", "height / 2"), 1, "diam"),
        ("front", "v", ("diam_end / 2", "0", "0"), ("diam_end / 2", "0", "height"), 1, "height"),
        ("front", "v", ("diam_end / 2", "0", "height - cone"), ("diam_end / 2", "0", "height"), -1, "cone"),
        ("front", "angle", ("-diam_end / 2", "0", "height"),
         (("0", "0", "height"), ("-diam / 2", "0", "height - cone")), 3, "angle"),
    )
    params = (
        Param("height", "10", "overall height, end face to end face"),
        Param("diam", "6", "shaft diameter"),
        Param("diam_end", "10", "flare diameter at each end face"),
        Param("angle", "45 deg", "flare flank angle to the end face"),
        Param("clearance", "0", "growth normal to every face"),
    )
    derived = (
        ("shaft_r", "diam / 2 + clearance", "shaft radius, grown"),
        ("flare_r", "diam_end / 2 + clearance / tan(angle / 2)",
         "flare radius, grown"),
        ("cone", "(flare_r - shaft_r) * tan(angle)", "flare height"),
        ("bottom", "-clearance", "lowest face"),
        ("top", "height + clearance", "highest face"),
    )
    checks = (
        ("diam", "diam must be positive"),
        ("diam_end - diam", "diam_end must exceed diam"),
        ("top - bottom - 2 * cone", "height is too small for the flares"),
    )

    @staticmethod
    def walls(x):
        outer = [
            (x.flare_r, x.bottom),                  # bottom flare rim
            (x.shaft_r, f"{x.bottom} + {x.cone}"),  # flank -> shaft
            (x.shaft_r, f"{x.top} - {x.cone}"),     # shaft -> flank
            (x.flare_r, x.top),                     # top flare rim
        ]
        return outer, None
