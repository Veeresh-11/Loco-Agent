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

    def test_u64_input_domain(self):
        from canonical_action_digest import _optional_u64
        self.assertEqual(_optional_u64(0), b"\x01" + (0).to_bytes(8, "big"))
        self.assertEqual(_optional_u64(0xFFFFFFFFFFFFFFFF), b"\x01" + (0xFFFFFFFFFFFFFFFF).to_bytes(8, "big"))
        for invalid in (-1, 1 << 64, True, 1.5):
            with self.subTest(value=invalid):
                with self.assertRaises(ValueError):
                    _optional_u64(invalid)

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

    def test_rejects_unpaired_surrogates_like_utf8_consumers(self):
        for invalid in ("\\ud800", "\\udc00"):
            with self.subTest(value=repr(invalid)):
                with self.assertRaises(UnicodeEncodeError):
                    canonical_action_digest({"type": "read_file", "path": invalid})
        self.assertEqual(len(canonical_action_digest({"type": "read_file", "path": "😀"})), 64)
