import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import release  # noqa: E402

GOOD = """# Changelog

## [Unreleased]

## [1.2.3] - 2026-01-02

What this release is about.

### Added
- a thing

## [1.2.2] - 2025-12-01

### Fixed
- a fix
"""


def same(v="1.2.3"):
    return {"Cargo.toml": v, "core/Cargo.toml": v, "Cargo.lock roll-model": v, "Cargo.lock roll-model-core": v, "bug_report.yml": v}


class ReleaseCheck(unittest.TestCase):
    def test_a_consistent_release_passes_every_mode(self):
        self.assertEqual(release.problems(same(), GOOD, False), [])
        self.assertEqual(release.problems(same(), GOOD, True), [])
        self.assertEqual(release.problems(same(), GOOD, False, "v1.2.3"), [])

    def test_one_file_with_another_version_is_named(self):
        v = same()
        v["core/Cargo.toml"] = "1.2.2"
        out = release.problems(v, GOOD, False)
        self.assertEqual(len(out), 1)
        self.assertIn("core/Cargo.toml 1.2.2", out[0])

    def test_a_version_without_its_changelog_section(self):
        out = release.problems(same("1.3.0"), GOOD, False)
        self.assertTrue(any("not 1.3.0" in p for p in out), out)

    def test_a_section_without_a_date(self):
        text = GOOD.replace("## [1.2.3] - 2026-01-02", "## [1.2.3]")
        self.assertTrue(any("no date" in p for p in release.problems(same(), text, False)))

    def test_the_tag_must_name_the_version(self):
        self.assertTrue(any("does not name" in p for p in release.problems(same(), GOOD, False, "v1.2.4")))

    def test_unreleased_entries_block_a_release_but_not_development(self):
        text = GOOD.replace("## [Unreleased]\n", "## [Unreleased]\n\n### Added\n- not yet released\n")
        self.assertEqual(release.problems(same(), text, False), [])
        self.assertTrue(any("not empty" in p for p in release.problems(same(), text, True)))

    def test_a_release_needs_its_paragraph(self):
        text = GOOD.replace("What this release is about.\n\n", "")
        self.assertEqual(release.problems(same(), text, False), [])
        self.assertTrue(any("no paragraph" in p for p in release.problems(same(), text, True)))

    def test_the_missing_unreleased_heading_is_found(self):
        text = GOOD.replace("## [Unreleased]\n\n", "")
        self.assertTrue(any("Unreleased" in p for p in release.problems(same(), text, False)))

    def test_this_repository_is_consistent(self):
        versions, changelog = release.gather()
        self.assertEqual(release.problems(versions, changelog, False), [])


if __name__ == "__main__":
    unittest.main()
