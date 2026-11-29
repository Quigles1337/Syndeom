"""Write the FLAW-0005 probes for ineq_chain (NEXT step 3: probes first, before any design in
the crate).

An authoring aid only (SD10: no result authority). It computes the merged normal forms of a few
hand-chosen inequality chains and writes each probe as a Lean file. The Lean files are what is
compiled (`run.sh`, one process at a time from `lean/`), and their outputs are the evidence.

A chain expression is packet 15's (monomials c * x^i * y^j, then |x|, |y|, |x + y|) with the
terms the hypothesis atoms consume: the absolute value |x - y| and the quotients x * y^2 / y^2
and y * x^2 / x^2, after the absolute values. A hypothesis atom applies a named theorem to a
hypothesis that a `have` line derives from an assumption in the statement's binders.
"""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))

ABS = ["x", "y", "x+y", "x-y"]
ABS_LEAN = {"x": "|x|", "y": "|y|", "x+y": "|x + y|", "x-y": "|x - y|"}
QUOT = ["xy2/y2", "yx2/x2"]
QUOT_LEAN = {"xy2/y2": "x * y ^ 2 / y ^ 2", "yx2/x2": "y * x ^ 2 / x ^ 2"}

# assumption id -> the binder
ASSUMPTIONS = {
    "hxy": "(hxy : y ≤ x)",
    "hx": "(hx : 0 ≤ x)",
    "hy": "(hy : 0 ≤ y)",
    "hy0": "(hy0 : y ≠ 0)",
    "hx0": "(hx0 : x ≠ 0)",
}
# derived hypothesis name -> (statement, proof, the assumptions it uses)
HYPOTHESES = {
    "h_x_sub_y": ("0 ≤ x - y", "sub_nonneg.mpr hxy", ["hxy"]),
    "h_x_add_y": ("0 ≤ x + y", "add_nonneg hx hy", ["hx", "hy"]),
    "h_y_sq": ("y ^ 2 ≠ 0", "pow_ne_zero 2 hy0", ["hy0"]),
    "h_x_sq": ("x ^ 2 ≠ 0", "pow_ne_zero 2 hx0", ["hx0"]),
}

# atom id -> (increment, hint, source consumed in e_0, derived hypothesis or None)
ATOMS = {
    "sq_x_sub_y": ({("m", 2, 0): 1, ("m", 1, 1): -2, ("m", 0, 2): 1}, "sq_nonneg (x - y)", {}, None),
    "sq_x_add_y": ({("m", 2, 0): 1, ("m", 1, 1): 2, ("m", 0, 2): 1}, "sq_nonneg (x + y)", {}, None),
    "sq_x_sub_1": ({("m", 2, 0): 1, ("m", 1, 0): -2, ("m", 0, 0): 1}, "sq_nonneg (x - 1)", {}, None),
    "sq_y_sub_1": ({("m", 0, 2): 1, ("m", 0, 1): -2, ("m", 0, 0): 1}, "sq_nonneg (y - 1)", {}, None),
    "sq_x_add_1": ({("m", 2, 0): 1, ("m", 1, 0): 2, ("m", 0, 0): 1}, "sq_nonneg (x + 1)", {}, None),
    "sq_y_add_1": ({("m", 0, 2): 1, ("m", 0, 1): 2, ("m", 0, 0): 1}, "sq_nonneg (y + 1)", {}, None),
    "amgm_x_y": ({("m", 2, 0): 1, ("m", 1, 1): -2, ("m", 0, 2): 1}, "two_mul_le_add_sq x y",
                 {("m", 1, 1): 2}, None),
    "amgm_x_1": ({("m", 2, 0): 1, ("m", 1, 0): -2, ("m", 0, 0): 1}, "two_mul_le_add_sq x 1",
                 {("m", 1, 0): 2}, None),
    "amgm_y_1": ({("m", 0, 2): 1, ("m", 0, 1): -2, ("m", 0, 0): 1}, "two_mul_le_add_sq y 1",
                 {("m", 0, 1): 2}, None),
    "tri_x_y": ({("a", "x"): 1, ("a", "y"): 1, ("a", "x+y"): -1}, "abs_add_le x y",
                {("a", "x+y"): 1}, None),
    # the hypothesis atoms
    "abs_x_sub_y": ({("m", 1, 0): 1, ("m", 0, 1): -1, ("a", "x-y"): -1},
                    "abs_of_nonneg h_x_sub_y", {("a", "x-y"): 1}, "h_x_sub_y"),
    "abs_x_add_y": ({("m", 1, 0): 1, ("m", 0, 1): 1, ("a", "x+y"): -1},
                    "abs_of_nonneg h_x_add_y", {("a", "x+y"): 1}, "h_x_add_y"),
    "cancel_x_y2": ({("m", 1, 0): 1, ("q", "xy2/y2"): -1},
                    "mul_div_cancel_right₀ x h_y_sq", {("q", "xy2/y2"): 1}, "h_y_sq"),
    "cancel_y_x2": ({("m", 0, 1): 1, ("q", "yx2/x2"): -1},
                    "mul_div_cancel_right₀ y h_x_sq", {("q", "yx2/x2"): 1}, "h_x_sq"),
}


def add(e, d, k=1):
    out = dict(e)
    for key, c in d.items():
        out[key] = out.get(key, 0) + k * c
        if out[key] == 0:
            del out[key]
    return out


def order(e):
    monos = sorted((k for k in e if k[0] == "m"), key=lambda k: (-(k[1] + k[2]), -k[1]))
    abss = [("a", a) for a in ABS if ("a", a) in e]
    quots = [("q", q) for q in QUOT if ("q", q) in e]
    return monos + abss + quots


def mono_lean(c, i, j):
    parts = []
    if abs(c) != 1 or i + j == 0:
        parts.append(str(abs(c)))
    if i:
        parts.append("x" if i == 1 else f"x ^ {i}")
    if j:
        parts.append("y" if j == 1 else f"y ^ {j}")
    return " * ".join(parts)


def term_lean(key, c):
    if key[0] == "m":
        return mono_lean(c, key[1], key[2])
    if key[0] == "a":
        a = ABS_LEAN[key[1]]
        return a if abs(c) == 1 else f"{abs(c)} * {a}"
    q = QUOT_LEAN[key[1]]
    return q if abs(c) == 1 else f"{abs(c)} * ({q})"


def lean(e):
    if not e:
        return "0"
    out = ""
    for n, key in enumerate(order(e)):
        c = e[key]
        t = term_lean(key, c)
        if n == 0:
            out += ("-" if c < 0 else "") + t
        else:
            out += (" - " if c < 0 else " + ") + t
    return out


def chain(atoms):
    e0 = {}
    for a in atoms:
        e0 = add(e0, ATOMS[a][2])
    es = [e0]
    for a in atoms:
        es.append(add(es[-1], ATOMS[a][0]))
    return es


def hypotheses_of(atoms, lemma_steps=()):
    """The derived hypotheses the chain's steps use, in order of first application."""
    out = []
    for k, a in enumerate(atoms, start=1):
        h = ATOMS[a][3]
        if h is not None:
            assert k not in lemma_steps, "a hypothesis atom's step is never a lemma"
            if h not in out:
                out.append(h)
    return out


def binders(hyps):
    used = [a for h in hyps for a in HYPOTHESES[h][2]]
    return " ".join(["(x y : ℝ)"] + [b for a, b in ASSUMPTIONS.items() if a in used])


def lines(atoms, lemma_steps=(), drop=(), have_after=None, inline=False):
    """The file's lines: lemma declarations for the steps in `lemma_steps` (1-based), then the
    main declaration with one `have` per derived hypothesis before the `calc`. `drop` names the
    derived hypotheses whose `have` line is left out (FLAW-0005 `unshown`); `have_after` puts
    the `have` lines after chain step `have_after` instead; `inline` proves each hypothesis
    inside the hint, with no `have` line."""
    es = chain(atoms)
    n = len(atoms)
    hyps = hypotheses_of(atoms, lemma_steps)
    out = ["import Mathlib.Basic.Real.Basic", "import Mathlib.Tactic.Linarith", ""]
    names = {}
    for j, k in enumerate(sorted(lemma_steps), start=1):
        name = f"syndeom_s2_grammar_ineq_chain_lemma_{j}"
        names[k] = name
        out.append(f"theorem {name} : ∀ x y : ℝ, {lean(es[k - 1])} ≤ {lean(es[k])} := by")
        out.append("  intro x y")
        out.append(f"  linarith [{ATOMS[atoms[k - 1]][1]}]")
        out.append("")
    out.append(f"theorem syndeom_s2_grammar_ineq_chain {binders(hyps)} : {lean(es[0])} ≤ {lean(es[n])} := by")
    haves = [f"  have {h} : {HYPOTHESES[h][0]} := {HYPOTHESES[h][1]}" for h in hyps if h not in drop]
    if have_after is None and not inline:
        out.extend(haves)
    for k in range(1, n + 1):
        hint = ATOMS[atoms[k - 1]][1]
        h = ATOMS[atoms[k - 1]][3]
        if inline and h is not None:
            hint = hint.replace(h, f"({HYPOTHESES[h][1]})")
        proof = f"{names[k]} x y" if k in names else f"by linarith [{hint}]"
        if k == 1:
            out.append(f"  calc {lean(es[0])} ≤ {lean(es[1])} := {proof}")
        else:
            out.append(f"    _ ≤ {lean(es[k])} := {proof}")
        if have_after == k:
            out.extend(haves)
    return out


def write(name, text_lines, tail=True):
    body = "\n".join(text_lines) + "\n"
    if tail:
        body += "\n#print axioms syndeom_s2_grammar_ineq_chain\n"
    with open(os.path.join(HERE, name + ".lean"), "w", encoding="utf-8", newline="\n") as f:
        f.write(body)


def main():
    log = []

    def note(name, atoms, text):
        log.append(f"{name}: {', '.join(atoms)} -- {text}")

    # the sign condition from an order assumption: |x - y| = x - y under y ≤ x, at step 2
    sub = ["amgm_x_y", "abs_x_sub_y", "sq_x_sub_1", "tri_x_y"]
    write("s2h_sub_control", lines(sub))
    write("s2h_sub_unshown", lines(sub, drop=("h_x_sub_y",)), tail=False)
    note("s2h_sub", sub, "application at step 2")

    # the sign condition from two assumptions: |x + y| = x + y under 0 ≤ x and 0 ≤ y, at step 1
    # (the `calc` opening line)
    addc = ["abs_x_add_y", "sq_x_add_y", "amgm_y_1", "tri_x_y"]
    write("s2h_add_control", lines(addc))
    write("s2h_add_unshown_first", lines(addc, drop=("h_x_add_y",)), tail=False)
    note("s2h_add", addc, "application at step 1")

    # the non-zero divisor: x * y^2 / y^2 = x under y ≠ 0, applied twice (steps 2 and 4), so e_0
    # carries the quotient with coefficient 2; the last step is an application
    cancel = ["sq_x_sub_y", "cancel_x_y2", "amgm_x_1", "cancel_x_y2"]
    write("s2h_cancel_control", lines(cancel))
    write("s2h_cancel_unshown_shared", lines(cancel, drop=("h_y_sq",)), tail=False)
    note("s2h_cancel", cancel, "applications at steps 2 and 4 (the last), one hypothesis")

    # every hypothesis atom in one chain of 12 steps with two cited lemmas
    mixed = ["sq_x_add_y", "abs_x_sub_y", "amgm_x_1", "cancel_y_x2", "tri_x_y", "abs_x_add_y",
             "sq_y_sub_1", "cancel_x_y2", "amgm_x_y", "abs_x_sub_y", "sq_x_add_1", "cancel_y_x2"]
    write("s2h_mixed_control", lines(mixed, lemma_steps=(3, 9)))
    write("s2h_mixed_unshown_one_of_four", lines(mixed, lemma_steps=(3, 9), drop=("h_x_add_y",)),
          tail=False)
    write("s2h_mixed_unshown_shared", lines(mixed, lemma_steps=(3, 9), drop=("h_x_sub_y",)),
          tail=False)
    note("s2h_mixed", mixed, "lemmas at steps 3 and 9; h_x_sub_y applied at 2 and 10, h_x_sq at 4 "
         "and 12, h_x_add_y at 6, h_y_sq at 8")

    # where a `have` may stand: after a chain step it breaks the `calc` block
    write("s2h_sub_have_inside_calc", lines(sub, have_after=2), tail=False)
    # the hypothesis proved inside the hint: no `have` line to remove
    write("s2h_sub_inline", lines(sub, inline=True))

    atoms = [
        "import Mathlib.Basic.Real.Basic",
        "import Mathlib.Tactic.Linarith",
        "",
        "-- the named theorems, each applied to a hypothesis a `have` derives from the binders",
        "example (x y : ℝ) (hxy : y ≤ x) : |x - y| = x - y := by",
        "  have h_x_sub_y : 0 ≤ x - y := sub_nonneg.mpr hxy",
        "  exact abs_of_nonneg h_x_sub_y",
        "example (x y : ℝ) (hx : 0 ≤ x) (hy : 0 ≤ y) : |x + y| = x + y := by",
        "  have h_x_add_y : 0 ≤ x + y := add_nonneg hx hy",
        "  exact abs_of_nonneg h_x_add_y",
        "example (x y : ℝ) (hy0 : y ≠ 0) : x * y ^ 2 / y ^ 2 = x := by",
        "  have h_y_sq : y ^ 2 ≠ 0 := pow_ne_zero 2 hy0",
        "  exact mul_div_cancel_right₀ x h_y_sq",
        "example (x y : ℝ) (hx0 : x ≠ 0) : y * x ^ 2 / x ^ 2 = y := by",
        "  have h_x_sq : x ^ 2 ≠ 0 := pow_ne_zero 2 hx0",
        "  exact mul_div_cancel_right₀ y h_x_sq",
        "-- each closing a merged chain step by linarith with the application as the one hint",
        "example (x y : ℝ) (hxy : y ≤ x) : x ^ 2 + 2 * |x - y| ≤ x ^ 2 + x - y + |x - y| := by",
        "  have h_x_sub_y : 0 ≤ x - y := sub_nonneg.mpr hxy",
        "  linarith [abs_of_nonneg h_x_sub_y]",
        "example (x y : ℝ) (hy0 : y ≠ 0) : x ^ 2 + 2 * (x * y ^ 2 / y ^ 2) ≤ x ^ 2 + x + x * y ^ 2 / y ^ 2 := by",
        "  have h_y_sq : y ^ 2 ≠ 0 := pow_ne_zero 2 hy0",
        "  linarith [mul_div_cancel_right₀ x h_y_sq]",
        "-- other derivations of the same hypotheses",
        "example (x y : ℝ) (hxy : y ≤ x) : 0 ≤ x - y := by linarith",
        "example (x y : ℝ) (hx : 0 ≤ x) (hy : 0 ≤ y) : 0 ≤ x + y := by positivity",
        "example (y : ℝ) (hy0 : y ≠ 0) : y ^ 2 ≠ 0 := by positivity",
        "example (y : ℝ) (hy0 : y ≠ 0) : 0 < y ^ 2 := by positivity",
        "-- EXPECTED TO FAIL: positivity does not read an order assumption between two variables",
        "example (x y : ℝ) (hxy : y ≤ x) : 0 ≤ x - y := by positivity",
        "-- EXPECTED TO FAIL: the step without its application (linarith alone)",
        "example (x y : ℝ) (hxy : y ≤ x) : x ^ 2 + 2 * |x - y| ≤ x ^ 2 + x - y + |x - y| := by",
        "  linarith",
        "-- EXPECTED TO FAIL: the cancellation step without its application",
        "example (x y : ℝ) (hy0 : y ≠ 0) : x ^ 2 + 2 * (x * y ^ 2 / y ^ 2) ≤ x ^ 2 + x + x * y ^ 2 / y ^ 2 := by",
        "  linarith",
        "-- EXPECTED TO FAIL: the assumption itself is not the theorem's hypothesis",
        "example (x y : ℝ) (hxy : y ≤ x) : |x - y| = x - y := abs_of_nonneg hxy",
        "-- EXPECTED TO FAIL: the divisor's hypothesis is y ^ 2 ≠ 0, not y ≠ 0",
        "example (x y : ℝ) (hy0 : y ≠ 0) : x * y ^ 2 / y ^ 2 = x := mul_div_cancel_right₀ x hy0",
    ]
    with open(os.path.join(HERE, "s2h_atoms.lean"), "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(atoms) + "\n")

    for line in log:
        print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main())
