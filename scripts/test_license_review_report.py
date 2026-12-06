"""Regression tests for conservative license inventory review report."""
import unittest
from license_review_report import review


class ReviewTests(unittest.TestCase):
    def test_legacy_slash_is_flagged_without_approval(self):
        result = review([{"name": "legacy", "version": "1.0", "license": "MIT/Apache-2.0", "license_file": None}])
        self.assertFalse(result["approved"])
        self.assertEqual(result["flagged"][0]["reasons"], ["legacy-slash-license-expression"])

    def test_license_file_requires_manual_review(self):
        result = review([{"name": "custom", "version": "2.0", "license": None, "license_file": "LICENSE"}])
        self.assertEqual(result["flagged"][0]["reasons"], ["license-file-requires-review"])

    def test_standard_expression_is_not_automatically_approved(self):
        result = review([{"name": "standard", "version": "1.0", "license": "MIT OR Apache-2.0", "license_file": None}])
        self.assertEqual(result["flagged"], [])
        self.assertFalse(result["approved"])

    def test_missing_license_is_flagged(self):
        result = review([{"name": "missing", "version": "1.0", "license": None, "license_file": None}])
        self.assertEqual(result["flagged"][0]["reasons"], ["missing-license-metadata"])

    def test_invalid_inventory_fails_closed(self):
        for data in ({}, [None], [{"name": "bad", "version": 1}], [{"name": "bad", "version": "1", "license": 4}]):
            with self.subTest(data=data), self.assertRaises(ValueError):
                review(data)


if __name__ == "__main__":
    unittest.main()
