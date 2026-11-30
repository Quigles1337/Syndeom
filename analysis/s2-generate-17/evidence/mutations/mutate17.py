"""Mutation checks for s2_grammar 0.10.0 (packet 17): apply one mutation at a time to a source
file of the generator, run the 0.10.0 tests of ineq_chain (the grammar's version facts and,
from the second run, the crate's unit tests with them), record whether they fail, then restore the source byte for byte and verify its digest before the
next mutation. A test that passed on its first run is not yet evidence that it can fail (HANDOFF
Session 53, BELIEF DELTAS; Session 56's finding).
Usage: python -I -X utf8 mutate17.py <checkout root> <log directory> [mutation name ...]
Never run while a golden production run is in flight: it edits producer inputs."""
import hashlib
import os
import subprocess
import sys

ROOT = sys.argv[1]
LOGDIR = sys.argv[2]
ONLY = sys.argv[3:]
ENGINE = f"{ROOT}/engine"
INEQ = f"{ROOT}/engine/generate/src/ineq.rs"
GRAMMAR = f"{ROOT}/engine/generate/src/grammar.rs"

# (name, file, the text replaced (it occurs once), the replacement, what the mutation breaks)
MUTATIONS = [
    ("own-step-offered", INEQ,
     "if a.increment != own && carries_abs_source(left, a) {",
     "if (a.increment != own || at == 0) && carries_abs_source(left, a) {",
     "a chain step's own inequality is offered as an instance the chain does not use"),
    ("negative-abs-admitted", INEQ,
     "if a.increment != own && carries_abs_source(left, a) {",
     "if a.increment != own && (carries_abs_source(left, a) || at == 9) {",
     "the triangle atom is added where the left side carries no |x + y|"),
    ("sibling-kept", INEQ,
     "    pool.retain(|&p| !same_inequality(p, pick));\n",
     "    pool.retain(|&p| p != pick);\n",
     "two lemmas or paragraphs of an artifact may state one inequality"),
    ("unused-before-cited", INEQ,
     "        let site = m + i;\n        let step = stated_lemma(",
     "        let site = i;\n        let step = stated_lemma(",
     "the unused lemmas are inserted before the cited lemmas"),
    ("unused-wrong-label", INEQ,
     "let mut stream = Stream::new(seed, UNUSED_LABEL);",
     "let mut stream = Stream::new(seed, \"injector/FLAW-0007/2\");",
     "the unused lemmas are drawn on another label"),
    ("base-step-ignores-unused-lemmas", INEQ,
     "let chain_offset = m + count + d.hypotheses().len();",
     "let chain_offset = m + d.hypotheses().len();",
     "base_step is the control's plan index, not this artifact's"),
    ("unused-count-check-dropped", INEQ,
     "    if count > available {\n",
     "    if count > available + 99 {\n",
     "a count beyond the instance's material is no longer refused with its number"),
    ("inequalities-counts-instances", INEQ,
     "                .any(|&p| same_inequality(p, i))\n",
     "                .any(|&p| p == i)\n",
     "the material is counted in instances, not in distinct inequalities"),
    ("re-derivation-from-unused", INEQ,
     "PaddingKind::ReDerivation => used_instances(d),",
     "PaddingKind::ReDerivation => unused_instances(d),",
     "a re-derivation paragraph states an instance the chain does not use"),
    ("hypothesis-step-rederived", INEQ,
     ".filter(|&(_, &at)| at < ATOMS.len())",
     ".filter(|&(_, &at)| at < ATOMS.len() + 2)",
     "a hypothesis atom's step is offered as a closed statement"),
    ("dead-kind-drawn", INEQ,
     ".filter(|&k| !pools[k].1.is_empty())",
     ".filter(|&k| pools[k].1.len() < usize::MAX)",
     "a kind without material left is still drawn"),
    ("before-reversed", INEQ,
     "            (instance - 1) as usize\n",
     "            0\n",
     "under `before` every paragraph is inserted at the front, reversing the drawn order"),
    ("position-may-follow-the-last-step", INEQ,
     "            stream.below(steps.len() as u64) as usize\n        };\n        let step = Step {",
     "            stream.below(steps.len() as u64 + 1) as usize\n        };\n        let step = Step {",
     "a drawn position may follow the plan's last step"),
    ("padding-wrong-label", INEQ,
     "let mut stream = Stream::new(seed, PADDING_LABEL);",
     "let mut stream = Stream::new(seed, \"padding/1\");",
     "the paragraphs are drawn on another label"),
    ("padding-count-check-dropped", INEQ,
     "    if count as usize > available {\n",
     "    if count as usize > available + 99 {\n",
     "a paragraph count beyond the instance's material is no longer refused with its number"),
    ("paragraph-lead-swapped", INEQ,
     "PaddingKind::ReDerivation => \"We check once more that for\",",
     "PaddingKind::ReDerivation => \"Note the inequality: for\",",
     "a re-derivation paragraph carries the unused-lemma lead-in"),
    ("class-realized-under-0.9.0", GRAMMAR,
     "\"FLAW-0007\" | \"FLAW-0013\" => version >= GrammarVersion::V0_10_0,",
     "\"FLAW-0007\" | \"FLAW-0013\" => version >= GrammarVersion::V0_9_0,",
     "realizes_on reports the two classes on ineq_chain one version early"),
    ("module-gate-opened-under-0.9.0", INEQ,
     "Some(spec) if spec.class == \"FLAW-0007\" && version >= GrammarVersion::V0_10_0 => {",
     "Some(spec) if spec.class == \"FLAW-0007\" && version >= GrammarVersion::V0_9_0 => {",
     "ineq::prepare's own version gate for FLAW-0007 opens one version early"),
    ("module-gate-0013-opened-under-0.9.0", INEQ,
     "Some(spec) if spec.class == \"FLAW-0013\" && version >= GrammarVersion::V0_10_0 => {",
     "Some(spec) if spec.class == \"FLAW-0013\" && version >= GrammarVersion::V0_9_0 => {",
     "ineq::prepare's own version gate for FLAW-0013 opens one version early"),
]


def sha(b):
    return hashlib.sha256(b).hexdigest()


os.makedirs(LOGDIR, exist_ok=True)
for name, src, old, new, why in MUTATIONS:
    if ONLY and name not in ONLY:
        continue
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
            ["cargo", "test", "-p", "syndeom-generate", "--lib", "--test", "ineq_pad", "--test",
             "grammar", "--quiet", "--no-fail-fast"],
            cwd=ENGINE, capture_output=True, text=True, encoding="utf-8", errors="replace",
        )
    finally:
        with open(src, "wb") as f:
            f.write(original)
    restored = sha(open(src, "rb").read())
    assert restored == digest, f"{name}: the source was not restored"
    out = (r.stdout + r.stderr).replace("\r\n", "\n").replace("\r", "\n")
    failed = sorted({l.split(" ")[0] for l in out.split("\n") if l.endswith("--- FAILED")})
    with open(f"{LOGDIR}/mutation-{name}.log", "w", encoding="utf-8", newline="\n") as f:
        f.write(f"mutation: {name}\nfile: {os.path.relpath(src, ROOT).replace(os.sep, '/')}\n"
                f"breaks: {why}\nreplaced: {old}\nwith: {new}\n"
                f"cargo test exit: {r.returncode}\nfailing tests: {failed}\n"
                f"source digest before and after: {digest}\n"
                f"source restored: {restored == digest}\n\n{out}")
    print(name, "exit", r.returncode, "failing tests:", failed, "restored", restored == digest,
          digest[:12], flush=True)
print("=== MUTATIONS end", flush=True)
