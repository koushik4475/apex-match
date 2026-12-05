"""Tests for the deterministic Cargo dependency license inventory."""
import unittest
from dependency_license_inventory import inventory


class InventoryTests(unittest.TestCase):
    def setUp(self):
        self.package = {"name": "sample", "version": "1.0.0",
                        "source": "registry+https://github.com/rust-lang/crates.io-index",
                        "license": "MIT OR Apache-2.0", "license_file": None}

    def test_sorted_inventory(self):
        other = dict(self.package, name="alpha")
        self.assertEqual([x["name"] for x in inventory({"packages": [self.package, other]})],
                         ["alpha", "sample"])

    def test_missing_registry_license_fails_closed(self):
        for missing in (None, "", "  "):
            with self.subTest(missing=missing):
                with self.assertRaisesRegex(ValueError, "missing license metadata"):
                    inventory({"packages": [dict(self.package, license=missing)]})

    def test_local_package_can_use_license_file(self):
        local = dict(self.package, source=None, license=None, license_file="LICENSE")
        self.assertEqual(inventory({"packages": [local]})[0]["license_file"], "LICENSE")

    def test_duplicate_fails(self):
        with self.assertRaisesRegex(ValueError, "duplicate package"):
            inventory({"packages": [self.package, dict(self.package)]})

    def test_malformed_packages_fails(self):
        with self.assertRaisesRegex(ValueError, "package list"):
            inventory({})


if __name__ == "__main__":
    unittest.main()
