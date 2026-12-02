"""Sign-off of the primitives' pages: each page (the document) and its third
angle drawing, by whom and when.

    python3 tools/signoff.py                       # every page's sign-off state
    python3 tools/signoff.py box                   # sign off box's document and drawing
    python3 tools/signoff.py box drawing           # only its drawing
    python3 tools/signoff.py cone cylinder         # several pages
    python3 tools/signoff.py --all                 # every primitive's page
    python3 tools/signoff.py box --by RB --date 2026-11-25 --version 0.1
    python3 tools/signoff.py box document --by claude --note "the derived parameters' equations"

A page in development (its primitive's `in_development`, its mark's
`status=development`) isn't ready for sign-off: it shows so, and this
won't sign it off.

A sign-off is recorded in signoff.json with what it covers (`--note`, when
it isn't the whole item), primlib's version (major.minor,
and the patch when it isn't 0: 0.1, 0.1.1; from primlib/__init__.py) and a fingerprint of what was signed.
make_docs.py fingerprints each page as it writes it, and shows the state on
the page, in the drawing's title block and on the index: a document or
drawing that has changed since it was signed off shows as changed, and needs
signing off again. Signing off rebuilds the page, to show it.
"""

import datetime
import hashlib
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# PRIMLIB_SIGNOFF names another ledger (for trying it out).
LEDGER = os.environ.get("PRIMLIB_SIGNOFF") or os.path.join(ROOT, "signoff.json")
PAGES = os.path.join(ROOT, "primlib", "primitives")
SIGNER = "RB"
ITEMS = ("document", "drawing")
MARK = re.compile(r"<!-- primlib-fingerprints ([^>]*?) -->")
DEVELOPMENT = "in development: not ready for sign-off"


def version():
    """primlib's version: major.minor ("0.1"), with the patch when it
    isn't 0 ("0.1.1")."""
    with open(os.path.join(ROOT, "primlib", "__init__.py")) as fh:
        m = re.search(r'__version__ = "(\d+)\.(\d+)(?:\.(\d+))?', fh.read())
    if not m:
        return "?"
    return f"{m[1]}.{m[2]}" + (f".{m[3]}" if m[3] and m[3] != "0" else "")


def fingerprint(text):
    return hashlib.sha256(text.encode()).hexdigest()[:16]


def mark(fingerprints, development=False):
    """The comment a page carries its fingerprints in (and, for a page in
    development, `status=development`)."""
    return "<!-- primlib-fingerprints " + " ".join(
        f"{k}={v}" for k, v in fingerprints.items() if v) + (" status=development" if development else "") + " -->"


def primitives():
    """The primitives' pages (not the worked specifications, `*_spec`)."""
    return sorted(f[:-5] for f in os.listdir(PAGES) if f.endswith(".html") and not f.endswith("_spec.html"))


def _mark(key):
    """The fields of a page's mark: {} for no page, None for a page
    written before there were fingerprints."""
    try:
        with open(os.path.join(PAGES, f"{key}.html")) as fh:
            m = MARK.search(fh.read())
    except OSError:
        return {}
    return dict(kv.split("=", 1) for kv in m.group(1).split()) if m else None


def page_fingerprints(key):
    """The fingerprints in a page as written; for a page written before
    they were, each item empty (so not signed off)."""
    fields = _mark(key)
    if fields is None:
        return dict.fromkeys(ITEMS, "")
    return {k: v for k, v in fields.items() if k in ITEMS}


def in_development(key):
    """Whether a page, as written, is in development."""
    return (_mark(key) or {}).get("status") == "development"


def load():
    try:
        with open(LEDGER) as fh:
            return json.load(fh)
    except FileNotFoundError:
        return {}


def save(ledger):
    with open(LEDGER, "w") as fh:
        json.dump(ledger, fh, indent=2, sort_keys=True)
        fh.write("\n")


def latest(ledger, key, item):
    """The last sign-off of a page's item, or None; its `signers`, every
    sign-off of what it signed (the same fingerprint), in order, one per
    signer and note."""
    recs = [r for r in ledger.get(key, []) if r["item"] == item]
    if not recs:
        return None
    last = recs[-1]
    signers = []
    for r in recs:
        if r["fingerprint"] == last["fingerprint"] and \
                not any((s["by"], s.get("note")) == (r["by"], r.get("note")) for s in signers):
            signers.append(r)
    return {**last, "signers": signers}


def state(ledger, key, item, current):
    """(status, record): status "signed", "changed" (signed off, changed
    since), "unsigned", or None for an item the page hasn't got."""
    if current == "":
        return "unsigned", None   # a page not yet fingerprinted
    if not current:
        return None, None
    rec = latest(ledger, key, item)
    if rec is None:
        return "unsigned", None
    return ("signed" if rec["fingerprint"] == current else "changed"), rec


def signed_as(rec):
    """`v0.1 RB 2026-11-25`: the version (if recorded), initials, what it
    covered (if not all) and date; a line for each of its `signers`."""
    def one(r):
        v = f"v{r['version']} " if r.get("version") else ""
        note = f" ({r['note']})" if r.get("note") else ""
        return f"{v}{r['by']}{note} {r['date']}"
    return "\n".join(one(r) for r in rec.get("signers") or [rec])


def label(status, rec, development=False):
    if status is None:
        return "—"
    if development:
        return DEVELOPMENT
    if status == "unsigned":
        return "not signed off"
    who = f"{signed_as(rec)}"
    return who if status == "signed" else f"changed since {who}"


def main(argv):
    args, by, date, ver, every, note = [], SIGNER, datetime.date.today().isoformat(), version(), False, ""
    it = iter(argv)
    for a in it:
        if a == "--by":
            by = next(it, "")
        elif a == "--date":
            date = next(it, "")
        elif a == "--version":
            ver = next(it, "")
        elif a == "--note":
            note = next(it, "")
        elif a == "--all":
            every = True
        elif a in ("-h", "--help"):
            print(__doc__.strip())
            return 0
        else:
            args.append(a)
    if not by or not re.fullmatch(r"\d{4}-\d\d-\d\d", date or ""):
        sys.exit("--by takes initials, --date YYYY-MM-DD")
    ledger = load()
    if not args and not every:
        keys = primitives()
        print(f"{'page':24} {'document':32} drawing")
        for key in keys:
            fp = page_fingerprints(key)
            dev = in_development(key)
            doc = label(*state(ledger, key, "document", fp.get("document")), dev).replace("\n", "; ")
            drw = label(*state(ledger, key, "drawing", fp.get("drawing")), dev).replace("\n", "; ")
            print(f"{key:24} {doc:32} {drw}")
        return 0
    items = [a for a in args if a in ITEMS]
    keys = primitives() if every else [a for a in args if a not in ITEMS]
    unknown = [k for k in keys if k not in primitives()]
    if unknown:
        sys.exit(f"no page for {', '.join(unknown)}")
    developing = [k for k in keys if in_development(k)]
    if developing and not every:
        sys.exit(f"{', '.join(developing)}: {DEVELOPMENT}")
    keys = [k for k in keys if k not in developing]
    before = {k: page_fingerprints(k) for k in keys}
    missing = [k for k, fp in before.items() if not all(fp.values())]
    if missing:
        sys.exit(f"no fingerprints in {', '.join(missing)}: build first "
                 f"(tools/run.sh make_docs.py {' '.join(missing)})")
    for key, fp in before.items():
        for item in items or [i for i in ITEMS if i in fp]:
            if item not in fp:
                sys.exit(f"{key} has no {item}")
            status, rec = state(ledger, key, item, fp[item])
            if status == "signed":
                print(f"{key} {item}: already signed off, {label(status, rec)}")
                continue
            rec = {"item": item, "version": ver, "by": by, "date": date, "fingerprint": fp[item]}
            if note:
                rec["note"] = note
            ledger.setdefault(key, []).append(rec)
            print(f"{key} {item}: signed off, v{ver} {by}{f' ({note})' if note else ''} {date}")
    save(ledger)
    # Rebuilt, to show it: what was signed is the pages as they were written.
    subprocess.run(["nice", "-n", "15", os.path.join(ROOT, "tools", "run.sh"),
                    os.path.join(ROOT, "make_docs.py"), *keys],
                   check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    for key, fp in before.items():
        now = page_fingerprints(key)
        for item, was in fp.items():
            if now.get(item) != was:
                print(f"warning: {key}'s {item} changed when rebuilt (its source changed since "
                      "it was last built): look at it again and sign it off again")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
