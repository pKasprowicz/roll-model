import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import process_check as pc  # noqa: E402

HANDOFF = """| ID | Task | Needs |
| **A-1** [#1](https://x/issues/1) | Open task | code |
| **A-2** [#2](https://x/issues/2) | Task — **done 2026-01-01, in 1.0** | code |
| **A-3** [#3](https://x/issues/3) | Task — **done 2026-01-01**; owner check pending | code |
"""

CHANGELOG = "## [Unreleased]\n\n## [1.0.0] - 2026-02-01\n\nIntro.\n\n## [0.9.0] - 2026-01-01\n"


def issue(n, title, state="OPEN", labels=()):
    return {"number": n, "title": title, "state": state, "labels": [{"name": l} for l in labels]}


GOOD = [issue(1, "A-1: open"), issue(2, "A-2: done", "CLOSED"), issue(3, "A-3: pending")]


class ProcessCheck(unittest.TestCase):
    def rows(self):
        return pc.handoff_rows(HANDOFF)

    def test_rows_are_read(self):
        self.assertEqual([r[:2] for r in self.rows()], [("A-1", 1), ("A-2", 2), ("A-3", 3)])

    def test_agreeing_places_give_nothing(self):
        self.assertEqual(pc.check(self.rows(), GOOD, CHANGELOG, ["2026-02-01"]), ([], []))

    def test_a_missing_issue_and_a_wrong_title_are_errors(self):
        errors, _ = pc.check(self.rows(), [issue(1, "B-9: other"), issue(2, "A-2: done", "CLOSED")], CHANGELOG, ["2026-02-01"])
        self.assertTrue(any("#3 does not exist" in e for e in errors), errors)
        self.assertTrue(any("is titled" in e for e in errors), errors)

    def test_an_open_issue_without_a_row_is_an_error(self):
        errors, _ = pc.check(self.rows(), GOOD + [issue(9, "A-9: new")], CHANGELOG, ["2026-02-01"])
        self.assertTrue(any("#9" in e and "no row" in e for e in errors), errors)

    def test_an_open_issue_whose_row_says_done_is_a_warning_unless_something_is_pending(self):
        issues = [issue(1, "A-1: open"), issue(2, "A-2: done"), issue(3, "A-3: pending")]
        errors, warnings = pc.check(self.rows(), issues, CHANGELOG, ["2026-02-01"])
        self.assertEqual(errors, [])
        self.assertEqual(len(warnings), 1)
        self.assertIn("A-2", warnings[0])

    def test_more_than_three_roadmap_now_is_a_warning(self):
        issues = [issue(i, f"A-{i}: x", labels=["roadmap:now"]) for i in range(1, 5)]
        rows = [(f"A-{i}", i, "x") for i in range(1, 5)]
        _, warnings = pc.check(rows, issues, CHANGELOG, ["2026-02-01"])
        self.assertTrue(any("roadmap:now" in w for w in warnings), warnings)

    def test_a_release_without_a_diary_entry_is_a_warning(self):
        _, warnings = pc.check(self.rows(), GOOD, CHANGELOG, ["2026-01-15"])
        self.assertTrue(any("no diary entry since 1.0.0" in w for w in warnings), warnings)

    def test_without_issues_only_the_diary_is_checked(self):
        self.assertEqual(pc.check(self.rows(), None, CHANGELOG, ["2026-02-01"]), ([], []))

    def test_the_real_handoff_has_rows_and_the_diary_has_dates(self):
        rows = pc.handoff_rows((pc.ROOT / "HANDOFF.md").read_text(encoding="utf-8"))
        self.assertGreater(len(rows), 50)
        self.assertTrue(pc.diary_dates(pc.ROOT / "docs" / "diary"))


if __name__ == "__main__":
    unittest.main()
