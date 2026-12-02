"""A recipe reads its parts' own names (`rail_end.depth`): their profile,
from what the part doesn't bind. The hybrid case's seven come out as the
numbers it once copied (the rail's four in its bottom half, since C6);
what isn't there, or depends on a bound name, is refused (prim/tests/part_refs.rs holds the Rust to the same)."""

import unittest

from primlib.assemblies.hybrid_case import HybridCase
from primlib.recipes.hybrid_case_bottom import HybridCaseBottom
from primlib.expr import names_in, parse
from primlib.recipe import RecipeError, part_ref, recipe_names, record_recipe


class PartRefs(unittest.TestCase):
    def setUp(self):
        self.doc = record_recipe(HybridCase)
        self.bottom = record_recipe(HybridCaseBottom)

    def test_the_case_reads_its_parts_profiles(self):
        env = recipe_names(self.doc)
        want = {"hinge_face": 7.5, "hinge_half": 7.0, "latch_plate": 84.0, "latch_joint": 7.35}
        self.assertEqual({k: env[k] for k in want}, want)
        env = recipe_names(self.bottom)
        self.assertEqual({k: env[k] for k in ("rail_w", "rail_depth")}, {"rail_w": 61.6, "rail_depth": 6.35})
        self.assertAlmostEqual(env["rail_key_hw"], 28.278312163512968, places=12)

    def test_what_is_refused(self):
        for doc, ref, message in [
            (self.bottom, "rail_end.face", "rail_end.face: it depends on base_depth, which part rail_end binds"),
            (self.doc, "hinges.F.length", "hinges.F.length: it depends on length, which part F binds"),
            (self.doc, "nope.x", "nope.x: hybrid_case has no part nope"),
            (self.bottom, "rail_end.nope", "rail_end.nope: rail_end has no nope"),
            (self.bottom, "rail_end.depth.x", "rail_end.depth.x: part rail_end is a primitive, rail_end"),
        ]:
            with self.assertRaises(RecipeError) as e:
                part_ref(doc, ref)
            self.assertEqual(str(e.exception), message)

    def test_a_dotted_name_is_one_name(self):
        self.assertEqual(names_in(parse("a.b / 2 + c.d.e - 1.5")), ["a.b", "c.d.e"])


if __name__ == "__main__":
    unittest.main()
