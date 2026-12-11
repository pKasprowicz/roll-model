"""Tests of the owner-check content, its builder and the results reader. Run:
python -m unittest discover -s tools -p "test_*.py"
"""
import json
import sys
import tempfile
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import build_owner_checks as b  # noqa: E402
import owner_results as r  # noqa: E402


class Content(unittest.TestCase):
    def test_content_is_valid(self):
        self.assertEqual(b.validate(b.payload()), [])

    def test_every_check_has_something_to_do(self):
        for c in b.payload()["checks"]:
            steps = [s for p in c["pages"] for s in p["steps"]]
            self.assertTrue(steps, c["id"])
            self.assertTrue(c["why"].strip(), c["id"])

    def test_validation_catches_duplicates(self):
        p = b.payload()
        p["checks"] = p["checks"] + [p["checks"][0]]
        self.assertTrue(any("used twice" in x for x in b.validate(p)))

    def test_built_page_embeds_parseable_data(self):
        with tempfile.TemporaryDirectory() as d:
            out = Path(d) / "x.html"
            b.build(out)
            text = out.read_text(encoding="utf-8")
        start = text.index('<script id="data" type="application/json">') + len('<script id="data" type="application/json">')
        blob = text[start:text.index("</script>", start)].replace("<\\/", "</")
        self.assertEqual(json.loads(blob)["schema"], r.SCHEMA)

    def test_committed_page_is_current(self):
        with tempfile.TemporaryDirectory() as d:
            out = Path(d) / "x.html"
            b.build(out)
            self.assertEqual(out.read_text(encoding="utf-8").replace("\r\n", "\n"), b.DEFAULT_OUT.read_text(encoding="utf-8").replace("\r\n", "\n"),
                             "docs/owner-checks.html is stale: run python tools/build_owner_checks.py")


class Results(unittest.TestCase):
    DATA = {"schema": r.SCHEMA, "generated": "2026-12-11T10:00:00Z", "session": {"date": "2026-12-11", "computer": "Win11"},
            "checks": [{"id": "B5", "title": "t", "issues": ["#30"], "unblocks": "u", "result": "FAIL", "saw": "no report",
                        "tally": {"pass": 1, "fail": 1, "partial": 0, "skipped": 0, "open": 0},
                        "steps": [{"id": "snare", "text": "x", "status": "fail", "note": "not reported", "fields": {}}],
                        "attachments": ["attachments/B5-a.png"]}]}

    def write(self, d: Path) -> Path:
        p = d / "results.md"
        p.write_text("# title\n\n```json\n" + json.dumps(self.DATA) + "\n```\n", encoding="utf-8")
        return p

    def test_load_and_missing_attachment(self):
        with tempfile.TemporaryDirectory() as d:
            p = self.write(Path(d))
            data = r.load(p)
            self.assertEqual(r.missing_attachments(data, p.parent), ["attachments/B5-a.png"])
            (p.parent / "attachments").mkdir()
            (p.parent / "attachments" / "B5-a.png").write_bytes(b"x")
            self.assertEqual(r.missing_attachments(data, p.parent), [])

    def test_comment_names_result_and_failed_steps(self):
        text = r.comment(self.DATA["checks"][0], self.DATA["session"])
        self.assertIn("B5: FAIL", text)
        self.assertIn("snare (fail): not reported", text)

    def test_wrong_schema_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "x.md"
            p.write_text('```json\n{"schema": "other"}\n```\n', encoding="utf-8")
            with self.assertRaises(ValueError):
                r.load(p)


if __name__ == "__main__":
    unittest.main()
