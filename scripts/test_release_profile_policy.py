"""Regression guard for safety-critical Cargo release profile settings.

This checks manifest configuration; CI also executes cargo test --release to
exercise actual optimized binaries. It is not a proof of panic containment.
"""
import pathlib
import tomllib
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]


class ReleaseProfilePolicyTests(unittest.TestCase):
    def test_release_profile_aborts_on_panic(self):
        with (ROOT / "Cargo.toml").open("rb") as manifest:
            config = tomllib.load(manifest)
        self.assertEqual(config["profile"]["release"].get("panic"), "abort")

    def test_release_profile_checks_integer_overflow(self):
        with (ROOT / "Cargo.toml").open("rb") as manifest:
            config = tomllib.load(manifest)
        self.assertIs(config["profile"]["release"].get("overflow-checks"), True)

    def test_release_profile_does_not_inherit_unreviewed_profile(self):
        with (ROOT / "Cargo.toml").open("rb") as manifest:
            config = tomllib.load(manifest)
        self.assertNotIn("inherits", config["profile"]["release"])


if __name__ == "__main__":
    unittest.main()
