"""Small constructors for the owner-check content (see data.py, data_controllers.py).

A check is a dict; a step has an id (unique inside its check), a text, what to expect and fields
for the numbers and words the owner writes down. Everything here is plain data: the page
(app.html) renders it and the export turns the answers into text.
"""

STATUSES = ["pass", "fail", "partial", "skipped"]
RESULTS = ["PASS", "FAIL", "PARTIAL", "BLOCKED", "SKIPPED"]


def step(sid, text, expect=None, fields=None, status=True, hint=None):
    """One thing to do. `status` False for a decision or a measurement without a pass/fail."""
    return {"id": sid, "text": text, "expect": expect, "fields": fields or [], "status": status, "hint": hint}


def num(fid, label, unit=None, hint=None):
    return {"id": fid, "type": "number", "label": label, "unit": unit, "hint": hint}


def txt(fid, label, long=False, hint=None):
    return {"id": fid, "type": "long" if long else "text", "label": label, "hint": hint}


def choice(fid, label, options, hint=None):
    return {"id": fid, "type": "choice", "label": label, "options": options, "hint": hint}


def attach(fid, label, hint=None):
    return {"id": fid, "type": "attach", "label": label, "hint": hint}


def col(cid, label, kind="text", unit=None):
    """A table column: kind is `ok` (a tick box), `number` or `text`."""
    return {"id": cid, "label": label, "kind": kind, "unit": unit}


def row(rid, label, expect=None):
    return {"id": rid, "label": label, "expect": expect}


def table(fid, label, cols, rows, hint=None):
    return {"id": fid, "type": "table", "label": label, "cols": cols, "rows": rows, "hint": hint}


def page(title, steps, intro=None):
    return {"title": title, "intro": intro, "steps": steps}


def check(cid, group, title, issues, needs, time, unblocks, why, setup, pages, how_to_report=None):
    return {
        "id": cid,
        "group": group,
        "title": title,
        "issues": issues,
        "needs": needs,
        "time": time,
        "unblocks": unblocks,
        "why": why,
        "setup": setup,
        "pages": pages,
    }
