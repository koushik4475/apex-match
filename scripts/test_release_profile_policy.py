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

    def test_release_package_overrides_cannot_disable_overflow_checks(self):
        # Cargo permits [profile.release.package.<name>] overrides. A dependency
        # compiled without overflow checks would bypass the release policy.
        with (ROOT / "Cargo.toml").open("rb") as manifest:
            config = tomllib.load(manifest)
        release = config["profile"]["release"]
        for name, overrides in release.get("package", {}).items():
            with self.subTest(package=name):
                self.assertIsNot(overrides.get("overflow-checks"), False)

    def test_bench_package_overrides_cannot_disable_overflow_checks(self):
        # A per-package benchmark override takes precedence over the inherited
        # release profile, even when the top-level bench profile is safe.
        with (ROOT / "Cargo.toml").open("rb") as manifest:
            config = tomllib.load(manifest)
        bench = config.get("profile", {}).get("bench", {})
        for name, overrides in bench.get("package", {}).items():
            with self.subTest(package=name):
                self.assertIsNot(overrides.get("overflow-checks"), False)

    def test_release_build_override_cannot_disable_overflow_checks(self):
        # Build scripts and proc macros can use their own profile overrides.
        with (ROOT / "Cargo.toml").open("rb") as manifest:
            config = tomllib.load(manifest)
        release = config["profile"]["release"]
        self.assertIsNot(release.get("build-override", {}).get("overflow-checks"), False)

    def test_bench_build_override_cannot_disable_overflow_checks(self):
        # Cargo compiles benchmark build scripts and procedural macros using
        # build-override settings; these must not bypass checked arithmetic.
        with (ROOT / "Cargo.toml").open("rb") as manifest:
            config = tomllib.load(manifest)
        bench = config.get("profile", {}).get("bench", {})
        self.assertIsNot(bench.get("build-override", {}).get("overflow-checks"), False)

    def test_dev_and_test_profiles_keep_overflow_checks(self):
        # Debug and test profiles default to checked arithmetic. Explicitly
        # disabling it can hide overflow failures from CI before release.
        with (ROOT / "Cargo.toml").open("rb") as manifest:
            config = tomllib.load(manifest)
        for profile_name in ("dev", "test"):
            with self.subTest(profile=profile_name):
                profile = config.get("profile", {}).get(profile_name, {})
                self.assertIsNot(profile.get("overflow-checks"), False)
                for name, overrides in profile.get("package", {}).items():
                    with self.subTest(profile=profile_name, package=name):
                        self.assertIsNot(overrides.get("overflow-checks"), False)
                self.assertIsNot(
                    profile.get("build-override", {}).get("overflow-checks"), False
                )

    def test_bench_profile_cannot_weaken_release_safety(self):
        # Bench inherits release settings unless explicitly overridden.
        with (ROOT / "Cargo.toml").open("rb") as manifest:
            config = tomllib.load(manifest)
        bench = config.get("profile", {}).get("bench", {})
        self.assertNotIn("inherits", bench)
        self.assertNotEqual(bench.get("panic"), "unwind")
        self.assertIsNot(bench.get("overflow-checks"), False)


if __name__ == "__main__":
    unittest.main()
