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

    def test_a_candidate_needs_no_changelog_section_and_may_have_unreleased_entries(self):
        text = "# Changelog\n\n## [Unreleased]\n\n### Added\n- not yet\n\n## [1.2.3] - 2026-01-02\n\nIntro.\n"
        rc = same("1.3.0-rc.1")
        self.assertEqual(release.problems(rc, text, True, "v1.3.0-rc.1"), [])
        self.assertTrue(any("does not name" in p for p in release.problems(rc, text, True, "v1.3.0")))
        self.assertTrue(any("Unreleased" in p for p in release.problems(rc, "# Changelog\n\n## [1.2.3] - 2026-01-02\n", False)))

    def test_only_x_y_z_and_x_y_z_rc_n_are_versions(self):
        for bad in ("1.2", "1.2.3-beta.1", "1.2.3-rc", "v1.2.3", "1.2.3-rc.1.1"):
            self.assertTrue(any("is not X.Y.Z" in p for p in release.problems(same(bad), GOOD, False)), bad)
        self.assertEqual(release.problems(same("1.2.3-rc.12"), GOOD, False), [])

    def test_the_final_release_may_change_only_the_version_and_the_docs_after_its_candidate(self):
        ok_diff = '--- a/Cargo.toml\n+++ b/Cargo.toml\n@@ -3 +3 @@\n-version = "1.3.0-rc.1"\n+version = "1.3.0"\n'
        self.assertEqual(release.changed_since_candidate(["CHANGELOG.md", "Cargo.toml", "docs/manual/a.html", "tools/x.py"], ok_diff), [])
        out = release.changed_since_candidate(["src/app.rs", "core/src/config.rs", "README.md"], "")
        self.assertEqual(len(out), 2)
        self.assertIn("src/app.rs", out[0])
        other = '+++ b/Cargo.toml\n-eframe = "0.29"\n+eframe = "0.30"\n'
        self.assertTrue(any("more than the version" in p for p in release.changed_since_candidate([], other)))

    def test_bump_writes_the_version_into_each_file_and_leaves_the_rest(self):
        self.assertEqual(release.set_toml_version('[package]\nname = "x"\nversion = "1.0.0"\n[dependencies]\nfoo = { version = "2" }\n', "1.1.0-rc.1"),
                         '[package]\nname = "x"\nversion = "1.1.0-rc.1"\n[dependencies]\nfoo = { version = "2" }\n')
        lock = 'name = "other"\nversion = "9.9.9"\n\nname = "roll-model"\nversion = "1.0.0"\n\nname = "roll-model-core"\nversion = "1.0.0"\n'
        out = release.set_lock_versions(lock, "1.1.0")
        self.assertEqual(release.lock_versions(out), {"roll-model": "1.1.0", "roll-model-core": "1.1.0"})
        self.assertIn('name = "other"\nversion = "9.9.9"', out)
        self.assertEqual(release.set_placeholder('placeholder: "1.0.0"\n', "1.1.0"), 'placeholder: "1.1.0"\n')

    def test_the_release_page_of_a_candidate_says_what_it_is(self):
        import release_notes

        text = release_notes.notes("v1.3.0-rc.1", GOOD)
        self.assertIn("Release candidate 1.3.0-rc.1", text)
        self.assertIn("blob/v1.3.0-rc.1/CHANGELOG.md#unreleased", text)
        self.assertEqual(release_notes.notes("v9.9.9", GOOD), "", "a final version without a section has no text")

    def test_this_repository_is_consistent(self):
        versions, changelog = release.gather()
        self.assertEqual(release.problems(versions, changelog, False), [])


if __name__ == "__main__":
    unittest.main()
