"""DOVETAIL RAIL HOUSING -- a block with the slot a rail_dovetail slides in."""

from primlib.core import grouped
from primlib.primitives.rail15_housing import HOUSING, Rail15Housing
from primlib.primitives.rail_dovetail import FIXED, WIDTH


class RailDovetailHousing(Rail15Housing):
    """The receiver for a `rail_dovetail`: a block `block_width` across,
    `block_depth` deep and `length` long with the slot the rail slides in, the
    rail grown by `clearance` (25 by 6 by 20 at the defaults). It is
    `rail15_housing` with the rail's `width` free, and at `width` 15 it is
    `rail15_housing`, solid for solid. Its `width` and `depth` must match the
    rail's. Not yet printed on its own.

    **Frame:** the rail's: the slot runs along x from 0 to `length`, centred
    on y = 0; the mating face, `clearance` off the rail's root, at z =
    -`clearance`, and the block below it, down to z = -`clearance` -
    `block_depth`.

    **Slot:** the rail's profile grown by `clearance` normal to every face, so
    its widest point is `width` + 2 x `clearance` and the rounds stay
    concentric; the lip is sharp from a clearance of 0.20 up. `end_taper`
    lead-ins open the mouth at both ends, and the housing's own
    `printer_width_offset` widens the slot in the model, half to each side.

    **In an assembly:** `body()` returns the block and, as a cut tool, the
    slot, reaching 1 above the face and past both ends: to put several slots
    side by side, cut each slot tool from one block (`rail_catch` does).

    **Print:** on its back, the slot up: the slot's flanks lean in 30 deg from
    the vertical, so it needs no supports.
    """

    title = "Dovetail rail housing"
    params, groups = grouped(("Variable", (WIDTH,) + HOUSING))
    fixed = FIXED
    fits = (("rail_dovetail", "a rail of the same width slid in, built at the same origin"),)
    shape_on_page = False
    derived_on_page = True
    iso = (
        (("0", "-block_width / 2", "-clearance - block_depth"), ("length", "-block_width / 2", "-clearance - block_depth"),
         "-y", 1, "length"),
        (("length", "-block_width / 2", "-clearance - block_depth"), ("length", "block_width / 2", "-clearance - block_depth"),
         "+x", 1, "block_width"),
        (("length", "block_width / 2", "-clearance - block_depth"), ("length", "block_width / 2", "-clearance"),
         "+y", 1, "block_depth"),
    )
