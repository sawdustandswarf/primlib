"""HEX SHANK E -- a 1/4 inch power bit's hex drive end (ISO 1173 E6.3)."""

from primlib.shank import HexShank, shank_params


class HexShankE(HexShank):
    """**In development: not yet printed or proven.**

    The hex drive end of a 1/4 inch power bit, ISO 1173 form E6.3: a hex
    `across_flats` across, its corners rounded to `corner_d`, `length` long,
    with a deep round groove that a quick-change chuck's ball locks into.

    **Frame:** the hex's axis along z, its back end on z = 0 and its flats
    facing y. It runs from z = 0 to `length`.

    **Back end:** chamfered 45 degrees by `chamfer` at the corners.

    **Groove:** centred `groove_at` from the back end, `groove_d` across at
    its bottom: a flat `groove_flat` long between two rounds of `groove_r`,
    as ISO 1173 gives it (9.5 ±0.09, Ø4.7, 1.0 and R2.4).

    It prints standing on its back end."""

    title = "Hex shank E6.3"
    params = shank_params("50", "9.5", "4.7", "2.4", "1", "ISO 1173 E6.3 gives 9.5 ±0.09 (3/8 inch)")
