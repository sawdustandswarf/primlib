"""SLEEVE_CLEARANCE -- the space a sleeve needs: its outside, grown, solid."""

from primlib.core import Mate, Param
from primlib.primitives.sleeve import Sleeve


class SleeveClearance(Sleeve):
    """The clearance envelope of a sleeve, used as a cutting tool to make
    the pocket a sleeve turns in. Takes every sleeve parameter, so it stays in
    step with the sleeve it clears.

    **Frame:** the sleeve's: the axis along z, the pin segment from z = 0 to
    `height`; the origin is the centre of its bottom end.

    **Envelope:** only the sleeve's outside counts: the outer wall and the
    45-degree W flanks are each offset by `clearance` along their own normal,
    and the inside -- bore and pin -- is filled solid to the axis.

    **Ends:** the flanks meet the offset ends in sharp corners (as the pin's
    clearance envelope does), so the gap is `clearance` normal to every face.
    The ends are flat, `clearance` beyond the sleeve's ridge rings; a stack of
    these overlaps its neighbours there, which is harmless for a pocket cut.
    """

    title = "Sleeve clearance"
    # Its own drawings, not the sleeve's: the sleeve it clears in phantom lines.
    iso = ()
    views = ()
    # At an exaggerated clearance: at the default 0.2 the sleeve sits on the envelope.
    variants = (("clearance 1", {"clearance": "1"}),)
    variant_views = (("clearance 1", (
        ("front", "part", ("ridge_r", "0", "bottom"),
         (("ridge_r", "0", "bottom"), ("outer_r", "0", "bottom + rim_h"), ("outer_r", "0", "top - rim_h"),
          ("ridge_r", "0", "top"), ("-ridge_r", "0", "top"), ("-outer_r", "0", "top - rim_h"),
          ("-outer_r", "0", "bottom + rim_h"), ("-ridge_r", "0", "bottom"), ("ridge_r", "0", "bottom")), 0, ""),
        ("front", "v", ("ridge_r", "0", "top"), ("ridge_r + corner", "0", "top + clearance"), -1, "clearance"),
    )),)
    section_cutaway = ("0", "0")
    review_notes = ("The 3rd angle drawing (clearance 1) is not to scale: its `clearance` is exaggerated to 1 so the gap shows; at the default 0.2 the sleeve's outline sits on the envelope's.",)
    params = Sleeve.params + (
        Param("clearance", "0.2", "gap around the sleeve, normal to every face"),
    )
    derived = Sleeve.derived + (
        ("corner", "clearance * tan(22.5 deg)",
         "shift of each 45-degree flank corner"),
    )
    mates = (
        Mate("sleeve", {p.name: p.name for p in Sleeve.params},
             "the sleeve this envelope clears",
             details=((0, "bottom ridge ring"),
                      (1, "flank meets the outer wall")),
             fit="inside"),
    )

    @staticmethod
    def walls(x):
        c, k = x.clearance, x.corner
        outer = [
            (f"{x.ridge_r} + {k}", f"{x.bottom} - {c}"),             # bottom end, flank
            (f"{x.outer_r} + {c}", f"{x.bottom} + {x.rim_h} - {k}"),  # flank -> wall
            (f"{x.outer_r} + {c}", f"{x.top} - {x.rim_h} + {k}"),     # wall -> flank
            (f"{x.ridge_r} + {k}", f"{x.top} + {c}"),                # top end, flank
        ]
        return outer, None
