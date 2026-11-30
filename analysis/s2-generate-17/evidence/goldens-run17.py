"""Produce the s2_grammar 0.10.0 golden cases with `syndeom-generate generate --dry-run`, one at a
time (ADR-0011 D8: one Lean process at a time), on the grammar ineq_chain at the short length
(n_steps 8, n_lemmas 0), seed 7 (STATE's NEXT, step 5): the control, informal and formal (the
flawed cases' truth reference names the formal one; its proof bytes are the 0.9.0 control's);
FLAW-0007 `unused` with two lemmas, informal, formal and pair; and FLAW-0013 with five drawn
paragraphs of the kinds `re-derivation` and `unused-lemma`, informal, formal and pair, its
`padding_ratio` commanded at the two decimals the ratio probe read (the informal file's for the
informal and pair targets, the formal file's for the formal one). Usage:
python -I -X utf8 goldens-run17.py <engine commit> <new base directory> <checkout root> <ratios.json>
Run the production twice into two base directories to confirm byte-identical outputs."""
import json
import os
import subprocess
import sys
from datetime import datetime, timezone

COMMIT = sys.argv[1]
BASE = sys.argv[2]
ROOT = sys.argv[3]
RATIOS = json.load(open(sys.argv[4], encoding="utf-8"))
BIN = f"{ROOT}/engine/target/debug/syndeom-generate.exe"
SEED = "7"
SHORT = {"n_steps": 8, "n_lemmas": 0}
UNUSED = [{"class": "FLAW-0007", "sub_variant": "unused", "severity": "cosmetic", "site": "auto",
           "dials": {"count": 2, "length_steps": 1}}]
PADDING = [{"class": "FLAW-0013", "sub_variant": None, "severity": "cosmetic", "site": "auto",
            "dials": {"kinds": ["re-derivation", "unused-lemma"], "count": 5, "placement": "drawn"}}]
RATIO = {"informal": RATIOS["informal"]["two_decimals"], "pair": RATIOS["informal"]["two_decimals"],
         "formal": RATIOS["formal"]["two_decimals"]}

CASES = [
    ("ineq_chain", "v0.10.0-control-short", SHORT, [], ["informal", "formal"]),
    ("ineq_chain", "v0.10.0-flaw-0007-unused", SHORT, UNUSED, ["informal", "formal", "pair"]),
    ("ineq_chain", "v0.10.0-flaw-0013", SHORT, PADDING, ["informal", "formal", "pair"]),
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
            ratio = RATIO[target] if flaws is PADDING else 0
            config = {"grammar": grammar, "length": length, "target": target, "flaws": flaws,
                      "padding_ratio": ratio}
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
