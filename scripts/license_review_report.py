"""Summarize Cargo license inventory for human review; never grant license approval."""
import json
import math
from decimal import Decimal
import re
import sys
import unicodedata


def _parenthesis_depths(expression):
    depth = 0
    for character in expression:
        if character == "(":
            depth += 1
        elif character == ")":
            depth -= 1
        yield depth


def review(inventory):
    if not isinstance(inventory, list):
        raise ValueError("inventory must be a list")
    if not inventory:
        raise ValueError("inventory must not be empty")
    flagged = []
    seen = set()
    for item in inventory:
        if not isinstance(item, dict):
            raise ValueError("inventory entry must be an object")
        name, version = item.get("name"), item.get("version")
        if not isinstance(name, str) or not name.strip() or not isinstance(version, str) or not version.strip():
            raise ValueError("inventory entry requires name and version")
        source = item.get("source")
        if source is not None and (not isinstance(source, str) or not source.strip()):
            raise ValueError("source must be nonempty text or null")
        # Report unsafe control/Unicode characters before ordinary surrounding padding.
        if any(unicodedata.category(ch) in {"Cc", "Cf", "Cs", "Zl", "Zp"} or (ch.isspace() and ch not in " \t") for value in (name, version, source or "") for ch in value):
            raise ValueError("inventory identity contains unsafe whitespace, control or format characters")
        if name != name.strip() or version != version.strip() or (isinstance(source, str) and source != source.strip()):
            raise ValueError("inventory identity contains padded fields")
        # Canonicalize Unicode before duplicate detection: visually identical NFC/NFD
        # dependency identities must not appear as separate inventory entries.
        identity = tuple(
            unicodedata.normalize("NFC", value) if value is not None else None
            for value in (name.strip(), version.strip(), source.strip() if source is not None else None)
        )
        if identity in seen:
            raise ValueError(f"duplicate inventory identity: {name} {version}")
        seen.add(identity)
        license_text, license_file = item.get("license"), item.get("license_file")
        if license_text is not None and not isinstance(license_text, str):
            raise ValueError("license must be text or null")
        if license_file is not None and not isinstance(license_file, str):
            raise ValueError("license_file must be text or null")
        if license_file is not None and not license_file.strip():
            raise ValueError("license_file must be a nonempty path or null")
        # License-file paths are review evidence: invisible characters can hide
        # different paths behind visually identical inventory entries.
        if license_file is not None and any(unicodedata.category(ch) in {"Cc", "Cf", "Cs", "Zl", "Zp"} or (ch.isspace() and ch != " ") for ch in license_file):
            raise ValueError("license_file contains unsafe whitespace, control or format characters")
        if license_file is not None and license_file != license_file.strip():
            raise ValueError("license_file contains padded path")
        reasons = []
        if not (license_text or "").strip() and not (license_file or "").strip():
            reasons.append("missing-license-metadata")
        if (license_text or "").strip().lower() in {"unknown", "unlicensed", "proprietary", "noassertion", "none", "see license", "see licence"} or re.fullmatch(r"see\s+licen[sc]e\s+in\s+\S+(?:\s+\S+)*", (license_text or "").strip(), re.IGNORECASE):
            reasons.append("non-spdx-license-placeholder")
        if re.search(r"(?<![A-Za-z0-9-])(?:LicenseRef-[A-Za-z0-9.-]+|DocumentRef-[A-Za-z0-9.-]+:LicenseRef-[A-Za-z0-9.-]+)(?![A-Za-z0-9.-])", license_text or "", re.IGNORECASE):
            reasons.append("custom-spdx-license-reference-requires-review")
        # A truncated SPDX expression is not a valid license declaration.
        # Keep it visible for manual review rather than silently treating it as standard.
        expression = (license_text or "").strip()
        if "non-spdx-license-placeholder" not in reasons and (any(unicodedata.category(ch) in {"Cc", "Cf", "Cs", "Zl", "Zp"} or (ch.isspace() and ch != " ") for ch in expression)
                or re.search(r"[^A-Za-z0-9.+():/\-\s]", expression)
                or re.search(r"^(?:AND|OR|WITH)\b|\b(?:AND|OR|WITH)\s*$", expression, re.IGNORECASE)
                or any(depth < 0 for depth in _parenthesis_depths(expression))
                or expression.count("(") != expression.count(")")
                or re.search(r"\(\s*\)|\(\s*(?:AND|OR|WITH)\b|\b(?:AND|OR|WITH)\s*\)", expression, re.IGNORECASE)
                or re.search(r"\b(?:AND|OR|WITH)\s+(?:AND|OR|WITH)\b", expression, re.IGNORECASE)
                or re.search(r"\bWITH\s+[A-Za-z0-9.+-]+\s+WITH\b", expression, re.IGNORECASE)
                or re.search(r"\b(?:AND|OR|WITH)\(", expression, re.IGNORECASE)
                or re.search(r"\bWITH\s+\(", expression, re.IGNORECASE)
                or re.search(r"\)\s+WITH\b", expression, re.IGNORECASE)
                or re.search(r"\)\s*\(", expression)
                or re.search(r"\)(?=[A-Za-z0-9])", expression)
                or re.search(r"\)\s+(?!(?:AND|OR|WITH)\b)[A-Za-z0-9]", expression, re.IGNORECASE)
                or re.search(r"(?<![A-Za-z0-9.+-])(?!(?:AND|OR|WITH)\b)[A-Za-z0-9.+-]+\s+\(", expression, re.IGNORECASE)
                or any(left.upper() not in {"AND", "OR", "WITH"} and right.upper() not in {"AND", "OR", "WITH"}
                       for left, right in re.findall(r"(?<![A-Za-z0-9.+-])([A-Za-z0-9.+-]+)\s+([A-Za-z0-9.+-]+)(?![A-Za-z0-9.+-])", expression))):
            reasons.append("malformed-license-expression-requires-review")
        if "/" in (license_text or ""):
            reasons.append("legacy-slash-license-expression")
        # A path outside the inventory root cannot be treated as verified license evidence.
        # Flag rather than resolve or read it: this report must never access arbitrary files.
        if license_file and (license_file.startswith(("/", "\\\\")) or re.match(r"^[A-Za-z]:[\\\\/]", license_file)
                             or ".." in re.split(r"[/\\\\]", license_file)):
            reasons.append("license-file-path-requires-review")
        if (license_file or "").strip():
            reasons.append("license-file-requires-review")
        if reasons:
            flagged.append({"name": name, "version": version, "source": source, "reasons": reasons})
    return {"package_count": len(inventory), "flagged": sorted(flagged, key=lambda x: (x["name"], x["version"], x["source"] or "")), "approved": False}


def _reject_duplicate_json_keys(pairs):
    """Reject ambiguous JSON objects before inventory validation."""
    result = {}
    seen_keys = set()
    for key, value in pairs:
        # Even unknown metadata keys are evidence; reject invisible or malformed names.
        if any(unicodedata.category(ch) in {"Cc", "Cf", "Cs", "Zl", "Zp"}
               or (ch.isspace() and ch != " ") for ch in key):
            raise ValueError("unsafe JSON object key")
        # Leading/trailing spaces or empty keys can disguise standard inventory
        # fields as unknown metadata and evade required-field validation.
        if not key or key != key.strip():
            raise ValueError("blank or padded JSON object key")
        canonical_key = unicodedata.normalize("NFC", key)
        if canonical_key in seen_keys:
            raise ValueError(f"duplicate JSON object key: {key}")
        seen_keys.add(canonical_key)
        result[key] = value
    return result


def _reject_nonfinite_json_constant(value):
    """Reject NaN and Infinity, which Python accepts but JSON forbids."""
    raise ValueError(f"non-finite JSON constant: {value}")


def _reject_nonfinite_json_float(value):
    """Reject finite-looking JSON numbers that overflow Python float range."""
    parsed = float(value)
    if not math.isfinite(parsed):
        raise ValueError(f"non-finite JSON number: {value}")
    # Do not silently turn nonzero inventory evidence into zero on underflow.
    if parsed == 0.0 and not Decimal(value).is_zero():
        raise ValueError(f"underflowed JSON number: {value}")
    return parsed


def load_inventory(stream):
    """Parse an inventory without silently overwriting repeated JSON fields."""
    return json.load(stream, object_pairs_hook=_reject_duplicate_json_keys,
                     parse_constant=_reject_nonfinite_json_constant,
                     parse_float=_reject_nonfinite_json_float)


def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: python scripts/license_review_report.py inventory.json")
    with open(sys.argv[1], encoding="utf-8") as file:
        report = review(load_inventory(file))
    json.dump(report, sys.stdout, indent=2, sort_keys=True)
    sys.stdout.write("\n")


if __name__ == "__main__":
    main()
