"""Shared cross-language vectors for canonical action digest v1."""
import json
from pathlib import Path
import unittest

from canonical_action_digest import canonical_action_digest

FIXTURE = json.loads(
    (Path(__file__).parent.parent / "fixtures" / "canonical-action-digest-v1-edge-cases.json").read_text(encoding="utf-8")
)


class DigestVectors(unittest.TestCase):
    def test_shared_vectors(self):
        digests = {}
        for vector in FIXTURE["vectors"]:
            actual = canonical_action_digest(vector["action"])
            self.assertEqual(actual, vector["sha256"], vector["name"])
            digests[vector["name"]] = actual

    def test_distinct_encoding_boundaries(self):
        digests = {
            vector["name"]: canonical_action_digest(vector["action"])
            for vector in FIXTURE["vectors"]
        }
        for pair in FIXTURE["distinctPairs"]:
            with self.subTest(pair=pair):
                self.assertNotEqual(digests[pair["left"]], digests[pair["right"]])


if __name__ == "__main__":
    unittest.main()
