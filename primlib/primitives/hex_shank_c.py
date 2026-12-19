"""HEX SHANK C -- a 1/4 inch insert bit's hex drive end (ISO 1173 C6.3)."""

from primlib.shank import HexShank, shank_params


class HexShankC(HexShank):
    """**In development: not yet printed or proven.**

    The hex drive end of a 1/4 inch insert bit, ISO 1173 form C6.3: a hex
    `across_flats` across, its corners rounded to `corner_d`, `length` long,
    with a shallow ring groove that cuts only the corners. A holder's spring
    ring or ball catches it.

    **Frame:** the hex's axis along z, its back end on z = 0 and its flats
    facing y. It runs from z = 0 to `length`.

    **Back end:** chamfered 45 degrees by `chamfer` at the corners.

    **Groove:** centred `groove_at` from the back end, `groove_d` across at
    its bottom: a flat `groove_flat` long between two rounds of `groove_r`.
    ISO 1173 gives 8.2, 6.7 and R0.3 but no flat; the 0.1 flat is primlib's,
    so the rounds don't meet in a point.

    It prints standing on its back end."""

    title = "Hex shank C6.3"
    params = shank_params("25", "8.2", "6.7", "0.3", "0.1", "ISO 1173 C6.3 gives 8.2 ±0.09")
