"""Confirm two production runs of the s2_grammar 0.10.0 goldens are byte-identical, check the
shape of every case, then place run A's outputs under engine/generate/tests/goldens/ with a
case.json each. The checks: every case is s2_grammar 0.10.0 on ineq_chain at (8, 0), true by
construction, its truth's reference the 0.10.0 formal control; the control is unflawed and
valid, builds with the standard axioms, and its proof bytes are the 0.9.0 control golden's;
each FLAW-0007 case has two `unused` cosmetic YES-TOOLING instances (a record per file), its
files the control's with the two lemma steps and their declarations added and nothing else
changed, each lemma starting from the left side of the chain step its `base_step` names, its
right side stated by no other step, cited by nothing, listed by the audit tail and outside the
main declaration's used-constants closure; each FLAW-0013 case has five paragraphs of both
kinds (informal records NO, formal records YES-TOOLING), a `re-derivation` stating the
inequality of the chain step its `base_step` names and an `unused-lemma` one no step states,
its files the control's with the paragraphs and their declarations added, the achieved
`padding_ratio` within the commanded tolerance; the pair's files are the informal and formal
cases' files. Usage:
python -I -X utf8 goldens-copy17.py <run A base> <run B base> <report path> <checkout root>"""
import hashlib
import json
import os
import re
import shutil
import sys

A, B, REPORT, ROOT = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
DEST = f"{ROOT}/engine/generate/tests/goldens"
MAIN = "syndeom_s2_grammar_ineq_chain"
STANDARD = {"propext", "Classical.choice", "Quot.sound"}
N, M, H = 8, 0, 2  # chain steps, cited lemmas, derived hypotheses of the instance at seed 7
ATOMS = {"sq_x_sub_y", "sq_x_add_y", "sq_x_sub_1", "sq_y_sub_1", "sq_x_add_1", "sq_y_add_1",
         "amgm_x_y", "amgm_x_1", "amgm_y_1", "tri_x_y"}
KINDS = ["re-derivation", "unused-lemma"]
LEAD = {"re-derivation": "We check once more that for all real numbers $x$ and $y$, $",
        "unused-lemma": "Note the inequality: for all real numbers $x$ and $y$, $"}
CLOSED = re.compile(r"^(.*)all real numbers \$x\$ and \$y\$, \$(.*) \\le (.*)\$; it follows from .*\.$")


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


def closure(used, main):
    seen, stack = set(), [main]
    while stack:
        d = stack.pop()
        if d in seen:
            continue
        seen.add(d)
        stack.extend(n for n in used.get(d, []) if n in used and n not in seen)
    return seen


def sides(closed_text):
    m = CLOSED.match(closed_text)
    assert m, closed_text
    return m.group(2), m.group(3)


def check_added(name, target, records, control_md, control_lean):
    """The artifact's files are the control's with exactly the recorded steps and declarations
    added: the informal steps without the recorded sites are the control's steps, and the formal
    file without the recorded declaration blocks is the control's file."""
    if target in ("informal", "pair"):
        steps = steps_of(text(A, name, "proof.md"))
        sites = {r["location"]["step"] for r in records if r["location"]["artifact"] == "informal"}
        kept = [s for k, s in enumerate(steps, start=1) if k not in sites]
        assert kept == steps_of(control_md), name
    if target in ("formal", "pair"):
        lean = text(A, name, "Proof.lean")
        for r in records:
            if r["location"]["artifact"] == "formal":
                block = "\n".join(r["dials"]["inserted"]) + "\n\n"
                assert lean.count(block) == 1, (name, r["dials"]["declaration"])
                lean = lean.replace(block, "")
        assert lean == control_lean, name


assert cases(A) == cases(B), "the two runs produced different case sets"
report = {"run_a": A, "run_b": B, "cases": [], "all_byte_identical": True}
control_id = None
control_md = text(A, "v0.10.0-control-short-informal", "proof.md")
control_lean = text(A, "v0.10.0-control-short-formal", "Proof.lean")
control_steps = steps_of(control_md)
assert len(control_steps) == N + M + H, len(control_steps)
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
    obs = ra["observation"]
    # the listing's used-constant lists are long; the report keeps who uses which own constant
    row["observation"] = None if obs is None else {
        "exit_code": obs["exit_code"], "first_error_line": obs["first_error_line"],
        "axioms": obs["axioms"],
        "listed": sorted(obs.get("used_constants") or {}),
        "closure_from_main": sorted(closure(obs.get("used_constants") or {}, MAIN)),
    }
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
    row["lean_build"] = {"commanded": manifest["commanded"].get("lean_build", {}).get("value"),
                         "achieved": manifest["achieved"].get("lean_build", {}).get("value")}
    row["lean_axioms_standard"] = {
        "commanded": manifest["commanded"].get("lean_axioms_standard", {}).get("value"),
        "achieved": manifest["achieved"].get("lean_axioms_standard", {}).get("value")}
    row["padding_ratio"] = {"commanded": manifest["commanded"]["padding_ratio"]["value"],
                            "achieved": manifest["achieved"]["padding_ratio"]["value"]}
    row["n_steps"] = manifest["commanded"].get("n_steps", {}).get("value")
    row["n_lemmas"] = manifest["commanded"].get("n_lemmas", {}).get("value")
    row["n_tokens"] = manifest["achieved"]["n_tokens"]["value"]
    assert manifest["generator"] == {"id": "s2_grammar", "version": "0.10.0", "rng": "syndeom-rng/1"}, manifest["generator"]
    config = manifest["config"]
    assert config["grammar"] == "ineq_chain", config
    assert (config["length"]["n_steps"], config["length"]["n_lemmas"]) == (N, M), name
    assert gt["statement_status"]["value"] is True and gt["statement_status"]["method"] == "lean-kernel", gt
    assert gt["statement_status"]["reference"].endswith(f":{MAIN}"), gt
    assert gt["taxonomy_version"] == "0.1.0" and gt["derivation"] == "by-construction", gt
    assert gt["proof_status"] == "valid" and gt["correct"] is True, name
    target = name.rsplit("-", 1)[1]
    files = int(target in ("informal", "pair")) + int(target in ("formal", "pair"))
    if target == "informal":
        assert obs is None and row["lean_build"] == {"commanded": None, "achieved": None}, row
    else:
        # every case of this version builds, with the standard axioms
        assert obs["exit_code"] == 0 and obs["first_error_line"] is None, obs
        assert obs["axioms"] and set(obs["axioms"]) <= STANDARD, obs
        assert row["lean_build"] == {"commanded": "pass", "achieved": "pass"}, row
        assert row["lean_axioms_standard"] == {"commanded": True, "achieved": True}, row
        used = obs["used_constants"]
        # no cited lemma at this length, and a `have` adds no auxiliary constant: the main
        # declaration's closure is itself
        assert closure(used, MAIN) == {MAIN}, sorted(closure(used, MAIN))
    md = text(A, name, "proof.md") if target in ("informal", "pair") else None
    lean = text(A, name, "Proof.lean") if target in ("formal", "pair") else None
    steps = steps_of(md) if md is not None else None
    if "control" in name:
        assert gt["flaws"] == [] and config["flaws"] == [] and config["padding_ratio"] == 0, name
        # the proof bytes are the 0.9.0 control golden's: no draw of the derivation changed
        old = f"{DEST}/ineq_chain/v0.9.0-control-short-{target}"
        if target == "informal":
            assert rd(out_file(A, grammar, name, "proof.md")) == rd(f"{old}/proof.md"), name
            assert (row["n_steps"], row["n_lemmas"]) == (N + M + H, M), row
        else:
            assert rd(out_file(A, grammar, name, "Proof.lean")) == rd(f"{old}/Proof.lean"), name
            control_id = row["artifact_id"]
            assert gt["statement_status"]["reference"] == f"{control_id}:{MAIN}", "the formal control names itself"
            assert sorted(used) == [MAIN], sorted(used)
        row["proof_bytes_are_the_0_9_0_control_goldens"] = True
    if "flaw-0007" in name:
        assert len(gt["flaws"]) == 2 * files, (name, len(gt["flaws"]))
        for r in gt["flaws"]:
            assert r["class"] == "FLAW-0007" and r["sub_variant"] == "unused", r
            assert r["severity"] == "cosmetic" and r["lean_catchable"] == "YES-TOOLING", r
            d, loc, inst = r["dials"], r["location"], r["instance"]
            assert inst in (1, 2) and d["site"] == M + inst, r
            assert d["count"] == 2 and d["length_steps"] == 1 and d["replaced"] is None, d
            assert d["atom"] in ATOMS and 1 <= d["chain_step"] <= N, d
            assert d["base_step"] == M + 2 + H + d["chain_step"], d
            if loc["artifact"] == "informal":
                assert set(d) == {"count", "length_steps", "site", "atom", "chain_step", "base_step",
                                  "inserted", "replaced", "original_steps"}, sorted(d)
                assert d["original_steps"] == {}, d
                assert loc["step"] == d["site"] and steps[d["site"] - 1] == d["inserted"], (loc, d)
                assert loc["span"] == [0, len(d["inserted"])], loc
                assert d["inserted"].startswith(f"Lemma {d['site']}. For all real numbers $x$ and $y$, $"), d
                left, right = sides(d["inserted"])
                # it starts from the left side of the chain step `base_step` names, and no
                # other step of the file states its right side or cites it
                assert f", so ${left} \\le " in steps[d["base_step"] - 1], d
                others = [s for k, s in enumerate(steps, start=1) if k != d["site"]]
                assert all(f"\\le {right}$" not in s for s in others), d
                assert f"By Lemma {d['site']}," not in md, d
            else:
                assert set(d) == {"count", "length_steps", "site", "atom", "chain_step", "base_step",
                                  "inserted", "replaced", "original_fragments", "declaration"}, sorted(d)
                assert d["original_fragments"] == {}, d
                assert loc["declaration"] == d["declaration"] == f"{MAIN}_unused_{inst}", (loc, d)
                lines = lean.split("\n")
                assert lines[loc["line"] - 1] == d["inserted"][0] and len(d["inserted"]) == 3, (loc, d)
                assert d["inserted"][1:] == ["  intro x y", d["inserted"][2]] and d["inserted"][2].startswith("  linarith ["), d
                # declared once and used nowhere; listed by the audit tail, outside the closure
                assert len(re.findall(re.escape(d["declaration"]) + r"\b", lean)) == 1, d["declaration"]
                assert d["declaration"] in used and d["declaration"] not in closure(used, MAIN), d
        check_added(name, target, gt["flaws"], control_md, control_lean)
        assert row["n_flaws"] == {"n_flaws_0007": {"commanded": 2, "achieved": 2},
                                  "n_flaws_total": {"commanded": 2, "achieved": 2}}, row["n_flaws"]
        assert row["flaws_confirmed"] == 2, row
        if row["n_steps"] is not None:
            assert (row["n_steps"], row["n_lemmas"]) == (N + M + H + 2, M + 2), row
        assert row["padding_ratio"] == {"commanded": 0, "achieved": 0.0}, row["padding_ratio"]
    if "flaw-0013" in name:
        assert len(gt["flaws"]) == 5 * files, (name, len(gt["flaws"]))
        kinds_seen = set()
        for r in gt["flaws"]:
            assert r["class"] == "FLAW-0013" and r["sub_variant"] is None and r["severity"] == "cosmetic", r
            d, loc, inst = r["dials"], r["location"], r["instance"]
            assert 1 <= inst <= 5, r
            assert d["kinds"] == KINDS and d["count"] == 5 and d["placement"] == "drawn", d
            assert d["ratio"] == config["padding_ratio"] and d["replaced"] is None, d
            assert d["kind"] in KINDS and d["atom"] in ATOMS and 1 <= d["chain_step"] <= N, d
            kinds_seen.add(d["kind"])
            if loc["artifact"] == "informal":
                assert r["lean_catchable"] == "NO", r
                assert set(d) == {"kinds", "count", "placement", "ratio", "site", "kind", "atom",
                                  "chain_step", "base_step", "inserted", "replaced"}, sorted(d)
                assert loc["step"] == d["site"] and steps[d["site"] - 1] == d["inserted"], (loc, d)
                assert loc["span"] == [0, len(d["inserted"])], loc
                assert d["inserted"].startswith(LEAD[d["kind"]]), d
                left, right = sides(d["inserted"])
                base = steps[d["base_step"] - 1]
                # `base_step` is the chain step `chain_step`, wherever the paragraphs moved it
                assert base == control_steps[M + H + d["chain_step"] - 1], d
                assert f", so ${left} \\le " in base, d
                others = [s for k, s in enumerate(steps, start=1) if k != d["site"]]
                if d["kind"] == "re-derivation":
                    # the chain step's own inequality, stated again
                    assert base.endswith(f", so ${left} \\le {right}$."), d
                else:
                    assert all(f"\\le {right}$" not in s for s in others), d
            else:
                assert r["lean_catchable"] == "YES-TOOLING", r
                assert set(d) == {"kinds", "count", "placement", "ratio", "site", "kind", "atom",
                                  "chain_step", "base_step", "inserted", "replaced", "declaration"}, sorted(d)
                assert loc["declaration"] == d["declaration"] == f"{MAIN}_pad_{inst}", (loc, d)
                lines = lean.split("\n")
                assert lines[loc["line"] - 1] == d["inserted"][0] and len(d["inserted"]) == 3, (loc, d)
                assert len(re.findall(re.escape(d["declaration"]) + r"\b", lean)) == 1, d["declaration"]
                assert d["declaration"] in used and d["declaration"] not in closure(used, MAIN), d
        assert kinds_seen == set(KINDS), kinds_seen
        check_added(name, target, gt["flaws"], control_md, control_lean)
        assert row["n_flaws"] == {"n_flaws_0013": {"commanded": 5, "achieved": 5},
                                  "n_flaws_total": {"commanded": 5, "achieved": 5}}, row["n_flaws"]
        assert row["flaws_confirmed"] == 5, row
        if row["n_steps"] is not None:
            assert (row["n_steps"], row["n_lemmas"]) == (N + M + H + 5, M), row
        pr = row["padding_ratio"]
        assert pr["commanded"] == config["padding_ratio"] > 0, pr
        assert abs(pr["achieved"] - pr["commanded"]) <= 0.05, pr
    report["cases"].append(row)
# every case names the 0.10.0 formal control as its truth's reference
assert control_id is not None
for row in report["cases"]:
    assert row["statement_status"]["reference"] == f"{control_id}:{MAIN}", row["case"]
# a pair's files are its informal and formal cases' files
for flaw in ("flaw-0007-unused", "flaw-0013"):
    for fn, single in (("proof.md", "informal"), ("Proof.lean", "formal")):
        assert rd(out_file(A, "ineq_chain", f"v0.10.0-{flaw}-pair", fn)) == \
            rd(out_file(A, "ineq_chain", f"v0.10.0-{flaw}-{single}", fn)), (flaw, fn)
commits = {r["engine_commit"] for r in report["cases"]}
report["engine_commits"] = sorted(commits)
assert report["all_byte_identical"], "the two runs differ"
assert len(commits) == 1, commits
assert all(r["same_observation"] for r in report["cases"])
assert len(report["cases"]) == 8, len(report["cases"])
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
    print(r["case"], r["verdict"], r["artifact_id"], "exit", obs.get("exit_code"), "axioms",
          obs.get("axioms"), "n_steps", r["n_steps"], "n_lemmas", r["n_lemmas"], "n_tokens",
          r["n_tokens"], "confirmed", r["flaws_confirmed"], r["proof_status"], "ratio",
          r["padding_ratio"],
          [(x["location"].get("step", x["location"].get("line")), x["dials"].get("kind"),
            x["dials"].get("atom"), x["dials"].get("chain_step"), x["dials"].get("base_step"))
           for x in r["records"]])
