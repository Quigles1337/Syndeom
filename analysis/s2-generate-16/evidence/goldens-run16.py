"""Produce the s2_grammar 0.9.0 golden cases with `syndeom-generate generate --dry-run`, one at a
time (ADR-0011 D8: one Lean process at a time), on the grammar ineq_chain, seed 7 (STATE's NEXT,
step 5): the controls at a short length (n_steps 8, n_lemmas 0) and a long one (24, 2), informal
and formal — both carry the hypothesis atoms, and the flawed cases' truth reference names the
short formal one — FLAW-0005 `unshown` at the short length, informal, formal and pair, and
FLAW-0001 `propagated` with the `sign` perturbation at the short length, informal, formal and
pair (its witness a point where the instance's assumptions hold). Usage:
python -I -X utf8 goldens-run16.py <engine commit> <new base directory> <checkout root>
Run the production twice into two base directories to confirm byte-identical outputs."""
import json
import os
import subprocess
import sys
from datetime import datetime, timezone

COMMIT = sys.argv[1]
BASE = sys.argv[2]
ROOT = sys.argv[3]
BIN = f"{ROOT}/engine/target/debug/syndeom-generate.exe"
SEED = "7"
SHORT = {"n_steps": 8, "n_lemmas": 0}
LONG = {"n_steps": 24, "n_lemmas": 2}
UNSHOWN = [{"class": "FLAW-0005", "sub_variant": None, "severity": "gap", "site": "auto",
            "dials": {"mode": "unshown"}}]
PROPAGATED = [{"class": "FLAW-0001", "sub_variant": "propagated", "severity": "fatal",
               "site": "auto", "dials": {"perturbation": "sign"}}]

CASES = [
    ("ineq_chain", "v0.9.0-control-short", SHORT, [], ["informal", "formal"]),
    ("ineq_chain", "v0.9.0-control-long", LONG, [], ["informal", "formal"]),
    ("ineq_chain", "v0.9.0-flaw-0005-unshown", SHORT, UNSHOWN, ["informal", "formal", "pair"]),
    ("ineq_chain", "v0.9.0-flaw-0001-propagated", SHORT, PROPAGATED,
     ["informal", "formal", "pair"]),
]


def now():
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%f")[:-3] + "Z"


os.makedirs(BASE, exist_ok=False)
with open(f"{BASE}/summary.txt", "w", encoding="utf-8", newline="\n") as summary:
    for grammar, name, length, flaws, targets in CASES:
        for target in targets:
            case_id = f"{grammar}/{name}-{target}"
            d = f"{BASE}/{grammar}/{name}-{target}"
            os.makedirs(d, exist_ok=True)
            config = {"grammar": grammar, "length": length, "target": target, "flaws": flaws,
                      "padding_ratio": 0}
            with open(f"{d}/config.json", "w", encoding="utf-8", newline="\n") as f:
                f.write(json.dumps(config) + "\n")
            started = now()
            r = subprocess.run(
                [BIN, "generate", "--config", f"{d}/config.json", "--seed", SEED, "--root", ROOT,
                 "--engine-commit", COMMIT, "--receipt-dir", f"{d}/receipt", "--dry-run"],
                capture_output=True, text=True, encoding="utf-8",
            )
            out = (r.stdout + r.stderr).replace("\r\n", "\n")
            summary.write(f"{case_id} exit={r.returncode} start={started} end={now()}\n{out}\n")
            summary.flush()
    summary.write("=== GOLDENS end\n")
print("done")
