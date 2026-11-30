"""Mutation checks for s2_grammar 0.9.0 (packet 16): apply one mutation at a time to a source
file of the generator, run the 0.9.0 tests of ineq_chain, record whether they fail, then restore
the source byte for byte and verify its digest before the next mutation. A test that passed on
its first run is not yet evidence that it can fail (HANDOFF Session 53, BELIEF DELTAS).
Usage: python -I -X utf8 mutate16.py <checkout root> <log directory>
Never run while a golden production run is in flight: it edits producer inputs."""
import hashlib
import os
import subprocess
import sys

ROOT = sys.argv[1]
LOGDIR = sys.argv[2]
ENGINE = f"{ROOT}/engine"
INEQ = f"{ROOT}/engine/generate/src/ineq.rs"
TEMPLATE = f"{ROOT}/engine/generate/src/template.rs"

# (name, file, the text replaced (it occurs once), the replacement, what the mutation breaks)
MUTATIONS = [
    ("no-assumption-filter", INEQ,
     ".filter(|&(x2, y2)| assumptions.iter().all(|a| a.holds(x2, y2)))",
     ".filter(|&(_x2, _y2)| assumptions.len() < 99)",
     "a perturbation that is false only outside the instance's assumptions is admitted"),
    ("lemma-takes-a-hypothesis-atom", INEQ,
     "let bound = if sites.contains(&k) {\n                ATOMS.len()\n            } else {",
     "let bound = if sites.contains(&k) {\n                atom_count(version)\n            } else {",
     "a step that a lemma states may draw a hypothesis atom"),
    ("derivation-kept", INEQ,
     "    plan.steps.remove(removed - 1);\n    let site = control_site - 1;",
     "    let site = control_site - 1;",
     "FLAW-0005 unshown no longer removes the derivation step"),
    ("first-application-ignored", INEQ,
     ".filter_map(|&h| d.applications(h).first().map(|&c| d.plan_index(c)))",
     ".filter_map(|&h| d.applications(h).last().map(|&c| d.plan_index(c)))",
     "the site is the last application, not the first, of a hypothesis applied twice"),
    ("hypothesis-check-dropped", TEMPLATE,
     "                        .all(|t| t != removed && !t.contains(hypothesis));",
     "                        .all(|t| t.len() < usize::MAX);",
     "assemble confirms an unshown record although the file still states the hypothesis"),
]


def sha(b):
    return hashlib.sha256(b).hexdigest()


os.makedirs(LOGDIR, exist_ok=True)
for name, src, old, new, why in MUTATIONS:
    original = open(src, "rb").read()
    digest = sha(original)
    text = original.decode("utf-8")
    assert text.count(old) == 1, (name, text.count(old))
    mutated = text.replace(old, new, 1)
    assert mutated != text, name
    with open(src, "wb") as f:
        f.write(mutated.encode("utf-8"))
    try:
        r = subprocess.run(
            ["cargo", "test", "-p", "syndeom-generate", "--test", "ineq_hyp", "--quiet"],
            cwd=ENGINE, capture_output=True, text=True, encoding="utf-8", errors="replace",
        )
    finally:
        with open(src, "wb") as f:
            f.write(original)
    restored = sha(open(src, "rb").read())
    assert restored == digest, f"{name}: the source was not restored"
    out = (r.stdout + r.stderr).replace("\r\n", "\n").replace("\r", "\n")
    failed = sorted({l.split(" ")[0] for l in out.split("\n") if l.endswith("--- FAILED")}
                    | {l.strip() for l in out.split("\n") if l.startswith("    d") and "FAILED" not in l})
    with open(f"{LOGDIR}/mutation-{name}.log", "w", encoding="utf-8", newline="\n") as f:
        f.write(f"mutation: {name}\nfile: {os.path.relpath(src, ROOT).replace(os.sep, '/')}\n"
                f"breaks: {why}\nreplaced: {old}\nwith: {new}\n"
                f"cargo test exit: {r.returncode}\nsource digest before and after: {digest}\n"
                f"source restored: {restored == digest}\n\n{out}")
    print(name, "exit", r.returncode, "failing tests:", failed, "restored", restored == digest,
          digest[:12])
