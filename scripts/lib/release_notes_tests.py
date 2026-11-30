#!/usr/bin/env python3
"""Tests of release_notes.py: run `python3 scripts/lib/release_notes_tests.py` in the dev shell."""

import unittest

from release_notes import ReleaseError, is_latest, parse_tag, section

CHANGELOG = """# Changelog

Intro text.

## [0.3.1] - 2026-11-30

Packaging.

### Added
- Releases.

## [0.3.0] - 2026-11-19

### Added
- Reservations.

[0.3.1]: https://example.org/v0.3.1
[0.3.0]: https://example.org/v0.3.0
"""


class Tags(unittest.TestCase):
    def test_a_release_tag(self):
        self.assertEqual(parse_tag("v0.3.1"), ("0.3.1", "0.3.1", False))

    def test_a_candidate_is_a_pre_release_of_its_base_version(self):
        self.assertEqual(parse_tag("v0.3.1-rc.1"), ("0.3.1-rc.1", "0.3.1", True))

    def test_other_tags_are_refused(self):
        for tag in ["0.3.1", "v0.3", "v0.3.1-", "release-1", "v0.3.1 "]:
            with self.subTest(tag=tag), self.assertRaises(ReleaseError):
                parse_tag(tag)


class Sections(unittest.TestCase):
    def test_the_body_stops_at_the_next_section(self):
        self.assertEqual(section(CHANGELOG, "0.3.1"), "Packaging.\n\n### Added\n- Releases.\n")

    def test_the_last_body_stops_at_the_link_references(self):
        self.assertEqual(section(CHANGELOG, "0.3.0"), "### Added\n- Reservations.\n")

    def test_a_missing_section_names_the_version(self):
        with self.assertRaisesRegex(ReleaseError, r"\[0\.2\.0\]"):
            section(CHANGELOG, "0.2.0")

    def test_a_heading_without_a_date_is_no_section(self):
        with self.assertRaises(ReleaseError):
            section("## [0.4.0]\n\n- x\n", "0.4.0")

    def test_an_empty_section_is_refused(self):
        with self.assertRaisesRegex(ReleaseError, "empty"):
            section("## [0.4.0] - 2026-12-01\n\n## [0.3.0] - 2026-11-19\n- x\n", "0.4.0")


class Latest(unittest.TestCase):
    TAGS = ["v0.2.0", "v0.3.0", "v0.3.0-rc.1", "v0.10.0-rc.1"]

    def test_the_highest_release_is_latest(self):
        self.assertTrue(is_latest("v0.3.0", self.TAGS))

    def test_an_earlier_release_is_not(self):
        self.assertFalse(is_latest("v0.2.0", self.TAGS))

    def test_a_candidate_never_is(self):
        self.assertFalse(is_latest("v0.10.0-rc.1", self.TAGS))

    def test_versions_compare_as_numbers(self):
        self.assertTrue(is_latest("v0.10.0", [*self.TAGS, "v0.10.0", "v0.9.0"]))


if __name__ == "__main__":
    unittest.main()
