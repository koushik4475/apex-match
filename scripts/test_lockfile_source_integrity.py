"""Fail closed on unexpected dependency sources or missing registry checksums.

This is a supply-chain reproducibility guard, not a license or advisory audit.
"""
import pathlib
import re
import tomllib
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
SHA256 = re.compile(r"[0-9a-f]{64}\Z")


def validate_lockfile(data):
    if not isinstance(data, dict):
        raise ValueError("Cargo.lock root must be a table")
    if type(data.get("version")) is not int or data["version"] != 4:
        raise ValueError("Cargo.lock must use lockfile version 4")
    packages = data.get("package")
    if not isinstance(packages, list) or not packages:
        raise ValueError("Cargo.lock must contain packages")
    seen = set()
    local = []
    for package in packages:
        if not isinstance(package, dict):
            raise ValueError("locked package entry must be a table")
        name, version = package.get("name"), package.get("version")
        if not isinstance(name, str) or not name or not isinstance(version, str) or not version:
            raise ValueError("package missing name/version")
        source = package.get("source")
        if source is not None and (not isinstance(source, str) or source != REGISTRY):
            raise ValueError(f"unapproved dependency source: {name} {source}")
        key = (name, version, source)
        if key in seen:
            raise ValueError(f"duplicate locked package: {name} {version}")
        seen.add(key)
        if source is None:
            if "checksum" in package:
                raise ValueError(f"local package has checksum: {name}")
            local.append((name, version))
        elif not isinstance(package.get("checksum"), str) or not SHA256.fullmatch(package["checksum"]):
            raise ValueError(f"missing or invalid registry checksum: {name}")
    if local != [("apex-match", "0.1.0")]:
        raise ValueError(f"unexpected local packages: {local}")


class LockfileSourceIntegrityTests(unittest.TestCase):
    def setUp(self):
        self.valid = {"version": 4, "package": [
            {"name": "apex-match", "version": "0.1.0"},
            {"name": "sample", "version": "1.0.0", "source": REGISTRY, "checksum": "a" * 64},
        ]}

    def test_reject_malformed_root(self):
        for root in (None, [], "invalid", 42):
            with self.subTest(root=root):
                with self.assertRaisesRegex(ValueError, "root must be a table"):
                    validate_lockfile(root)

    def test_repository_lockfile(self):
        with (ROOT / "Cargo.lock").open("rb") as f:
            validate_lockfile(tomllib.load(f))

    def test_reject_malformed_package_entry(self):
        for entry in (None, "invalid", 42, []):
            with self.subTest(entry=entry):
                self.valid["package"][1] = entry
                with self.assertRaisesRegex(ValueError, "must be a table"):
                    validate_lockfile(self.valid)

    def test_reject_git_dependency(self):
        self.valid["package"][1]["source"] = "git+https://example.invalid/repo"
        with self.assertRaisesRegex(ValueError, "unapproved"):
            validate_lockfile(self.valid)

    def test_reject_non_string_source(self):
        for source in ([], {}, 42, False):
            with self.subTest(source=source):
                self.valid["package"][1]["source"] = source
                with self.assertRaisesRegex(ValueError, "unapproved dependency source"):
                    validate_lockfile(self.valid)

    def test_reject_missing_checksum(self):
        del self.valid["package"][1]["checksum"]
        with self.assertRaisesRegex(ValueError, "checksum"):
            validate_lockfile(self.valid)

    def test_reject_malformed_checksum(self):
        self.valid["package"][1]["checksum"] = "not-a-sha256"
        with self.assertRaisesRegex(ValueError, "checksum"):
            validate_lockfile(self.valid)

    def test_reject_unexpected_local_package(self):
        self.valid["package"].append({"name": "shadow", "version": "1.0.0"})
        with self.assertRaisesRegex(ValueError, "unexpected local"):
            validate_lockfile(self.valid)

    def test_reject_duplicate(self):
        self.valid["package"].append(dict(self.valid["package"][1]))
        with self.assertRaisesRegex(ValueError, "duplicate"):
            validate_lockfile(self.valid)

    def test_reject_non_integer_lockfile_version(self):
        for version in (4.0, "4", True, None):
            with self.subTest(version=version):
                self.valid["version"] = version
                with self.assertRaisesRegex(ValueError, "version 4"):
                    validate_lockfile(self.valid)

    def test_reject_lockfile_version_change(self):
        self.valid["version"] = 3
        with self.assertRaisesRegex(ValueError, "version 4"):
            validate_lockfile(self.valid)


if __name__ == "__main__":
    unittest.main()
