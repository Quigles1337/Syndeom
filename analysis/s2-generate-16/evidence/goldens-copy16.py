"""Confirm two production runs of the s2_grammar 0.9.0 goldens are byte-identical, check the shape
of every case, then place run A's outputs under engine/generate/tests/goldens/ with a case.json
each. The checks: every case is s2_grammar 0.9.0 on ineq_chain, true by construction, its truth's
reference the formal control of its own length; the controls are unflawed and valid, carry the
hypothesis atoms (assumptions in the binders, one `have` per derived hypothesis before the
`calc`), the formal ones building with the standard axioms; each FLAW-0005 case has one instance
(a record per file), `unshown`, gap, YES-KERNEL, its files the control's without the derivation
step and its `have` line, the informal record an omission point at the application, the formal
record at the application's `calc` line, where the build's first error is (check K); each
FLAW-0001 case has one `propagated` fatal instance with the `sign` perturbation and a witness at
which the instance's assumptions hold and the recorded left side exceeds the recorded right
side; the pair's files are the informal and formal cases' files. Usage:
python -I -X utf8 goldens-copy16.py <run A base> <run B base> <report path> <checkout root>"""
import hashlib
import json
import os
import re
import shutil
import sys
from fractions import Fraction

A, B, REPORT, ROOT = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
DEST = f"{ROOT}/engine/generate/tests/goldens"
MAIN = "syndeom_s2_grammar_ineq_chain"
STANDARD = {"propext", "Classical.choice", "Quot.sound"}
LENGTHS = {"short": (8, 0), "long": (24, 2)}
HYPOTHESES = {"0 ≤ x - y": "h_x_sub_y", "0 ≤ x + y": "h_x_add_y"}
ASSUMPTIONS = {
    "(hxy : y ≤ x)": lambda x, y: y <= x,
    "(hx : 0 ≤ x)": lambda x, y: x >= 0,
    "(hy : 0 ≤ y)": lambda x, y: y >= 0,
}


def sha(b):
    return hashlib.sha256(b).hexdigest()


def rd(p):
    return open(p, "rb").read()


def cases(base):
    out = []
    for grammar in sorted(d for d in os.listdir(base) if "." not in d):
        for name in sorted(os.listdir(f"{base}/{grammar}")):
            out.append((grammar, name))
    return out


def out_file(base, grammar, name, fn):
    return f"{base}/{grammar}/{name}/receipt/outputs/{fn}"


def text(base, name, fn):
    return rd(out_file(base, "ineq_chain", name, fn)).decode("utf-8")


def steps_of(md):
    return re.findall(r"^\*\*Step \d+\.\*\* (.*)$", md, flags=re.M)


assert cases(A) == cases(B), "the two runs produced different case sets"
report = {"run_a": A, "run_b": B, "cases": [], "all_byte_identical": True}
controls = {}
for grammar, name in cases(A):
    assert grammar == "ineq_chain", grammar
    outs_a = sorted(os.listdir(f"{A}/{grammar}/{name}/receipt/outputs"))
    outs_b = sorted(os.listdir(f"{B}/{grammar}/{name}/receipt/outputs"))
    assert outs_a == outs_b, (grammar, name)
    row = {"case": f"{grammar}/{name}", "files": {}}
    for fn in outs_a:
        a = rd(out_file(A, grammar, name, fn))
        b = rd(out_file(B, grammar, name, fn))
        row["files"][fn] = {"sha256": sha(a), "bytes": len(a), "identical": a == b}
        assert b"\r" not in a, (name, fn)
        if a != b:
            report["all_byte_identical"] = False
    ra = json.load(open(f"{A}/{grammar}/{name}/receipt/receipt.json", encoding="utf-8"))
    rb = json.load(open(f"{B}/{grammar}/{name}/receipt/receipt.json", encoding="utf-8"))
    row["engine_commit"] = ra["engine_commit"]
    row["same_engine_commit"] = ra["engine_commit"] == rb["engine_commit"]
    row["same_observation"] = ra["observation"] == rb["observation"]
    row["observation"] = ra["observation"]
    row["verdict"] = ra["verdict"]
    row["artifact_id"] = ra["artifact_ids"][0]
    row["producer"] = ra["producer"]
    manifest = json.load(open(out_file(A, grammar, name, "manifest.json"), encoding="utf-8"))
    gt = manifest["ground_truth"]
    row["proof_status"] = gt["proof_status"]
    row["correct"] = gt["correct"]
    row["statement_status"] = gt["statement_status"]
    row["records"] = [{"instance": r["instance"], "class": r["class"], "sub_variant": r["sub_variant"],
                       "severity": r["severity"], "lean_catchable": r["lean_catchable"],
                       "location": r["location"], "dials": r["dials"]}
                      for r in gt["flaws"]]
    row["n_flaws"] = {k: {"commanded": manifest["commanded"][k]["value"],
                          "achieved": manifest["achieved"][k]["value"]}
                      for k in sorted(manifest["commanded"]) if k.startswith("n_flaws")}
    row["flaws_confirmed"] = manifest["achieved"]["flaws_confirmed"]["value"]
    row["commanded_lean_build"] = manifest["commanded"].get("lean_build", {}).get("value")
    row["achieved_lean_build"] = manifest["achieved"].get("lean_build", {}).get("value")
    row["lean_axioms_standard"] = {"commanded": manifest["commanded"].get("lean_axioms_standard", {}).get("value"),
                                   "achieved": manifest["achieved"].get("lean_axioms_standard", {}).get("value")}
    row["n_steps"] = manifest["commanded"].get("n_steps", {}).get("value")
    row["n_lemmas"] = manifest["commanded"].get("n_lemmas", {}).get("value")
    row["n_tokens"] = manifest["achieved"]["n_tokens"]["value"]
    assert manifest["generator"] == {"id": "s2_grammar", "version": "0.9.0", "rng": "syndeom-rng/1"}, manifest["generator"]
    assert manifest["config"]["grammar"] == "ineq_chain", manifest["config"]
    assert gt["statement_status"]["value"] is True and gt["statement_status"]["method"] == "lean-kernel", gt
    assert gt["statement_status"]["reference"].endswith(f":{MAIN}"), gt
    assert gt["taxonomy_version"] == "0.1.0" and gt["derivation"] == "by-construction", gt
    obs = row["observation"]
    target = name.rsplit("-", 1)[1]
    length = "long" if "control-long" in name else "short"
    row["length"] = length
    n, m = LENGTHS[length]
    assert (manifest["config"]["length"]["n_steps"], manifest["config"]["length"]["n_lemmas"]) == (n, m), name
    if target == "informal":
        assert obs is None and row["commanded_lean_build"] is None, row
    if "control" in name:
        assert gt["flaws"] == [] and gt["proof_status"] == "valid" and gt["correct"] is True, name
        if obs is not None:
            assert obs["exit_code"] == 0 and obs["first_error_line"] is None, obs
            assert obs["axioms"] and set(obs["axioms"]) <= STANDARD, obs
            assert row["commanded_lean_build"] == "pass" and row["achieved_lean_build"] == "pass", row
            assert row["lean_axioms_standard"] == {"commanded": True, "achieved": True}, row
        if target == "formal":
            controls[length] = row["artifact_id"]
            assert gt["statement_status"]["reference"] == f"{row['artifact_id']}:{MAIN}", "the formal control names itself"
            lean = text(A, name, "Proof.lean")
            header = [l for l in lean.split("\n") if l.startswith(f"theorem {MAIN} ")][0]
            binders = [b for b in ASSUMPTIONS if b in header]
            haves = [l.strip() for l in lean.split("\n") if l.startswith("  have ")]
            row["binders"] = binders
            row["haves"] = haves
            # the control carries the new material: assumptions, and a `have` per hypothesis
            # between the header and the `calc` line
            assert binders and haves, name
            lines = lean.split("\n")
            at = lines.index(header)
            assert [l.strip() for l in lines[at + 1:at + 1 + len(haves)]] == haves, name
            assert lines[at + 1 + len(haves)].startswith("  calc "), name
            for h in haves:
                hname = h.split()[1]
                assert hname in HYPOTHESES.values() and f"[abs_of_nonneg {hname}]" in lean, h
            row["n_hypotheses"] = len(haves)
        if row["n_steps"] is not None:
            h = 2  # seed 7 applies both hypotheses at both lengths (checked on the formal case)
            assert (row["n_steps"], row["n_lemmas"]) == (n + m + h, m), row
    if "flaw-0005" in name:
        assert gt["proof_status"] == "invalid" and gt["correct"] is False, name
        files = int(target in ("informal", "pair")) + int(target in ("formal", "pair"))
        assert len(gt["flaws"]) == files, (name, len(gt["flaws"]))
        seen = []
        for r in gt["flaws"]:
            assert r["instance"] == 1 and r["class"] == "FLAW-0005" and r["sub_variant"] is None, r
            assert r["severity"] == "gap" and r["lean_catchable"] == "YES-KERNEL", r
            d = r["dials"]
            assert d["mode"] == "unshown" and d["theorem"] == "abs_of_nonneg", d
            hname = HYPOTHESES[d["hypothesis"]]
            assert d["site"] == d["control_site"] - 1 and d["inserted"] is None, d
            assert d["applications"][0] == d["control_site"] and d["removed_step"] < d["control_site"], d
            loc = r["location"]
            if loc["artifact"] == "informal":
                assert set(d) == {"mode", "site", "theorem", "hypothesis", "hypothesis_text", "control_site",
                                  "applications", "removed_step", "inserted", "replaced",
                                  "original_steps", "application"}, sorted(d)
                assert loc["step"] == d["site"] and loc["span"] == [0, 0], (loc, d)
                md = text(A, name, "proof.md")
                steps = steps_of(md)
                assert steps[d["site"] - 1] == d["application"], (loc, d)
                assert d["hypothesis_text"] in d["replaced"], d
                assert d["hypothesis_text"] not in md and d["replaced"] not in md, "the hypothesis is stated nowhere"
                assert d["original_steps"] == {str(d["removed_step"]): d["replaced"]}, d
                # the control's file holds the removed step, at its index, and one step more
                cmd = text(A, "v0.9.0-control-short-informal", "proof.md")
                csteps = steps_of(cmd)
                assert csteps[d["removed_step"] - 1] == d["replaced"], d
                assert csteps[:d["removed_step"] - 1] + csteps[d["removed_step"]:] == steps, name
            else:
                assert set(d) == {"mode", "site", "theorem", "hypothesis", "control_site", "applications",
                                  "removed_step", "inserted", "replaced", "original_fragments",
                                  "application"}, sorted(d)
                assert loc["declaration"] == MAIN, loc
                lean = text(A, name, "Proof.lean")
                lines = lean.split("\n")
                assert lines[loc["line"] - 1].strip() == d["application"][0].strip(), (loc, d)
                assert f"abs_of_nonneg {hname}" in lines[loc["line"] - 1], (loc, d)
                assert d["replaced"] == [f"have {hname} : {d['hypothesis']} := " + d["replaced"][0].split(" := ")[1]], d
                assert all(l.strip() != d["replaced"][0] for l in lines), "the have line is gone"
                # the file is the control's without exactly that line
                clean = text(A, "v0.9.0-control-short-formal", "Proof.lean")
                assert clean.replace("  " + d["replaced"][0] + "\n", "", 1) == lean, name
                assert clean.count("  " + d["replaced"][0] + "\n") == 1, name
            seen.append(loc["artifact"])
        assert seen == (["informal"] if target == "informal" else ["formal"] if target == "formal" else ["informal", "formal"]), seen
        assert row["n_flaws"] == {"n_flaws_0005": {"commanded": 1, "achieved": 1},
                                  "n_flaws_total": {"commanded": 1, "achieved": 1}}, row["n_flaws"]
        assert row["flaws_confirmed"] == 1, row
        if row["n_steps"] is not None:
            assert (row["n_steps"], row["n_lemmas"]) == (n + m + 2 - 1, m), row
        if target != "informal":
            formal_record = [r for r in gt["flaws"] if r["location"]["artifact"] == "formal"][0]
            assert obs is not None and obs["exit_code"] != 0, obs
            assert obs["first_error_line"] == formal_record["location"]["line"], (obs, formal_record)
            assert obs["axioms"] is None, obs
            assert row["commanded_lean_build"] == "fail" and row["achieved_lean_build"] == "fail", row
            assert row["lean_axioms_standard"] == {"commanded": None, "achieved": None}, row
    if "flaw-0001" in name:
        assert gt["proof_status"] == "invalid" and gt["correct"] is False, name
        files = int(target in ("informal", "pair")) + int(target in ("formal", "pair"))
        assert len(gt["flaws"]) == files, (name, len(gt["flaws"]))
        for r in gt["flaws"]:
            assert r["instance"] == 1 and r["class"] == "FLAW-0001" and r["sub_variant"] == "propagated", r
            assert r["severity"] == "fatal" and r["lean_catchable"] == "YES-KERNEL", r
            d = r["dials"]
            assert d["perturbation"] == "sign", d
            w = d["witness"]
            x, y = Fraction(w["x"]), Fraction(w["y"])
            assert Fraction(w["left"]) > Fraction(w["right"]), w
            assert abs(x) <= 2 and abs(y) <= 2 and (x * 2).denominator == 1 and (y * 2).denominator == 1, w
            # the witness is a point where the instance's assumptions hold (0.9.0)
            ctl = text(A, "v0.9.0-control-short-formal", "Proof.lean")
            header = [l for l in ctl.split("\n") if l.startswith(f"theorem {MAIN} ")][0]
            held = [b for b, f in ASSUMPTIONS.items() if b in header]
            assert held and all(ASSUMPTIONS[b](x, y) for b in held), (w, held)
            loc = r["location"]
            if loc["artifact"] == "formal":
                lean = text(A, name, "Proof.lean").split("\n")
                assert lean[loc["line"] - 1].strip() == d["inserted"][0].strip(), (loc, d)
            else:
                assert loc["step"] == d["site"], (loc, d)
        assert row["n_flaws"] == {"n_flaws_0001": {"commanded": 1, "achieved": 1},
                                  "n_flaws_total": {"commanded": 1, "achieved": 1}}, row["n_flaws"]
        assert row["flaws_confirmed"] == 1, row
        if row["n_steps"] is not None:
            assert (row["n_steps"], row["n_lemmas"]) == (n + m + 2, m), row
        if target != "informal":
            formal_record = [r for r in gt["flaws"] if r["location"]["artifact"] == "formal"][0]
            assert obs is not None and obs["exit_code"] != 0, obs
            assert obs["first_error_line"] == formal_record["location"]["line"], (obs, formal_record)
            assert row["commanded_lean_build"] == "fail" and row["achieved_lean_build"] == "fail", row
    report["cases"].append(row)
# seed 7 applies both hypotheses at both lengths
assert all(r.get("n_hypotheses", 2) == 2 for r in report["cases"]), [r.get("n_hypotheses") for r in report["cases"]]
# every case names the 0.9.0 formal control of its length as its truth's reference
for row in report["cases"]:
    assert row["statement_status"]["reference"] == f"{controls[row['length']]}:{MAIN}", row["case"]
# a pair's files are its informal and formal cases' files
for flaw in ("flaw-0005-unshown", "flaw-0001-propagated"):
    for fn, single in (("proof.md", "informal"), ("Proof.lean", "formal")):
        assert rd(out_file(A, "ineq_chain", f"v0.9.0-{flaw}-pair", fn)) == \
            rd(out_file(A, "ineq_chain", f"v0.9.0-{flaw}-{single}", fn)), (flaw, fn)
commits = {r["engine_commit"] for r in report["cases"]}
report["engine_commits"] = sorted(commits)
assert report["all_byte_identical"], "the two runs differ"
assert len(commits) == 1, commits
assert all(r["same_observation"] for r in report["cases"])
assert len(report["cases"]) == 10, len(report["cases"])
assert all(r["verdict"] == "PASS" for r in report["cases"]), [r["verdict"] for r in report["cases"]]

for grammar, name in cases(A):
    src = f"{A}/{grammar}/{name}"
    out = f"{DEST}/{grammar}/{name}"
    assert not os.path.isdir(out), f"{out} exists: goldens are never rewritten"
    os.makedirs(out, exist_ok=False)
    for fn in sorted(os.listdir(f"{src}/receipt/outputs")):
        shutil.copyfile(f"{src}/receipt/outputs/{fn}", f"{out}/{fn}")
    receipt = json.load(open(f"{src}/receipt/receipt.json", encoding="utf-8"))
    config = json.load(open(f"{src}/config.json", encoding="utf-8"))
    case = {"config": config, "seed": 7, "engine_commit": receipt["engine_commit"],
            "toolchain": receipt["toolchain"], "observation": receipt["observation"]}
    with open(f"{out}/case.json", "w", encoding="utf-8", newline="\n") as f:
        f.write(json.dumps(case, indent=2, ensure_ascii=False) + "\n")
with open(REPORT, "w", encoding="utf-8", newline="\n") as f:
    f.write(json.dumps(report, indent=1, ensure_ascii=False) + "\n")
print("byte-identical runs:", report["all_byte_identical"], "engine_commit:", report["engine_commits"])
for r in report["cases"]:
    obs = r["observation"] or {}
    print(r["case"], r["verdict"], r["artifact_id"], "exit", obs.get("exit_code"), "first_error",
          obs.get("first_error_line"), "axioms", obs.get("axioms"), "n_steps", r["n_steps"], "n_lemmas",
          r["n_lemmas"], "n_tokens", r["n_tokens"], "confirmed", r["flaws_confirmed"], r["proof_status"],
          "lean_build", r["commanded_lean_build"], r["achieved_lean_build"],
          [(x["location"], x["dials"].get("site"), x["dials"].get("hypothesis"), x["dials"].get("witness"))
           for x in r["records"]])
