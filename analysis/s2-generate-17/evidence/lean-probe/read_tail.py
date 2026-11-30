"""Reading aid for the probes' outputs (no result authority, SD10).

For each `<probe>.out` beside this script it prints: the first error line (if any), the axiom
line, the constants the audit tail lists (names only, never their used-constant lists), the
closure of the used-constants relation from the main declaration over the listed constants, and
the listed constants outside that closure. This is check T's reading (ADR-0011 D5, D8), written
apart from the crate's `harness.rs` on purpose.

usage: python -I -X utf8 read_tail.py [directory]
"""
import re
import sys
from pathlib import Path

MAIN = "syndeom_s2_grammar_ineq_chain"


def read(path: Path) -> dict:
    text = path.read_text(encoding="utf-8")
    used: dict[str, list[str]] = {}
    axioms = None
    errors: list[str] = []
    warnings: list[str] = []
    for line in text.splitlines():
        m = re.match(r"used-constants (\S+): \[(.*)\]$", line)
        if m:
            used[m.group(1)] = [s for s in m.group(2).split(", ") if s]
            continue
        if line.startswith(f"'{MAIN}'"):
            axioms = line[len(MAIN) + 3 :]
        m = re.search(r":(\d+):(\d+): (error|warning)(\([^)]*\))?: (.*)$", line)
        if m:
            entry = f"line {m.group(1)}: {m.group(5)[:110]}"
            (errors if m.group(3) == "error" else warnings).append(entry)
    seen: set[str] = set()
    stack = [MAIN]
    while stack:
        d = stack.pop()
        if d in seen:
            continue
        seen.add(d)
        stack.extend(n for n in used.get(d, []) if n in used and n not in seen)
    return {
        "axioms": axioms,
        "errors": errors,
        "warnings": warnings,
        "listed": sorted(used),
        "closure": sorted(seen & set(used)),
        "outside": sorted(set(used) - seen),
    }


def main() -> None:
    here = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent
    for out in sorted(here.glob("*.out")):
        r = read(out)
        print(f"== {out.stem}")
        print(f"   axioms: {r['axioms']}")
        for e in r["errors"]:
            print(f"   error   {e}")
        for w in r["warnings"]:
            print(f"   warning {w}")
        short = lambda names: [n.replace(MAIN, "<main>") for n in names]
        print(f"   listed ({len(r['listed'])}): {short(r['listed'])}")
        print(f"   closure from main: {short(r['closure'])}")
        print(f"   outside the closure: {short(r['outside'])}")


if __name__ == "__main__":
    main()
