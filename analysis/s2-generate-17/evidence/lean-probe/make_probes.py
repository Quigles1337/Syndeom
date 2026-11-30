"""Authoring aid for packet 17's Lean probes (no result authority, SD10).

It only concatenates hand-written blocks: every expression below was written by hand from the
`s2_grammar` 0.9.0 short control golden (ineq_chain, (8, 0), seed 7) and from the atom table's
increments. Nothing here is computed, and nothing here is the crate's code. Lean is the check:
a wrong sum fails to build.

usage: python -I -X utf8 make_probes.py <output directory>
"""
import sys
from pathlib import Path

MAIN = "syndeom_s2_grammar_ineq_chain"
IMPORTS = "import Mathlib.Basic.Real.Basic\nimport Mathlib.Tactic.Linarith\n"
TAIL = (
    f"#print axioms {MAIN}\n"
    "open Lean in\n"
    "#eval show Lean.Meta.MetaM Unit from do\n"
    "  let env ← Lean.getEnv\n"
    "  for (n, ci) in env.constants.map₂.toList do\n"
    '    IO.println s!"used-constants {n}: {ci.getUsedConstantsAsSet.toList}"\n'
)

# The chain's expressions e_0..e_8 as the golden prints them (atoms: amgm_x_y, sq_x_sub_1,
# sq_x_add_y, sq_x_add_1, sq_x_sub_y, abs_x_sub_y, abs_x_add_y, abs_x_add_y).
E = [
    "2 * x * y + 2 * |x + y| + |x - y|",
    "x ^ 2 + y ^ 2 + 2 * |x + y| + |x - y|",
    "2 * x ^ 2 + y ^ 2 - 2 * x + 1 + 2 * |x + y| + |x - y|",
    "3 * x ^ 2 + 2 * x * y + 2 * y ^ 2 - 2 * x + 1 + 2 * |x + y| + |x - y|",
    "4 * x ^ 2 + 2 * x * y + 2 * y ^ 2 + 2 + 2 * |x + y| + |x - y|",
    "5 * x ^ 2 + 3 * y ^ 2 + 2 + 2 * |x + y| + |x - y|",
    "5 * x ^ 2 + 3 * y ^ 2 + x - y + 2 + 2 * |x + y|",
    "5 * x ^ 2 + 3 * y ^ 2 + 2 * x + 2 + |x + y|",
    "5 * x ^ 2 + 3 * y ^ 2 + 3 * x + y + 2",
]
HINTS = [
    "two_mul_le_add_sq x y",
    "sq_nonneg (x - 1)",
    "sq_nonneg (x + y)",
    "sq_nonneg (x + 1)",
    "sq_nonneg (x - y)",
    "abs_of_nonneg h_x_sub_y",
    "abs_of_nonneg h_x_add_y",
    "abs_of_nonneg h_x_add_y",
]
HEADER = (
    f"theorem {MAIN} (x y : ℝ) (hxy : y ≤ x) (hx : 0 ≤ x) (hy : 0 ≤ y) : {E[0]} ≤ {E[8]} := by\n"
    "  have h_x_sub_y : 0 ≤ x - y := sub_nonneg.mpr hxy\n"
    "  have h_x_add_y : 0 ≤ x + y := add_nonneg hx hy\n"
)


def decl(name: str, left: str, right: str, hint: str) -> str:
    """A closed declaration in the shape `lemma_step` emits."""
    return (
        f"theorem {name} : ∀ x y : ℝ, {left} ≤ {right} := by\n"
        "  intro x y\n"
        f"  linarith [{hint}]\n"
    )


def main_proof(cited: dict[int, str]) -> str:
    """The main declaration; `cited[c]` is the lemma chain step c cites."""
    out = HEADER
    for c in range(1, 9):
        proof = f"{cited[c]} x y" if c in cited else f"by linarith [{HINTS[c - 1]}]"
        if c == 1:
            out += f"  calc {E[0]} ≤ {E[1]} := {proof}\n"
        else:
            out += f"    _ ≤ {E[c]} := {proof}\n"
    return out


def file(decls: list[str], cited: dict[int, str]) -> str:
    return IMPORTS + "\n" + "".join(d + "\n" for d in decls) + main_proof(cited) + "\n" + TAIL


LEMMA_1 = decl(f"{MAIN}_lemma_1", E[1], E[2], HINTS[1])  # states chain step 2, which cites it
CITED = {2: f"{MAIN}_lemma_1"}

PROBES: dict[str, str] = {}

# P0. The 0.9.0 golden control as it is, with the audit tail: what a file with `have` lines prints.
PROBES["s2u_control_no_lemma"] = file([], {})

# P1. The same with chain step 2 stated as Lemma 1 and cited: what a control with a lemma prints.
PROBES["s2u_control"] = file([LEMMA_1], CITED)

# P2. Unused lemmas in BARE form, after the cited lemma: each states an atom of the table that
# the chain does not use, as its own one-step chain from its source (0 for a square).
PROBES["s2u_unused_bare"] = file(
    [
        LEMMA_1,
        decl(f"{MAIN}_unused_1", "0", "y ^ 2 - 2 * y + 1", "sq_nonneg (y - 1)"),
        decl(f"{MAIN}_unused_2", "2 * x", "x ^ 2 + 1", "two_mul_le_add_sq x 1"),
        decl(f"{MAIN}_unused_3", "|x + y|", "|x| + |y|", "abs_add_le x y"),
    ],
    CITED,
)

# P3. Unused lemmas in STEP form, after the cited lemma: each adds a hypothesis-free atom to a
# chain expression where the chain adds another atom.
PROBES["s2u_unused_step"] = file(
    [
        LEMMA_1,
        # e_0 + (y - 1)^2, where the chain applies AM-GM
        decl(
            f"{MAIN}_unused_1",
            E[0],
            "2 * x * y + y ^ 2 - 2 * y + 1 + 2 * |x + y| + |x - y|",
            "sq_nonneg (y - 1)",
        ),
        # e_3 + the triangle inequality (e_3 carries 2|x + y|), where the chain adds (x + 1)^2
        decl(
            f"{MAIN}_unused_2",
            E[3],
            "3 * x ^ 2 + 2 * x * y + 2 * y ^ 2 - 2 * x + 1 + |x| + |y| + |x + y| + |x - y|",
            "abs_add_le x y",
        ),
        # e_5 + AM-GM for x and 1 (e_5 carries no x term), where the chain applies a hypothesis
        decl(
            f"{MAIN}_unused_3",
            E[5],
            "6 * x ^ 2 + 3 * y ^ 2 - 2 * x + 3 + 2 * |x + y| + |x - y|",
            "two_mul_le_add_sq x 1",
        ),
        # e_7 + (x - y)^2: a base the chain reaches only under its assumptions
        decl(
            f"{MAIN}_unused_4",
            E[7],
            "6 * x ^ 2 - 2 * x * y + 4 * y ^ 2 + 2 * x + 2 + |x + y|",
            "sq_nonneg (x - y)",
        ),
    ],
    CITED,
)

# P4. Padding declarations on either side of the cited lemma, one of each candidate kind:
#   pad_1  re-derivation, step form: chain step 4 (e_3 ≤ e_4) derived again
#   pad_2  unused-lemma, step form: e_1 + (y - 1)^2 via AM-GM for y and 1
#   pad_3  re-derivation, step form, of the lemma-cited step 2: the same claim as Lemma 1
#   pad_4  re-derivation, bare form: the AM-GM atom the chain uses at step 1
#   pad_5  unused-lemma, bare form: a square the chain does not use
PROBES["s2u_padded"] = file(
    [
        decl(f"{MAIN}_pad_1", E[3], E[4], HINTS[3]),
        LEMMA_1,
        decl(
            f"{MAIN}_pad_2",
            E[1],
            "x ^ 2 + 2 * y ^ 2 - 2 * y + 1 + 2 * |x + y| + |x - y|",
            "two_mul_le_add_sq y 1",
        ),
        decl(f"{MAIN}_pad_3", E[1], E[2], HINTS[1]),
        decl(f"{MAIN}_pad_4", "2 * x * y", "x ^ 2 + y ^ 2", "two_mul_le_add_sq x y"),
        decl(f"{MAIN}_pad_5", "0", "y ^ 2 + 2 * y + 1", "sq_nonneg (y + 1)"),
    ],
    CITED,
)

# P5. Step form at a base that does not carry the atom's absolute-value source: the triangle
# inequality added to e_8, which has no |x + y|. The right side then has a negative
# absolute-value term, which no faithful chain expression has.
PROBES["s2u_step_neg_abs"] = file(
    [
        LEMMA_1,
        decl(
            f"{MAIN}_unused_1",
            E[8],
            "5 * x ^ 2 + 3 * y ^ 2 + 3 * x + y + 2 + |x| + |y| - |x + y|",
            "abs_add_le x y",
        ),
    ],
    CITED,
)

# P6. Candidate restated definitions of the absolute value, as unused declarations. Whether the
# grammar has `restated-definition` material is decided after this probe, not before.
PROBES["s2u_restated_definition"] = (
    IMPORTS
    + "\n"
    + LEMMA_1
    + "\n"
    + f"theorem {MAIN}_pad_1 : ∀ t : ℝ, |t| = max t (-t) := by\n"
    + "  intro t\n"
    + "  exact abs_eq_max_neg\n"
    + "\n"
    + f"theorem {MAIN}_pad_2 : ∀ t : ℝ, (0 ≤ t → |t| = t) ∧ (t < 0 → |t| = -t) := by\n"
    + "  intro t\n"
    + "  exact ⟨abs_of_nonneg, abs_of_neg⟩\n"
    + "\n"
    + main_proof(CITED)
    + "\n"
    + TAIL
)

# P7. EXPECTED TO FAIL: a hypothesis atom's step as a closed statement over all reals. The step
# e_5 ≤ e_6 turns |x - y| into x - y, which is false where x < y; no hint can close it.
PROBES["s2u_hyp_atom_closed"] = file(
    [
        LEMMA_1,
        decl(f"{MAIN}_unused_1", E[5], E[6], "abs_nonneg (x - y)"),
    ],
    CITED,
)


def main() -> None:
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for name, text in PROBES.items():
        (out / f"{name}.lean").write_bytes(text.encode("utf-8"))
        print(f"{name}.lean: {len(text.encode('utf-8'))} bytes, {text.count(chr(10))} lines")


if __name__ == "__main__":
    main()
