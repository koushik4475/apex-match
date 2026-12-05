"""Generate a deterministic, reviewable license inventory for locked Cargo packages.

This is NOT an advisory scan or legal license approval. Missing license
metadata is an error; SPDX expressions still require human policy review.
"""
import json
import subprocess
import sys


def inventory(metadata):
    packages = metadata.get("packages")
    if not isinstance(packages, list):
        raise ValueError("cargo metadata must contain a package list")
    records = []
    seen = set()
    for package in packages:
        if not isinstance(package, dict):
            raise ValueError("cargo metadata package must be an object")
        name = package.get("name")
        version = package.get("version")
        source = package.get("source")
        license_expression = package.get("license")
        license_file = package.get("license_file")
        if not isinstance(name, str) or not name or not isinstance(version, str) or not version:
            raise ValueError("package missing name or version")
        if source is not None and (not isinstance(source, str) or not source):
            raise ValueError(f"invalid package source: {name} {version}")
        if license_expression is not None and not isinstance(license_expression, str):
            raise ValueError(f"invalid license expression: {name} {version}")
        if license_file is not None and not isinstance(license_file, str):
            raise ValueError(f"invalid license file: {name} {version}")
        has_expression = isinstance(license_expression, str) and bool(license_expression.strip())
        has_file = isinstance(license_file, str) and bool(license_file.strip())
        if source is not None and not (has_expression or has_file):
            raise ValueError(f"dependency missing license metadata: {name} {version}")
        key = (name, version, source)
        if key in seen:
            raise ValueError(f"duplicate package: {name} {version}")
        seen.add(key)
        records.append({"name": name, "version": version, "source": source,
                        "license": license_expression, "license_file": license_file})
    return sorted(records, key=lambda record: (record["name"], record["version"], record["source"] or ""))


def main():
    result = subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1"],
        capture_output=True, text=True, check=True,
    )
    records = inventory(json.loads(result.stdout))
    json.dump(records, sys.stdout, indent=2, sort_keys=True)
    sys.stdout.write("\n")


if __name__ == "__main__":
    main()
