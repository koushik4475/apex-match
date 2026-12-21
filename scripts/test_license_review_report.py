"""Regression tests for conservative license inventory review report."""
import io
import unittest
from license_review_report import load_inventory, review


class ReviewTests(unittest.TestCase):
    def test_json_duplicate_fields_fail_closed(self):
        # json.load normally keeps the last duplicate, hiding earlier evidence.
        for document in (
            '[{"name":"pkg","name":"other","version":"1","license":"MIT"}]',
            '[{"name":"pkg","version":"1","license":"MIT","license":"NOASSERTION"}]',
            '[{"name":"pkg","version":"1","source":null,"source":"registry+other"}]',
        ):
            with self.subTest(document=document):
                with self.assertRaisesRegex(ValueError, "duplicate JSON object key"):
                    load_inventory(io.StringIO(document))

    def test_unicode_normalized_duplicate_json_keys_fail_closed(self):
        # NFC and NFD spellings must not hide conflicting JSON evidence.
        for document in (
            '[{"m\\u00e9ta":"one","me\\u0301ta":"two"}]',
            '[{"metadata":{"m\\u00e9ta":1,"me\\u0301ta":2}}]',
        ):
            with self.subTest(document=document):
                with self.assertRaisesRegex(ValueError, "duplicate JSON object key"):
                    load_inventory(io.StringIO(document))

    def test_unsafe_json_object_keys_fail_closed_at_any_depth(self):
        # Unknown metadata keys must not conceal evidence through invisible
        # controls, formatting characters or malformed surrogate code points.
        for escaped in ("\\u200b", "\\u0000", "\\ud800", "\\u2028"):
            for document in (
                '[{"name":"pkg","version":"1","meta' + escaped + 'data":1}]',
                '[{"name":"pkg","version":"1","metadata":[{"ke' + escaped + 'y":1}]}]',
            ):
                with self.subTest(escaped=escaped, document=document):
                    with self.assertRaisesRegex(ValueError, "unsafe JSON object key"):
                        load_inventory(io.StringIO(document))

    def test_blank_and_padded_json_keys_fail_closed_at_any_depth(self):
        # Unknown keys must not disguise required fields through padding.
        for key in ('""', '" name"', '"name "', '"\\u0020license"'):
            for document in (
                '[{' + key + ':"hidden","name":"pkg","version":"1"}]',
                '[{"name":"pkg","version":"1","metadata":[{' + key + ':1}]}]',
            ):
                with self.subTest(key=key, document=document):
                    with self.assertRaisesRegex(ValueError, "blank or padded JSON object key"):
                        load_inventory(io.StringIO(document))

    def test_distinct_unicode_json_keys_remain_valid(self):
        parsed = load_inventory(io.StringIO(
            '[{"m\\u00e9ta":1,"meta":2}]'))
        self.assertEqual(len(parsed[0]), 2)

    def test_nested_duplicate_json_fields_fail_closed(self):
        # object_pairs_hook must reject ambiguity at every nesting depth,
        # even before the top-level inventory schema is validated.
        for document in (
            '[{"name":"pkg","version":"1","metadata":{"license":"MIT","license":"GPL-3.0"}}]',
            '[{"name":"pkg","version":"1","metadata":[{"source":"one","source":"two"}]}]',
        ):
            with self.subTest(document=document):
                with self.assertRaisesRegex(ValueError, "duplicate JSON object key"):
                    load_inventory(io.StringIO(document))

    def test_numeric_exponent_overflow_fails_closed_at_any_depth(self):
        # json.load normally converts 1e999 into float('inf') without parse_constant.
        for number in ("1e999", "-1e999", "9.99e9999"):
            for document in (
                '[{"name":"pkg","version":"1","metadata":{"score":' + number + '}}]',
                '[{"name":"pkg","version":"1","metadata":[' + number + ']}]',
            ):
                with self.subTest(number=number, document=document):
                    with self.assertRaisesRegex(ValueError, "non-finite JSON number"):
                        load_inventory(io.StringIO(document))

    def test_nonzero_json_float_underflow_fails_closed_at_any_depth(self):
        # Python float parsing silently rounds these nonzero numbers to 0.0.
        for number in ("1e-9999", "-1e-9999", "9.99e-9999"):
            for document in (
                '[{"name":"pkg","version":"1","metadata":{"score":' + number + '}}]',
                '[{"name":"pkg","version":"1","metadata":[' + number + ']}]',
            ):
                with self.subTest(number=number, document=document):
                    with self.assertRaisesRegex(ValueError, "underflowed JSON number"):
                        load_inventory(io.StringIO(document))

    def test_exact_zero_json_float_remains_valid(self):
        parsed = load_inventory(io.StringIO(
            '[{"name":"pkg","version":"1","metadata":{"score":0e-9999}}]'))
        self.assertEqual(parsed[0]["metadata"]["score"], 0.0)
        self.assertFalse(review(parsed)["approved"])

    def test_finite_json_floats_still_parse(self):
        parsed = load_inventory(io.StringIO(
            '[{"name":"pkg","version":"1","metadata":{"score":1.25e2}}]'))
        self.assertEqual(parsed[0]["metadata"]["score"], 125.0)
        self.assertFalse(review(parsed)["approved"])

    def test_nested_nonfinite_json_constants_fail_closed(self):
        for constant in ("NaN", "Infinity", "-Infinity"):
            document = '[{"name":"pkg","version":"1","metadata":{"score":' + constant + '}}]'
            with self.subTest(constant=constant):
                with self.assertRaisesRegex(ValueError, "non-finite JSON constant"):
                    load_inventory(io.StringIO(document))

    def test_nonfinite_json_constants_fail_closed(self):
        # Python json.load accepts these nonstandard JSON tokens by default.
        for constant in ("NaN", "Infinity", "-Infinity"):
            for field in ("license", "version", "source"):
                document = '[{"name":"pkg","version":"1","license":"MIT","source":null}]'
                document = document.replace('"' + field + '":"MIT"' if field == "license" else
                                            '"' + field + '":"1"' if field == "version" else
                                            '"source":null', '"' + field + '":' + constant)
                with self.subTest(constant=constant, field=field):
                    with self.assertRaisesRegex(ValueError, "non-finite JSON constant"):
                        load_inventory(io.StringIO(document))

    def test_unique_json_fields_preserve_normal_review(self):
        inventory = load_inventory(io.StringIO(
            '[{"name":"pkg","version":"1","license":"MIT"}]'))
        result = review(inventory)
        self.assertEqual(result["package_count"], 1)
        self.assertEqual(result["flagged"], [])
        self.assertFalse(result["approved"])

    def test_legacy_slash_is_flagged_without_approval(self):
        result = review([{"name": "legacy", "version": "1.0", "license": "MIT/Apache-2.0", "license_file": None}])
        self.assertFalse(result["approved"])
        self.assertEqual(result["flagged"][0]["reasons"], ["legacy-slash-license-expression"])

    def test_malformed_spdx_expression_requires_review(self):
        for expression in ("MIT OR", "Apache-2.0 AND", "MIT WITH", "(MIT OR Apache-2.0", "MIT OR Apache-2.0)"):
            with self.subTest(expression=expression):
                result = review([{"name": "broken", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review", result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_balanced_but_misordered_parentheses_require_review(self):
        for expression in ("MIT) OR (Apache-2.0", ")MIT(", "MIT OR )(Apache-2.0"):
            with self.subTest(expression=expression):
                result = review([{"name": "broken", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review", result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_empty_groups_and_operators_at_group_boundaries_require_review(self):
        for expression in ("MIT OR ()", "( OR MIT)", "(AND MIT)", "(WITH MIT)", "(MIT OR)", "(MIT AND)", "(MIT WITH)", "MIT AND ( )"):
            with self.subTest(expression=expression):
                result = review([{"name": "broken", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review", result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_invisible_and_control_characters_require_manual_review(self):
        for expression in ("MIT\u200bOR Apache-2.0", "MIT\u2060 OR Apache-2.0",
                           "MIT\x00 OR Apache-2.0", "MIT\x7f OR Apache-2.0"):
            with self.subTest(expression=repr(expression)):
                result = review([{"name": "broken", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review", result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_ascii_whitespace_controls_in_spdx_expression_require_review(self):
        for expression in ("MIT\tOR Apache-2.0", "MIT OR\nApache-2.0",
                           "MIT\rOR Apache-2.0"):
            with self.subTest(expression=repr(expression)):
                result = review([{"name": "control", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review",
                              result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_unicode_whitespace_in_spdx_expression_requires_review(self):
        for expression in ("MIT\u00a0OR Apache-2.0", "MIT\u2028OR Apache-2.0",
                           "MIT\u2029OR Apache-2.0", "MIT\u0085OR Apache-2.0"):
            with self.subTest(expression=repr(expression)):
                result = review([{"name": "unicode", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review",
                              result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_non_spdx_punctuation_requires_review(self):
        for expression in ("MIT | Apache-2.0", "MIT && Apache-2.0", "MIT; Apache-2.0",
                           "MIT, Apache-2.0", "MIT! Apache-2.0", "MIT#Apache-2.0", "MIT@Apache-2.0", "MIT?Apache-2.0", "MIT\\Apache-2.0", "MIT[Apache-2.0]", "MIT{Apache-2.0}", "MIT=Apache-2.0", "MIT%Apache-2.0", "MIT$Apache-2.0"):
            with self.subTest(expression=expression):
                result = review([{"name": "broken", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review", result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_leading_spdx_operators_require_review(self):
        for expression in ("OR MIT", "AND Apache-2.0", "WITH Classpath-exception-2.0", "  OR MIT"):
            with self.subTest(expression=expression):
                result = review([{"name": "broken", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review", result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_consecutive_spdx_operators_require_review(self):
        for expression in ("MIT OR AND Apache-2.0", "MIT AND OR Apache-2.0",
                           "MIT WITH OR Classpath-exception-2.0", "(MIT OR OR Apache-2.0)"):
            with self.subTest(expression=expression):
                result = review([{"name": "broken", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review", result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_missing_spdx_operator_between_identifiers_requires_review(self):
        for expression in ("MIT Apache-2.0", "MIT OR Apache-2.0 BSD-3-Clause", "(MIT Apache-2.0)"):
            with self.subTest(expression=expression):
                result = review([{"name": "broken", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review", result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_missing_operator_after_group_requires_review(self):
        for expression in ("(MIT) Apache-2.0", "(MIT OR Apache-2.0) BSD-3-Clause"):
            with self.subTest(expression=expression):
                result = review([{"name": "broken", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review", result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_closing_group_requires_separator_before_next_identifier(self):
        for expression in ("(MIT)Apache-2.0", "(MIT)AND Apache-2.0",
                           "(MIT OR Apache-2.0)WITH Classpath-exception-2.0"):
            with self.subTest(expression=expression):
                result = review([{"name": "broken", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review",
                              result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_missing_operator_before_parenthesized_group_requires_review(self):
        for expression in ("MIT (Apache-2.0)", "MIT OR Apache-2.0 (BSD-3-Clause)"):
            with self.subTest(expression=expression):
                result = review([{"name": "broken", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review", result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_adjacent_parenthesized_groups_require_operator(self):
        for expression in ("(MIT)(Apache-2.0)", "(MIT) (Apache-2.0)", "(MIT OR BSD-3-Clause)\t(Apache-2.0)"):
            with self.subTest(expression=expression):
                result = review([{"name": "broken", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review", result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_with_exception_must_not_be_parenthesized(self):
        for expression in ("MIT WITH (Classpath-exception-2.0)",
                           "(GPL-3.0-only WITH (Classpath-exception-2.0))"):
            with self.subTest(expression=expression):
                result = review([{"name": "invalid", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review",
                              result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_chained_with_exceptions_require_review(self):
        for expression in ("GPL-2.0-only WITH Classpath-exception-2.0 WITH LLVM-exception",
                           "(GPL-2.0-only WITH Classpath-exception-2.0 WITH LLVM-exception)"):
            with self.subTest(expression=expression):
                result = review([{"name": "invalid", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review",
                              result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_with_exception_cannot_apply_to_parenthesized_group(self):
        for expression in ("(MIT) WITH Classpath-exception-2.0",
                           "(GPL-2.0-only OR MIT) WITH Classpath-exception-2.0"):
            with self.subTest(expression=expression):
                result = review([{"name": "invalid", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review",
                              result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_operator_requires_separator_before_open_group(self):
        for expression in ("MIT OR(Apache-2.0)", "MIT AND(BSD-3-Clause)",
                           "MIT WITH(Classpath-exception-2.0)"):
            with self.subTest(expression=expression):
                result = review([{"name": "invalid", "version": "1", "license": expression}])
                self.assertIn("malformed-license-expression-requires-review",
                              result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_valid_operator_before_group_remains_unflagged(self):
        for expression in ("MIT OR (Apache-2.0)", "(MIT) AND (Apache-2.0)"):
            with self.subTest(expression=expression):
                result = review([{"name": "valid", "version": "1", "license": expression}])
                self.assertEqual(result["flagged"], [])
                self.assertFalse(result["approved"])

    def test_valid_parenthesized_spdx_expression_remains_unflagged(self):
        result = review([{"name": "valid", "version": "1", "license": "(MIT OR Apache-2.0) AND BSD-3-Clause"}])
        self.assertEqual(result["flagged"], [])
        self.assertFalse(result["approved"])

    def test_license_file_requires_manual_review(self):
        result = review([{"name": "custom", "version": "2.0", "license": None, "license_file": "LICENSE"}])
        self.assertEqual(result["flagged"][0]["reasons"], ["license-file-requires-review"])

    def test_untrusted_license_file_paths_require_review(self):
        # Do not accept paths that escape the inventory root as resolved evidence.
        for path in ("../LICENSE", "licenses/../LICENSE", r"licenses\\..\\LICENSE",
                     "/etc/passwd", r"C:\\vendor\\LICENSE", r"\\\\server\\share\\LICENSE"):
            with self.subTest(path=path):
                result = review([{"name": "pkg", "version": "1", "license_file": path}])
                self.assertIn("license-file-path-requires-review",
                              result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_relative_license_file_path_stays_reviewable(self):
        result = review([{"name": "pkg", "version": "1",
                          "license_file": "licenses/vendor LICENSE.txt"}])
        self.assertEqual(result["flagged"][0]["reasons"],
                         ["license-file-requires-review"])
        self.assertFalse(result["approved"])

    def test_standard_expression_is_not_automatically_approved(self):
        result = review([{"name": "standard", "version": "1.0", "license": "MIT OR Apache-2.0", "license_file": None}])
        self.assertEqual(result["flagged"], [])
        self.assertFalse(result["approved"])

    def test_missing_license_is_flagged(self):
        result = review([{"name": "missing", "version": "1.0", "license": None, "license_file": None}])
        self.assertEqual(result["flagged"][0]["reasons"], ["missing-license-metadata"])

    def test_duplicate_identity_fails_closed(self):
        package = {"name": "same", "version": "1", "source": "registry+example",
                   "license": "MIT", "license_file": None}
        with self.assertRaisesRegex(ValueError, "duplicate inventory identity"):
            review([package, dict(package)])

    def test_unicode_normalization_cannot_bypass_duplicate_identity_check(self):
        # NFC and NFD spellings are canonically equivalent but byte-distinct.
        for field in ("name", "version", "source"):
            with self.subTest(field=field):
                base = {"name": "café", "version": "rév1", "source": "régistry",
                        "license": "MIT"}
                variant = dict(base)
                import unicodedata
                variant[field] = unicodedata.normalize("NFD", base[field])
                with self.assertRaisesRegex(ValueError, "duplicate inventory identity"):
                    review([base, variant])

    def test_single_padded_identity_fails_closed(self):
        # No second package is needed: the report must not display ambiguous evidence.
        base = {"name": "example", "version": "1.0", "source": "registry+example",
                "license": "MIT"}
        for field, padded in (("name", " example"), ("name", "example "),
                              ("version", " 1.0"), ("version", "1.0 "),
                              ("source", " registry+example"),
                              ("source", "registry+example ")):
            with self.subTest(field=field, padded=repr(padded)):
                with self.assertRaisesRegex(ValueError, "padded fields"):
                    review([dict(base, **{field: padded})])

    def test_normal_identity_remains_accepted(self):
        result = review([{"name": "example", "version": "1.0",
                          "source": "registry+example", "license": "MIT"}])
        self.assertEqual(result["package_count"], 1)
        self.assertEqual(result["flagged"], [])
        self.assertFalse(result["approved"])

    def test_whitespace_variants_cannot_bypass_duplicate_identity_check(self):
        base = {"name": "same", "version": "1", "source": "registry+one", "license": "MIT"}
        variants = [
            dict(base, name=" same "),
            dict(base, version=" 1 "),
            dict(base, source=" registry+one "),
        ]
        for variant in variants:
            with self.subTest(variant=variant), self.assertRaisesRegex(ValueError, "padded fields"):
                review([base, variant])

    def test_missing_and_null_source_are_the_same_dependency_identity(self):
        base = {"name": "same", "version": "1", "license": "MIT"}
        with self.assertRaisesRegex(ValueError, "duplicate inventory identity"):
            review([base, dict(base, source=None)])

    def test_license_metadata_does_not_make_duplicate_identity_distinct(self):
        base = {"name": "same", "version": "1", "source": "registry+one", "license": "MIT"}
        with self.assertRaisesRegex(ValueError, "duplicate inventory identity"):
            review([base, dict(base, license="Apache-2.0", license_file="LICENSE")])

    def test_same_name_version_different_sources_are_distinct(self):
        package = {"name": "same", "version": "1", "license": "MIT",
                   "license_file": None}
        result = review([dict(package, source="registry+one"),
                         dict(package, source="registry+two")])
        self.assertEqual(result["package_count"], 2)
        self.assertFalse(result["approved"])

    def test_identity_control_and_format_characters_fail_closed(self):
        base = {"name": "example", "version": "1.0", "source": "registry+example", "license": "MIT"}
        for field, value in (("name", "exam\u200bple"), ("name", "example\n"),
                             ("version", "1.0\x00"), ("source", "registry+exam\u2060ple")):
            with self.subTest(field=field, value=repr(value)):
                with self.assertRaisesRegex(ValueError, "control or format characters"):
                    review([dict(base, **{field: value})])

    def test_ambiguous_unicode_identity_whitespace_fails_closed(self):
        base = {"name": "example", "version": "1.0", "source": "registry+example", "license": "MIT"}
        for field, value in (("name", "exam\u00a0ple"), ("version", "1.0\u2028"),
                             ("source", "registry+exam\u2029ple"), ("name", "example\u0085")):
            with self.subTest(field=field, value=repr(value)):
                with self.assertRaisesRegex(ValueError, "unsafe whitespace"):
                    review([dict(base, **{field: value})])

    def test_ascii_tab_and_carriage_return_in_dependency_identity_fail_closed(self):
        base = {"name": "example", "version": "1.0", "source": "registry+example", "license": "MIT"}
        for field, value in (("name", "exam\tple"), ("version", "1.0\r"),
                             ("source", "registry+exam\tple"), ("source", "registry+example\r")):
            with self.subTest(field=field, value=repr(value)):
                with self.assertRaisesRegex(ValueError, "control or format characters"):
                    review([dict(base, **{field: value})])

    def test_invalid_source_fails_closed(self):
        for source in ("", 7, []):
            with self.subTest(source=source), self.assertRaises(ValueError):
                review([{"name": "bad", "version": "1", "source": source}])

    def test_flagged_packages_include_source_and_sort_deterministically(self):
        packages = [
            {"name": "same", "version": "1", "source": "registry+z", "license": None},
            {"name": "same", "version": "1", "source": "registry+a", "license": None},
            {"name": "local", "version": "1", "source": None, "license": None},
        ]
        result = review(packages)
        self.assertEqual(
            [(entry["name"], entry["source"]) for entry in result["flagged"]],
            [("local", None), ("same", "registry+a"), ("same", "registry+z")],
        )
        self.assertFalse(result["approved"])

    def test_non_spdx_placeholders_require_review(self):
        for license_text in ("UNKNOWN", "unlicensed", "Proprietary", "SEE LICENSE IN LICENSE", "  unknown  "):
            with self.subTest(license=license_text):
                result = review([{"name": "placeholder", "version": "1", "license": license_text}])
                self.assertIn("non-spdx-license-placeholder", result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_license_reference_placeholders_require_manual_review(self):
        for license_text in (
            "NOASSERTION",
            "noassertion",
            "SEE LICENSE IN COPYING",
            "See Licence In LICENSE.md",
            "see license in vendor/LICENSE.txt",
        ):
            with self.subTest(license=license_text):
                result = review([{"name": "placeholder", "version": "1", "license": license_text}])
                self.assertIn("non-spdx-license-placeholder", result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])

    def test_none_and_bare_license_file_placeholders_require_review(self):
        for license_text in ("NONE", " none ", "SEE LICENSE", "See Licence"):
            with self.subTest(license=license_text):
                result = review([{"name": "placeholder", "version": "1", "license": license_text}])
                self.assertEqual(result["flagged"][0]["reasons"], ["non-spdx-license-placeholder"])
                self.assertFalse(result["approved"])

    def test_non_placeholder_license_words_do_not_trigger_reference_rule(self):
        for license_text in ("MIT", "Apache-2.0 OR MIT", "LicenseRef-Company"):
            with self.subTest(license=license_text):
                result = review([{"name": "example", "version": "1", "license": license_text}])
                reasons = [reason for entry in result["flagged"] for reason in entry["reasons"]]
                self.assertNotIn("non-spdx-license-placeholder", reasons)
                self.assertFalse(result["approved"])

    def test_standard_spdx_expression_remains_unflagged(self):
        result = review([{"name": "standard", "version": "1", "license": "Apache-2.0 OR MIT"}])
        self.assertEqual(result["flagged"], [])
        self.assertFalse(result["approved"])

    def test_custom_spdx_license_references_require_review(self):
        for license_text in (
            "LicenseRef-Internal",
            "MIT OR LicenseRef-Company",
            "DocumentRef-vendor:LicenseRef-custom",
            "(Apache-2.0 AND LicenseRef-exception)",
        ):
            with self.subTest(license=license_text):
                result = review([{"name": "custom", "version": "1", "license": license_text}])
                self.assertIn(
                    "custom-spdx-license-reference-requires-review",
                    result["flagged"][0]["reasons"],
                )
                self.assertFalse(result["approved"])

    def test_standard_spdx_identifiers_do_not_trigger_custom_reference_review(self):
        for license_text in ("MIT", "Apache-2.0 OR MIT", "GPL-3.0-only WITH Classpath-exception-2.0"):
            with self.subTest(license=license_text):
                result = review([{"name": "standard", "version": "1", "license": license_text}])
                self.assertEqual(result["flagged"], [])
                self.assertFalse(result["approved"])

    def test_whitespace_only_identity_fields_fail_closed(self):
        cases = [
            {"name": " ", "version": "1", "license": "MIT"},
            {"name": "valid", "version": "\t ", "license": "MIT"},
            {"name": "valid", "version": "1", "source": "  ", "license": "MIT"},
        ]
        for item in cases:
            with self.subTest(item=item), self.assertRaises(ValueError):
                review([item])

    def test_invisible_license_file_path_characters_fail_closed(self):
        for path in ("LICENSE\u200b", "COPYING\u2028", "licenses/\tMIT", "LICENSE\x00"):
            with self.subTest(path=repr(path)):
                with self.assertRaisesRegex(ValueError, "license_file contains unsafe whitespace"):
                    review([{"name": "example", "version": "1", "license": None, "license_file": path}])

    def test_blank_license_file_path_fails_closed_even_with_valid_spdx(self):
        for path in ("", " ", "   "):
            with self.subTest(path=repr(path)):
                with self.assertRaisesRegex(ValueError, "license_file must be a nonempty path"):
                    review([{"name": "example", "version": "1", "license": "MIT",
                             "license_file": path}])

    def test_padded_license_file_path_fails_closed(self):
        # Preserve exact path evidence rather than silently normalizing it.
        for path in (" LICENSE", "LICENSE ", " licenses/MIT LICENSE "):
            with self.subTest(path=repr(path)):
                with self.assertRaisesRegex(ValueError, "license_file contains padded path"):
                    review([{"name": "example", "version": "1", "license": "MIT",
                             "license_file": path}])

    def test_normal_license_file_path_still_requires_human_review(self):
        result = review([{"name": "example", "version": "1", "license_file": "licenses/MIT LICENSE"}])
        self.assertEqual(result["flagged"][0]["reasons"], ["license-file-requires-review"])
        self.assertFalse(result["approved"])

    def test_empty_inventory_fails_closed(self):
        with self.assertRaisesRegex(ValueError, "inventory must not be empty"):
            review([])

    def test_invalid_inventory_fails_closed(self):
        for data in ({}, [None], [{"name": "bad", "version": 1}], [{"name": "bad", "version": "1", "license": 4}]):
            with self.subTest(data=data), self.assertRaises(ValueError):
                review(data)


    def test_invalid_unicode_surrogates_fail_closed(self):
        # JSON parsers can represent lone UTF-16 surrogates as Python strings.
        # They must not enter identity/path evidence or SPDX expressions.
        base = {"name": "example", "version": "1", "source": "registry+example",
                "license": "MIT", "license_file": None}
        for field in ("name", "version", "source", "license_file"):
            with self.subTest(field=field):
                with self.assertRaisesRegex(ValueError, "unsafe whitespace|malformed|control or format"):
                    review([dict(base, **{field: "bad\ud800value"})])
        result = review([dict(base, license="MIT\ud800 OR Apache-2.0")])
        self.assertIn("malformed-license-expression-requires-review",
                      result["flagged"][0]["reasons"])
        self.assertFalse(result["approved"])


    def test_low_surrogate_and_surrogate_pair_fail_closed(self):
        # Both lone low surrogates and escaped UTF-16 pairs can survive JSON
        # decoding as surrogate code points; neither is safe inventory evidence.
        base = {"name": "example", "version": "1", "source": "registry+example",
                "license": "MIT"}
        for malformed in ("bad\udc00value", "bad\ud83d\ude00value"):
            for field in ("name", "version", "source", "license_file"):
                with self.subTest(value=repr(malformed), field=field):
                    with self.assertRaises(ValueError):
                        review([dict(base, **{field: malformed})])
            with self.subTest(value=repr(malformed), field="license"):
                result = review([dict(base, license="MIT" + malformed)])
                self.assertIn("malformed-license-expression-requires-review",
                              result["flagged"][0]["reasons"])
                self.assertFalse(result["approved"])


if __name__ == "__main__":
    unittest.main()
