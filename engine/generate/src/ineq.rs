//! `s2_grammar` 0.8.0 — the grammar `ineq_chain` (ADR-0011 D6, D7; STATE's NEXT, S2 ordering
//! step 4): an inequality over ℝ in two variables, proved as a chain of `length.n_steps`
//! inequalities inside a `calc` block. Each step adds one instance of a true atom and is closed by
//! `linarith` with the atom's Mathlib lemma as its one hint, or by one of `length.n_lemmas` lemma
//! steps (D2) that state it and are cited. The grammar opens with its control and FLAW-0001
//! (`propagated`, `local`), probes first (Al's rulings on PR 39; packet 15's probes).
//!
//! **The atom library** (D6: "a fixed library of true atoms (squares are non-negative; two-term
//! AM–GM; the triangle inequality)") is the table [`ATOMS`]: six squares of small linear forms
//! (`sq_nonneg`), three instances of the two-term AM–GM inequality (`two_mul_le_add_sq`, whose
//! Mathlib docstring names the AM–GM inequality) and the triangle inequality for `x` and `y`
//! (`abs_add_le`). An expression is a sum of monomials `c · x^i · y^j` and absolute values
//! `c · |x|`, `c · |y|`, `c · |x + y|`, merged and ordered by [`normalize`] — monomials by total
//! degree, then by the exponent of `x`, both descending; then `|x|`, `|y|`, `|x + y|` — so the lines
//! of a chain of any length stay short (the probes: a 256-step chain's longest line is 175
//! characters). Step `k` adds its atom's increment, `e_k = e_{k-1} + increment`, so every step is
//! true by construction, and `linarith` closes it from the hint alone (the probes; without the
//! hint `linarith` fails, and `positivity` does not take a goal `a ≤ b`). The statement's left side
//! `e_0` is the sum of what the AM–GM and triangle steps consume (`2xy`, `2x`, `2y`; `|x + y|`), so
//! each such step visibly turns its source into the atom's larger side. The library's `source` is
//! this module — executor-authored synthetic material outside the S1 corpus (ADR-0011 D6, Al's
//! ruling 1 of 2026-10-27) — and nothing here is derived from `groundtruth/`.
//!
//! **Imports.** `Mathlib.Basic.Real.Basic` and `Mathlib.Tactic.Linarith`; the probes show each is
//! needed, and the pinned Mathlib deprecates `Mathlib.Data.Real.Basic` in favour of the first (since
//! 2026-08-27), so a file importing it would build with a deprecation warning.
//!
//! **Ground truth (D7)**, as for `ring_chain`: `value: true`, `method: lean-kernel`, the reference
//! the formal control of the same grammar, length and seed, at `syndeom_s2_grammar_ineq_chain`.
//!
//! **FLAW-0001 (D5), read for inequalities.** The perturbation kinds are `ring_chain`'s operations
//! on the site's right side `e_k` (ADR-0011 D5; Al's rulings on PR 33): `sign` flips one term's
//! sign; `coefficient` raises one non-constant term's coefficient by one in magnitude (an
//! absolute-value term is non-constant); `constant` does the same to the constant term, or adds `+
//! 1` when there is none; `exponent` raises one exponent of `x` or `y` in a monomial by one where
//! the raised monomial is not another term's. A target is admitted only when it makes the step
//! false: a point of a fixed grid at which `e_{k-1}` exceeds the perturbed `e_k` is found and
//! recorded as the record's `witness`, so a perturbation that leaves the inequality true is no flaw
//! and never chosen (the probes: such a step builds, and the first error moves to the next line).
//! The site is a `linarith`-closed chain step (never lemma-cited, never a lemma; for `local`, never
//! the last) at which the kind has an admitted target; the site, then the target, are drawn on
//! `injector/FLAW-0001/1`. The site keeps its terms in place with the one term perturbed.
//! `propagated` (fatal) adds every later step's increment to the perturbed expression, restating
//! the lemmas those steps cite, so the chain ends away from the claim of record, which is the
//! faithful one; Lean reports `linarith`'s failure at the site, then the theorem-level `calc.step`
//! goal. `local` (repairable) changes the site alone, so the next step asserts the faithful
//! consequence; its hint certifies only the faithful increment, so Lean usually reports a second
//! error there (the probes), but not necessarily — a reading flagged for Al (packet 15).
//!
//! RNG labels new in 0.8.0: `grammar/ineq_chain/step/<k>` (the atom step k adds) and
//! `grammar/ineq_chain/lemma/<j>` (the step lemma j states, among the steps not yet taken);
//! FLAW-0001 draws on `injector/FLAW-0001/1`, as on `ring_chain`.
//!
//! **0.9.0 — hypothesis atoms and FLAW-0005 `unshown`** (ADR-0011 D5, D6: "hypotheses … give
//! FLAW-0005 its sites"; Al's rulings on PR 39; packet 16's probes, run before this design). The
//! ten atoms of 0.8.0 need no hypothesis, so 0.9.0 adds atoms that do ([`HYPOTHESIS_ATOMS`]). Each
//! applies a named theorem — `abs_of_nonneg`, the absolute value of a non-negative number is the
//! number itself — to a hypothesis ([`HYPOTHESES`]) that the theorem needs and that a step of its
//! own derives from assumptions the statement carries ([`Assumption`]): `|x - y| = x - y` from
//! `0 ≤ x - y`, derived from `y ≤ x`; `|x + y| = x + y` from `0 ≤ x + y`, derived from `0 ≤ x` and
//! `0 ≤ y`. An instance that uses a hypothesis atom states its assumptions ("For all real numbers
//! $x$ and $y$ with $y \le x$, …") and carries them as binders after `(x y : ℝ)`; an instance that
//! uses none is stated as in 0.8.0.
//! - **The plan** is the lemma steps, then one derivation step per hypothesis the chain applies,
//!   in order of first application (`Since $y \le x$, $x - y \ge 0$.` and `have h_x_sub_y : 0 ≤ x -
//!   y := sub_nonneg.mpr hxy`), then the chain. The `have` lines stand before the `calc` block,
//!   because a `have` after a `calc` step breaks the block (the probes).
//! - **The derivation.** The lemma sites are drawn as in 0.8.0. Step `k`'s atom is drawn on the
//!   same label, `grammar/ineq_chain/step/<k>`, below the twelve atoms, or below the ten of 0.8.0
//!   when a lemma states the step: a lemma step is a closed statement over all reals, so a
//!   hypothesis atom's step is never a lemma. Under 0.8.0 the derivation is 0.8.0's, byte for
//!   byte.
//! - **FLAW-0001 under assumptions.** A target is admitted only when a grid point *satisfying the
//!   instance's assumptions* shows the perturbed step false: a step that fails only outside the
//!   assumptions is not false.
//! - **FLAW-0005 `unshown`** (gap) removes one derivation step: the informal step and its `have`
//!   line. The steps that apply the theorem to that hypothesis are unchanged, so the hypothesis is
//!   true and never established, and Lean reports an unknown identifier at each application, the
//!   first in output order at the first application's `calc` line, with no cascade (the probes;
//!   check K there). The site is the first application: an omission point at the start of that
//!   step in the informal file (ADR-0001 D3: "the place where the missing material would attach")
//!   and its `calc` line in the formal file. The hypothesis is drawn on `injector/FLAW-0005/1`
//!   among those the chain applies. `violated` needs a hand-authored violating object and is
//!   `s2_template`-only (D6); it is refused.
//!
//! No RNG label is new in 0.9.0 for the derivation: step k's draw keeps its label and changes its
//! bound. FLAW-0005 draws on `injector/FLAW-0005/1` (D4's own example of a label).
//!
//! **0.10.0 — FLAW-0007 `unused` and FLAW-0013** (ADR-0011 D5, D6; STATE's NEXT; packet 17's
//! probes, run before this design). The material of both is an **atom instance**
//! ([`AtomInstance`]): a hypothesis-free atom of [`ATOMS`] added to the left side of a chain
//! step, `e_{c-1} ≤ e_{c-1} + increment`. It is a closed statement over all reals, because every
//! atom of [`ATOMS`] holds everywhere; a hypothesis atom is never taken, since its step is false
//! outside the instance's assumptions (the probes). Stated as a declaration it has exactly the
//! shape of a cited lemma: `theorem … : ∀ x y : ℝ, a ≤ b := by intro x y; linarith [hint]`, before
//! the main declaration and away from its `have` lines.
//! - **An instance the chain does not use** ([`unused_instances`]) adds an atom to the left side of
//!   a step at which the chain adds another increment, so its inequality is no step of the chain.
//!   It is admitted only where that left side carries the atom's absolute-value source, so that no
//!   right side has a negative absolute-value term, as no faithful chain expression has. This is
//!   the material of an unused lemma and of an `unused-lemma` paragraph: a step the chain could
//!   have taken there and did not. Every instance has it at every length, which the atoms the chain
//!   never draws do not (packet 17: none of 200 seeds has one at 128 steps).
//! - **An instance the chain uses** ([`used_instances`]) is a chain step whose own atom is
//!   hypothesis-free. Stated again as a paragraph of its own it is a `re-derivation`.
//! - **FLAW-0007 `unused`** inserts `count` lemma steps after the cited lemmas, numbered after them
//!   and cited by nothing, each stating an instance the chain does not use, drawn without
//!   replacement on `injector/FLAW-0007/1`. Two instances at one step with one increment state one
//!   inequality (a square and its AM–GM atom), so drawing one removes the other. Each lemma is its
//!   own instance, cosmetic and `YES-TOOLING` (check T). The derivation steps and the chain follow
//!   unchanged, so a site's plan index grows by `count`.
//! - **FLAW-0013** inserts `count` paragraphs with their unused declarations `…_pad_<i>`, drawn on
//!   `padding`: per paragraph a kind among the spec's kinds that still have material, then an
//!   instance of that kind without replacement, then, under `drawn`, a position before a step of
//!   the plan as it then stands. `restated-definition` and `verbose-rewrite` have no generated
//!   material and are refused.
//!
//! The bytes 0.10.0 emits for a 0.9.0 config are 0.9.0's: no draw of the derivation changes.

use std::cmp::Reverse;

use serde_json::{Map, Value, json};
use syndeom_manifest::{LeanCatchable, Severity, StatementMethod, StatementStatus};

use crate::grammar::{
    Config, GrammarVersion, PERTURBATIONS, Perturbation, Style, Term, control_reference,
    mono_latex, mono_lean, sum_join,
};
use crate::plan::{
    LemmaHeader, LemmaKind, PaddingHeader, PaddingKind, Plan, Premise, Step, lemma_lines,
    padding_lines, render_formal, render_informal,
};
use crate::rng::Stream;
use crate::template::{
    FlawSpec, Injection, PaddingInsertion, Prepared, Producer, Target, check_spec, exact_keys,
    unique_span,
};

/// The grammar's name in a config (ADR-0011 D3, D6).
pub const INEQ_CHAIN: &str = "ineq_chain";
/// The main declaration's name (ADR-0011 D2: `syndeom_s2_<producer>_<theorem>`).
pub const MAIN_DECLARATION: &str = "syndeom_s2_grammar_ineq_chain";
/// The imports every `ineq_chain` file needs (D6: the minimal `Mathlib.*` modules; packet 15's
/// probes).
pub const IMPORTS: &[&str] = &["Mathlib.Basic.Real.Basic", "Mathlib.Tactic.Linarith"];
/// Where the material comes from (ADR-0011 D6, Al's ruling 1 of 2026-10-27).
pub const SOURCE: &str = "engine/generate/src/ineq.rs, s2_grammar 0.8.0: the ineq_chain atom library (ATOMS), executor-authored synthetic material outside the S1 corpus (ADR-0011 D6)";
/// Where the hypothesis atoms come from (0.9.0; ADR-0011 D6, Al's ruling 1 of 2026-10-27).
pub const SOURCE_0_9_0: &str = "engine/generate/src/ineq.rs, s2_grammar 0.9.0: the ineq_chain hypothesis atoms (HYPOTHESIS_ATOMS, HYPOTHESES and the assumptions they derive from), executor-authored synthetic material outside the S1 corpus (ADR-0011 D6)";
/// Where the unused-lemma and padding material comes from (0.10.0; ADR-0011 D6, Al's ruling 1 of
/// 2026-10-27).
pub const SOURCE_0_10_0: &str = "engine/generate/src/ineq.rs, s2_grammar 0.10.0: the ineq_chain unused-lemma and padding material (atom instances generated from ATOMS on the instance's own chain expressions), executor-authored synthetic material outside the S1 corpus (ADR-0011 D6)";
/// FLAW-0007 `unused`'s `count` range on `ineq_chain` (0.10.0; ADR-0011 D5): the lemma range's
/// bound. An instance may hold less material (a one-step chain has at most seven such
/// inequalities), and a count beyond it is refused.
pub const UNUSED_COUNT_RANGE: (u64, u64) = (1, 32);
/// FLAW-0007 `unused`'s `length_steps` on `ineq_chain` (0.10.0): each unused lemma is one
/// inequality, one step.
pub const UNUSED_LENGTH_STEPS: u64 = 1;
/// FLAW-0013's `count` range on `ineq_chain` (0.10.0; ADR-0011 D5), the lemma range's bound.
pub const PADDING_COUNT_RANGE: (u64, u64) = (1, 32);
/// The padding kinds `ineq_chain` has generated material for (0.10.0; ADR-0011 D5): a chain step
/// stated again is a `re-derivation`; an atom instance the chain does not use is an
/// `unused-lemma`. The plan states no definition, and a verbose rewrite of a step would be the
/// step again, so the other two kinds have none.
pub const PADDING_KINDS: &[PaddingKind] = &[PaddingKind::ReDerivation, PaddingKind::UnusedLemma];
/// The label of the stream that draws FLAW-0007 `unused`'s lemmas (D4), as on `ring_chain`.
pub const UNUSED_LABEL: &str = "injector/FLAW-0007/1";
/// The label of the stream that draws FLAW-0013's paragraphs (D4, D5).
pub const PADDING_LABEL: &str = "padding";
/// The witness grid (FLAW-0001): `x = X / 2` and `y = Y / 2` for integers `X` and `Y` with
/// `|X|, |Y| ≤ WITNESS_HALF_BOUND`, searched in order of `|X| + |Y|`, then `X`, then `Y`.
pub const WITNESS_HALF_BOUND: i64 = 4;

// ---- expressions --------------------------------------------------------------------------------

/// The absolute values an expression may carry, in the order a normal form lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AbsForm {
    X,
    Y,
    XPlusY,
    /// `|x - y|` (0.9.0): only a hypothesis atom's source carries it, so no 0.8.0 expression does.
    XSubY,
}

impl AbsForm {
    /// The absolute value as both files write it.
    pub fn text(self) -> &'static str {
        match self {
            AbsForm::X => "|x|",
            AbsForm::Y => "|y|",
            AbsForm::XPlusY => "|x + y|",
            AbsForm::XSubY => "|x - y|",
        }
    }

    /// Twice the absolute value at `(x2 / 2, y2 / 2)`.
    fn doubled(self, x2: i64, y2: i64) -> i64 {
        match self {
            AbsForm::X => x2,
            AbsForm::Y => y2,
            AbsForm::XPlusY => x2 + y2,
            AbsForm::XSubY => x2 - y2,
        }
        .abs()
    }
}

/// What a term multiplies: the monomial `x^i · y^j`, or an absolute value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    Mono(u32, u32),
    Abs(AbsForm),
}

impl Base {
    fn order(self) -> (u8, Reverse<u32>, Reverse<u32>, Option<AbsForm>) {
        match self {
            Base::Mono(i, j) => (0, Reverse(i + j), Reverse(i), None),
            Base::Abs(f) => (1, Reverse(0), Reverse(0), Some(f)),
        }
    }

    /// The degree in `(x, y)`: an absolute value of a linear form has degree 1.
    pub fn degree(self) -> u32 {
        match self {
            Base::Mono(i, j) => i + j,
            Base::Abs(_) => 1,
        }
    }
}

/// One term `c · base` with `c ≠ 0` in a normal form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ITerm {
    pub c: i64,
    pub base: Base,
}

impl ITerm {
    pub const fn mono(c: i64, i: u32, j: u32) -> ITerm {
        ITerm {
            c,
            base: Base::Mono(i, j),
        }
    }

    pub const fn abs(c: i64, f: AbsForm) -> ITerm {
        ITerm {
            c,
            base: Base::Abs(f),
        }
    }

    pub fn is_constant(self) -> bool {
        self.base == Base::Mono(0, 0)
    }
}

/// An expression: its terms, in normal form unless a FLAW-0001 site keeps a perturbed term in
/// place.
pub type Expr = Vec<ITerm>;

/// Merge equal bases, drop zero coefficients, and order the terms (see the module docs).
pub fn normalize(terms: &[ITerm]) -> Expr {
    let mut out: Expr = Vec::new();
    for t in terms {
        match out.iter_mut().find(|u| u.base == t.base) {
            Some(u) => u.c += t.c,
            None => out.push(*t),
        }
    }
    out.retain(|t| t.c != 0);
    out.sort_by_key(|t| t.base.order());
    out
}

/// The normal form of `a + b`.
pub fn add(a: &[ITerm], b: &[ITerm]) -> Expr {
    let mut all = a.to_vec();
    all.extend_from_slice(b);
    normalize(&all)
}

fn term_lean(t: ITerm) -> String {
    let abs = t.c.unsigned_abs();
    match t.base {
        Base::Mono(i, j) => mono_lean(Term::new(t.c, i, j), Style::default()),
        Base::Abs(f) if abs == 1 => f.text().to_string(),
        Base::Abs(f) => format!("{abs} * {}", f.text()),
    }
}

fn term_latex(t: ITerm) -> String {
    let abs = t.c.unsigned_abs();
    match t.base {
        Base::Mono(i, j) => mono_latex(Term::new(t.c, i, j), Style::default()),
        Base::Abs(f) if abs == 1 => f.text().to_string(),
        Base::Abs(f) => format!("{abs}{}", f.text()),
    }
}

/// The expression in `syndeom-lean/1`: `3 * x ^ 2 - 2 * x + 1 + |x| + 2 * |x + y|`; `0` when
/// empty.
pub fn lean(e: &[ITerm]) -> String {
    if e.is_empty() {
        return "0".to_string();
    }
    let parts: Vec<(bool, String)> = e.iter().map(|&t| (t.c < 0, term_lean(t))).collect();
    sum_join(&parts)
}

/// The expression in LaTeX: `3x^2 - 2x + 1 + |x| + 2|x + y|`; `0` when empty.
pub fn latex(e: &[ITerm]) -> String {
    if e.is_empty() {
        return "0".to_string();
    }
    let parts: Vec<(bool, String)> = e.iter().map(|&t| (t.c < 0, term_latex(t))).collect();
    sum_join(&parts)
}

/// One term with its sign, in `syndeom-lean/1` (a FLAW-0001 record's `monomial` dial).
pub fn signed_lean(t: ITerm) -> String {
    sum_join(&[(t.c < 0, term_lean(t))])
}

// ---- the atom library ---------------------------------------------------------------------------

/// The three atom families of D6.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// Squares are non-negative.
    Square,
    /// The two-term AM–GM inequality, `2uv ≤ u^2 + v^2`.
    AmGm,
    /// The triangle inequality, `|u + v| ≤ |u| + |v|`.
    Triangle,
    /// The absolute value of a non-negative number is the number itself, `|u| = u` for `0 ≤ u`
    /// (0.9.0): the family of the hypothesis atoms.
    AbsNonneg,
}

/// One atom: a true inequality, how the informal file states it, the Mathlib lemma instance
/// `linarith` takes as its one hint, what it adds to a chain expression (its larger side minus its
/// smaller side, merged), and what the statement's left side carries for it to consume (empty for
/// a square, which adds a term without consuming one).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Atom {
    pub id: &'static str,
    pub family: Family,
    pub fact: &'static str,
    pub hint: &'static str,
    pub increment: &'static [ITerm],
    pub source: &'static [ITerm],
}

const fn m(c: i64, i: u32, j: u32) -> ITerm {
    ITerm::mono(c, i, j)
}

const fn a(c: i64, f: AbsForm) -> ITerm {
    ITerm::abs(c, f)
}

/// The atom library (D6).
pub const ATOMS: &[Atom] = &[
    Atom {
        id: "sq_x_sub_y",
        family: Family::Square,
        fact: "(x - y)^2 \\ge 0",
        hint: "sq_nonneg (x - y)",
        increment: &[m(1, 2, 0), m(-2, 1, 1), m(1, 0, 2)],
        source: &[],
    },
    Atom {
        id: "sq_x_add_y",
        family: Family::Square,
        fact: "(x + y)^2 \\ge 0",
        hint: "sq_nonneg (x + y)",
        increment: &[m(1, 2, 0), m(2, 1, 1), m(1, 0, 2)],
        source: &[],
    },
    Atom {
        id: "sq_x_sub_1",
        family: Family::Square,
        fact: "(x - 1)^2 \\ge 0",
        hint: "sq_nonneg (x - 1)",
        increment: &[m(1, 2, 0), m(-2, 1, 0), m(1, 0, 0)],
        source: &[],
    },
    Atom {
        id: "sq_y_sub_1",
        family: Family::Square,
        fact: "(y - 1)^2 \\ge 0",
        hint: "sq_nonneg (y - 1)",
        increment: &[m(1, 0, 2), m(-2, 0, 1), m(1, 0, 0)],
        source: &[],
    },
    Atom {
        id: "sq_x_add_1",
        family: Family::Square,
        fact: "(x + 1)^2 \\ge 0",
        hint: "sq_nonneg (x + 1)",
        increment: &[m(1, 2, 0), m(2, 1, 0), m(1, 0, 0)],
        source: &[],
    },
    Atom {
        id: "sq_y_add_1",
        family: Family::Square,
        fact: "(y + 1)^2 \\ge 0",
        hint: "sq_nonneg (y + 1)",
        increment: &[m(1, 0, 2), m(2, 0, 1), m(1, 0, 0)],
        source: &[],
    },
    Atom {
        id: "amgm_x_y",
        family: Family::AmGm,
        fact: "2xy \\le x^2 + y^2",
        hint: "two_mul_le_add_sq x y",
        increment: &[m(1, 2, 0), m(-2, 1, 1), m(1, 0, 2)],
        source: &[m(2, 1, 1)],
    },
    Atom {
        id: "amgm_x_1",
        family: Family::AmGm,
        fact: "2x \\le x^2 + 1",
        hint: "two_mul_le_add_sq x 1",
        increment: &[m(1, 2, 0), m(-2, 1, 0), m(1, 0, 0)],
        source: &[m(2, 1, 0)],
    },
    Atom {
        id: "amgm_y_1",
        family: Family::AmGm,
        fact: "2y \\le y^2 + 1",
        hint: "two_mul_le_add_sq y 1",
        increment: &[m(1, 0, 2), m(-2, 0, 1), m(1, 0, 0)],
        source: &[m(2, 0, 1)],
    },
    Atom {
        id: "tri_x_y",
        family: Family::Triangle,
        fact: "|x + y| \\le |x| + |y|",
        hint: "abs_add_le x y",
        increment: &[a(1, AbsForm::X), a(1, AbsForm::Y), a(-1, AbsForm::XPlusY)],
        source: &[a(1, AbsForm::XPlusY)],
    },
];

// ---- the hypothesis atoms (0.9.0) ---------------------------------------------------------------

/// An assumption an instance's statement may carry (0.9.0): a binder after `(x y : ℝ)` and a
/// clause of the informal statement. The variants are in the order both files list them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Assumption {
    /// `y ≤ x`.
    YLeX,
    /// `0 ≤ x`.
    XNonneg,
    /// `0 ≤ y`.
    YNonneg,
}

impl Assumption {
    /// The binder's name.
    pub fn name(self) -> &'static str {
        match self {
            Assumption::YLeX => "hxy",
            Assumption::XNonneg => "hx",
            Assumption::YNonneg => "hy",
        }
    }

    /// The assumption in `syndeom-lean/1`.
    pub fn lean(self) -> &'static str {
        match self {
            Assumption::YLeX => "y ≤ x",
            Assumption::XNonneg => "0 ≤ x",
            Assumption::YNonneg => "0 ≤ y",
        }
    }

    /// The assumption in LaTeX.
    pub fn latex(self) -> &'static str {
        match self {
            Assumption::YLeX => "y \\le x",
            Assumption::XNonneg => "x \\ge 0",
            Assumption::YNonneg => "y \\ge 0",
        }
    }

    /// Whether the assumption holds at `(x2 / 2, y2 / 2)`.
    pub fn holds(self, x2: i64, y2: i64) -> bool {
        match self {
            Assumption::YLeX => y2 <= x2,
            Assumption::XNonneg => x2 >= 0,
            Assumption::YNonneg => y2 >= 0,
        }
    }
}

/// The assumptions as a clause of informal text: `$a$`, `$a$ and $b$`, `$a$, $b$ and $c$`.
pub fn assumptions_text(assumptions: &[Assumption]) -> String {
    let parts: Vec<String> = assumptions
        .iter()
        .map(|a| format!("${}$", a.latex()))
        .collect();
    match parts.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// A hypothesis a named theorem needs (0.9.0), derived in a step of its own from the statement's
/// assumptions: the name of its `have`, its statement in both notations, the term that proves it
/// and the assumptions that term uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hypothesis {
    pub name: &'static str,
    pub lean: &'static str,
    pub latex: &'static str,
    pub proof: &'static str,
    pub assumes: &'static [Assumption],
}

/// The derived hypotheses (0.9.0).
pub const HYPOTHESES: &[Hypothesis] = &[
    Hypothesis {
        name: "h_x_sub_y",
        lean: "0 ≤ x - y",
        latex: "x - y \\ge 0",
        proof: "sub_nonneg.mpr hxy",
        assumes: &[Assumption::YLeX],
    },
    Hypothesis {
        name: "h_x_add_y",
        lean: "0 ≤ x + y",
        latex: "x + y \\ge 0",
        proof: "add_nonneg hx hy",
        assumes: &[Assumption::XNonneg, Assumption::YNonneg],
    },
];

/// A hypothesis atom (0.9.0): an atom whose hint applies the named Mathlib theorem `theorem` to
/// the derived hypothesis `HYPOTHESES[hypothesis]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HypothesisAtom {
    pub atom: Atom,
    pub theorem: &'static str,
    pub hypothesis: usize,
}

/// The hypothesis atoms (0.9.0; D6: "hypotheses … give FLAW-0005 its sites"), after the ten of
/// [`ATOMS`] in the table a 0.9.0 step draws from. Each turns an absolute value the statement's
/// left side carries into the quantity itself, which is an equality under the hypothesis.
pub const HYPOTHESIS_ATOMS: &[HypothesisAtom] = &[
    HypothesisAtom {
        atom: Atom {
            id: "abs_x_sub_y",
            family: Family::AbsNonneg,
            fact: "|x - y| = x - y",
            hint: "abs_of_nonneg h_x_sub_y",
            increment: &[m(1, 1, 0), m(-1, 0, 1), a(-1, AbsForm::XSubY)],
            source: &[a(1, AbsForm::XSubY)],
        },
        theorem: "abs_of_nonneg",
        hypothesis: 0,
    },
    HypothesisAtom {
        atom: Atom {
            id: "abs_x_add_y",
            family: Family::AbsNonneg,
            fact: "|x + y| = x + y",
            hint: "abs_of_nonneg h_x_add_y",
            increment: &[m(1, 1, 0), m(1, 0, 1), a(-1, AbsForm::XPlusY)],
            source: &[a(1, AbsForm::XPlusY)],
        },
        theorem: "abs_of_nonneg",
        hypothesis: 1,
    },
];

/// How many atoms a chain step draws among under `version`: the ten of 0.8.0, and from 0.9.0 the
/// hypothesis atoms after them.
pub fn atom_count(version: GrammarVersion) -> usize {
    if version >= GrammarVersion::V0_9_0 {
        ATOMS.len() + HYPOTHESIS_ATOMS.len()
    } else {
        ATOMS.len()
    }
}

/// The hypothesis atom at a table index, if the index is one's.
pub fn hypothesis_atom(at: usize) -> Option<&'static HypothesisAtom> {
    at.checked_sub(ATOMS.len())
        .and_then(|i| HYPOTHESIS_ATOMS.get(i))
}

/// The atom at a table index: [`ATOMS`] first, then [`HYPOTHESIS_ATOMS`]. An index is always a
/// draw below [`atom_count`].
pub fn atom(at: usize) -> &'static Atom {
    match hypothesis_atom(at) {
        Some(h) => &h.atom,
        None => &ATOMS[at],
    }
}

/// The reason a faithful chain step gives: its atom, named and stated.
pub fn reason(atom: &Atom) -> String {
    match atom.family {
        Family::Square => format!("Since squares are non-negative, ${}$", atom.fact),
        Family::AmGm => format!("By the two-term AM-GM inequality, ${}$", atom.fact),
        Family::Triangle => format!("By the triangle inequality, ${}$", atom.fact),
        Family::AbsNonneg => format!(
            "Since the absolute value of a non-negative number is the number itself, ${}$",
            atom.fact
        ),
    }
}

/// A lemma step's closing note (D2): its atom, named and stated.
pub fn lemma_note(atom: &Atom) -> String {
    match atom.family {
        Family::Square => format!(
            "it follows from ${}$, since squares are non-negative",
            atom.fact
        ),
        Family::AmGm => format!(
            "it follows from the two-term AM-GM inequality ${}$",
            atom.fact
        ),
        Family::Triangle => format!("it follows from the triangle inequality ${}$", atom.fact),
        // never rendered: a hypothesis atom's step is never a lemma (the module docs)
        Family::AbsNonneg => format!(
            "it follows from ${}$, the absolute value of a non-negative number",
            atom.fact
        ),
    }
}

// ---- the derivation -----------------------------------------------------------------------------

/// An `ineq_chain` instance before it is a plan: the atom each chain step adds, the expressions
/// `e_0..e_n` (`e_0` the sum of the steps' sources), and the chain steps the lemmas state
/// (`sites[j - 1]` is the step lemma `j` states and the step that cites it; ascending).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Derivation {
    pub atoms: Vec<usize>,
    pub e: Vec<Expr>,
    pub sites: Vec<usize>,
}

impl Derivation {
    pub fn n(&self) -> usize {
        self.e.len() - 1
    }

    /// The lemma number (1-based) a chain step cites, if any.
    pub fn lemma_of(&self, c: usize) -> Option<usize> {
        self.sites.iter().position(|&s| s == c).map(|j| j + 1)
    }

    /// The derived hypotheses the chain applies (indices into [`HYPOTHESES`]), in order of first
    /// application (0.9.0); empty for every 0.8.0 derivation.
    pub fn hypotheses(&self) -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        for h in self
            .atoms
            .iter()
            .filter_map(|&at| hypothesis_atom(at).map(|h| h.hypothesis))
        {
            if !out.contains(&h) {
                out.push(h);
            }
        }
        out
    }

    /// The chain steps (1-based) whose atom applies a theorem to hypothesis `h`, ascending.
    pub fn applications(&self, h: usize) -> Vec<usize> {
        self.atoms
            .iter()
            .enumerate()
            .filter(|&(_, &at)| hypothesis_atom(at).is_some_and(|a| a.hypothesis == h))
            .map(|(k, _)| k + 1)
            .collect()
    }

    /// The assumptions the instance's statement carries: those its derived hypotheses use, in the
    /// order of [`Assumption`]; empty for every 0.8.0 derivation.
    pub fn assumptions(&self) -> Vec<Assumption> {
        let mut out: Vec<Assumption> = self
            .hypotheses()
            .iter()
            .filter_map(|&h| HYPOTHESES.get(h))
            .flat_map(|h| h.assumes.iter().copied())
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The plan step index (1-based) of chain step `c`: after the lemma steps and the derivation
    /// steps.
    pub fn plan_index(&self, c: usize) -> usize {
        self.sites.len() + self.hypotheses().len() + c
    }
}

/// The label of the stream that draws chain step `k`'s atom.
pub fn step_label(k: usize) -> String {
    format!("grammar/ineq_chain/step/{k}")
}

/// The label of the stream that draws the step lemma `j` states.
pub fn lemma_label(j: usize) -> String {
    format!("grammar/ineq_chain/lemma/{j}")
}

/// Derive an `ineq_chain` instance of `n` steps and `m` lemmas from `seed` (D4: one draw on
/// `grammar/ineq_chain/step/<k>` for step k's atom; one on `grammar/ineq_chain/lemma/<j>` for the
/// step lemma j states, among the steps not yet taken).
pub fn derive(n: usize, m: usize, seed: u64) -> Derivation {
    derive_with(GrammarVersion::V0_8_0, n, m, seed)
}

/// Derive an `ineq_chain` instance under `version`. Under 0.8.0 this is [`derive`]. From 0.9.0 the
/// lemma sites are drawn as before, and step k's atom is drawn on the same label below
/// [`atom_count`], or below the ten atoms of 0.8.0 when a lemma states the step, so that a
/// hypothesis atom's step is never a lemma (the module docs).
pub fn derive_with(version: GrammarVersion, n: usize, m: usize, seed: u64) -> Derivation {
    let mut remaining: Vec<usize> = (1..=n).collect();
    let mut sites = Vec::new();
    for j in 1..=m {
        let mut s = Stream::new(seed, &lemma_label(j));
        let pick = s.below(remaining.len() as u64) as usize;
        sites.push(remaining.remove(pick));
    }
    sites.sort_unstable();
    let atoms: Vec<usize> = (1..=n)
        .map(|k| {
            let bound = if sites.contains(&k) {
                ATOMS.len()
            } else {
                atom_count(version)
            };
            Stream::new(seed, &step_label(k)).below(bound as u64) as usize
        })
        .collect();
    let mut cur: Expr = Vec::new();
    for &at in &atoms {
        cur = add(&cur, atom(at).source);
    }
    let mut e = vec![cur.clone()];
    for &at in &atoms {
        cur = add(&cur, atom(at).increment);
        e.push(cur.clone());
    }
    Derivation { atoms, e, sites }
}

fn lemma_name(j: usize) -> String {
    format!("{MAIN_DECLARATION}_lemma_{j}")
}

/// A faithful chain step's text: the reason, then the step's inequality.
fn chain_text(atom: &Atom, a: &[ITerm], b: &[ITerm]) -> String {
    format!("{}, so ${} \\le {}$.", reason(atom), latex(a), latex(b))
}

/// The lemma step stating chain step `c`'s inequality (D2: a step whose text begins `Lemma j.`,
/// declared as a `theorem` whose claim is closed, proved by `intro x y` and the step's `linarith`).
fn lemma_step(j: usize, d: &Derivation, c: usize) -> Step {
    let atom = atom(d.atoms[c - 1]);
    stated_lemma(j, lemma_name(j), &d.e[c - 1], &d.e[c], atom)
}

/// What a closed statement of `a ≤ b` by `atom` says after its lead-in and the word "for", in
/// the informal file: the quantified variables, the inequality and the atom's closing note. A
/// cited lemma, an unused lemma and a padding paragraph all end this way.
fn closed_text(a: &[ITerm], b: &[ITerm], atom: &Atom) -> String {
    format!(
        "all real numbers $x$ and $y$, ${} \\le {}$; {}.",
        latex(a),
        latex(b),
        lemma_note(atom)
    )
}

/// The claim of a closed statement of `a ≤ b`: a declaration without binders.
fn closed_claim(a: &[ITerm], b: &[ITerm]) -> String {
    format!("∀ x y : ℝ, {} ≤ {}", lean(a), lean(b))
}

/// The proof of a closed statement by `atom`: `intro x y`, then `linarith` with the atom's hint.
fn closed_proof(atom: &Atom) -> Vec<String> {
    vec!["intro x y".to_string(), format!("linarith [{}]", atom.hint)]
}

/// Lemma `number`, named `name`, stating `a ≤ b` by `atom`: the one shape of a cited lemma
/// ([`lemma_step`]) and of an unused one (0.10.0), so that the two differ in nothing but whether
/// a chain step cites them.
fn stated_lemma(number: usize, name: String, a: &[ITerm], b: &[ITerm], atom: &Atom) -> Step {
    Step {
        text: format!("Lemma {number}. For {}", closed_text(a, b, atom)),
        fragment: closed_proof(atom),
        lemma: Some(LemmaHeader {
            kind: LemmaKind::Theorem,
            name,
            claim: closed_claim(a, b),
        }),
        padding: None,
        premises: Vec::new(),
    }
}

/// The `calc` line of chain step `c` — the first opens the block — with its proof term.
fn chain_line(c: usize, a: &[ITerm], b: &[ITerm], proof: &str) -> String {
    if c == 1 {
        format!("calc {} ≤ {} := {proof}", lean(a), lean(b))
    } else {
        format!("  _ ≤ {} := {proof}", lean(b))
    }
}

/// Chain step `c` of the main proof: one `calc` line closed by `linarith` with the atom's hint,
/// or by the lemma that states it, which it cites.
fn chain_step(d: &Derivation, c: usize) -> Step {
    let (a, b) = (&d.e[c - 1], &d.e[c]);
    let atom = atom(d.atoms[c - 1]);
    let (text, proof, premises) = match d.lemma_of(c) {
        Some(j) => (
            format!("By Lemma {j}, ${} \\le {}$.", latex(a), latex(b)),
            format!("{} x y", lemma_name(j)),
            vec![Premise {
                cites: lemma_name(j),
                phrase: format!("Lemma {j}"),
            }],
        ),
        None => (
            chain_text(atom, a, b),
            format!("by linarith [{}]", atom.hint),
            Vec::new(),
        ),
    };
    Step {
        text,
        fragment: vec![chain_line(c, a, b, &proof)],
        lemma: None,
        padding: None,
        premises,
    }
}

/// The step deriving hypothesis `h` (0.9.0): a main-proof step of its own, `Since <the
/// assumptions it uses>, <the hypothesis>.` and the `have` line that proves it from the binders.
/// FLAW-0005 `unshown` removes exactly this step.
pub fn hypothesis_step(h: &Hypothesis) -> Step {
    Step {
        text: format!("Since {}, ${}$.", assumptions_text(h.assumes), h.latex),
        fragment: vec![format!("have {} : {} := {}", h.name, h.lean, h.proof)],
        lemma: None,
        padding: None,
        premises: Vec::new(),
    }
}

/// The plan of a derivation (D2): the lemma steps first, in their order; then (0.9.0) one step
/// per derived hypothesis, in order of first application; then the chain. The statement carries
/// the assumptions the hypotheses derive from, when there are any.
pub fn plan_of(d: &Derivation, truth: StatementStatus) -> Plan {
    let n = d.n();
    let mut steps: Vec<Step> = d
        .sites
        .iter()
        .enumerate()
        .map(|(j, &c)| lemma_step(j + 1, d, c))
        .collect();
    steps.extend(
        d.hypotheses()
            .iter()
            .filter_map(|&h| HYPOTHESES.get(h))
            .map(hypothesis_step),
    );
    steps.extend((1..=n).map(|c| chain_step(d, c)));
    let assumptions = d.assumptions();
    let with = if assumptions.is_empty() {
        String::new()
    } else {
        format!(" with {}", assumptions_text(&assumptions))
    };
    let binders: String = assumptions
        .iter()
        .map(|a| format!(" ({} : {})", a.name(), a.lean()))
        .collect();
    Plan {
        title: "An inequality in two real variables".to_string(),
        statement: format!(
            "For all real numbers $x$ and $y${with}, ${} \\le {}$.",
            latex(&d.e[0]),
            latex(&d.e[n])
        ),
        imports: IMPORTS.iter().map(|s| s.to_string()).collect(),
        doc: None,
        main_declaration: MAIN_DECLARATION.to_string(),
        binders: format!("(x y : ℝ){binders}"),
        claim: format!("{} ≤ {}", lean(&d.e[0]), lean(&d.e[n])),
        truth,
        steps,
    }
}

/// `plan` → `inject` → `render` for one `ineq_chain` config under `version` (0.8.0 on), after
/// `grammar::prepare_with`'s shared checks; the classes realized are FLAW-0001, from 0.9.0
/// FLAW-0005 `unshown`, and from 0.10.0 FLAW-0007 `unused` and FLAW-0013.
pub(crate) fn prepare(
    version: GrammarVersion,
    cfg: &Config,
    config: &Value,
    config_hash: String,
    seed: u64,
) -> Result<Prepared, String> {
    let d = derive_with(version, cfg.n_steps as usize, cfg.n_lemmas as usize, seed);
    let truth = StatementStatus {
        value: Some(true),
        method: StatementMethod::LeanKernel,
        reference: control_reference(version, INEQ_CHAIN, cfg.n_steps, cfg.n_lemmas, seed)?,
    };
    let faithful = plan_of(&d, truth);
    let (plan, injection, further, padding) = match cfg.flaws.first() {
        None => (faithful, None, Vec::new(), Vec::new()),
        Some(spec) if spec.class == "FLAW-0001" => {
            let (plan, inj) = inject(&d, &faithful, spec, cfg.target, seed)?;
            (plan, Some(inj), Vec::new(), Vec::new())
        }
        Some(spec) if spec.class == "FLAW-0005" && version >= GrammarVersion::V0_9_0 => {
            let (plan, inj) = inject_unshown(&d, &faithful, spec, cfg.target, seed)?;
            (plan, Some(inj), Vec::new(), Vec::new())
        }
        Some(spec) if spec.class == "FLAW-0007" && version >= GrammarVersion::V0_10_0 => {
            let (plan, lemmas) = insert_unused(&d, &faithful, spec, cfg.target, seed)?;
            let mut lemmas = lemmas.into_iter();
            let first = lemmas
                .next()
                .ok_or("FLAW-0007 unused inserts at least one lemma")?;
            (plan, Some(first), lemmas.collect(), Vec::new())
        }
        Some(spec) if spec.class == "FLAW-0013" && version >= GrammarVersion::V0_10_0 => {
            let (plan, paragraphs) = pad(
                version,
                &d,
                &faithful,
                spec,
                cfg.padding_ratio,
                cfg.target,
                seed,
            )?;
            (plan, None, Vec::new(), paragraphs)
        }
        Some(spec) => {
            return Err(format!(
                "{} is not realized on {INEQ_CHAIN} by s2_grammar {}",
                spec.class,
                version.as_str()
            ));
        }
    };
    let informal = cfg
        .target
        .informal()
        .then(|| render_informal(&plan))
        .transpose()?;
    let formal = cfg
        .target
        .formal()
        .then(|| render_formal(&plan))
        .transpose()?;
    Ok(Prepared {
        producer: Producer::Grammar(version),
        config: config.clone(),
        config_hash,
        seed,
        target: cfg.target,
        plan,
        informal,
        formal,
        injection,
        further,
        padding,
        composite: None,
        false_theorem: None,
    })
}

// ---- FLAW-0001 ---------------------------------------------------------------------------------

/// The candidate targets of a perturbation kind in a site's terms, in position order (the module
/// docs; `ring_chain`'s operations, ADR-0011 D5): every term for `sign`; every non-constant term
/// for `coefficient`; the constant term, or the addition of one, for `constant`; every (monomial,
/// variable) with a positive exponent whose raised monomial is not another term's, for `exponent`.
pub fn targets(kind: &str, terms: &[ITerm]) -> Vec<Perturbation> {
    let mut out = Vec::new();
    match kind {
        "sign" => out.extend((0..terms.len()).map(Perturbation::Sign)),
        "coefficient" => out.extend(
            terms
                .iter()
                .enumerate()
                .filter(|(_, t)| !t.is_constant())
                .map(|(p, _)| Perturbation::Coefficient(p)),
        ),
        "constant" => match terms.iter().position(|t| t.is_constant()) {
            Some(p) => out.push(Perturbation::Constant(p)),
            None => out.push(Perturbation::ConstantAdd),
        },
        "exponent" => {
            for (p, t) in terms.iter().enumerate() {
                let Base::Mono(i, j) = t.base else {
                    continue;
                };
                for var in 0..2u8 {
                    let (has, raised) = if var == 0 {
                        (i >= 1, Base::Mono(i + 1, j))
                    } else {
                        (j >= 1, Base::Mono(i, j + 1))
                    };
                    if has && !terms.iter().any(|u| u.base == raised) {
                        out.push(Perturbation::Exponent(p, var));
                    }
                }
            }
        }
        _ => {}
    }
    out
}

/// Apply a target in place: the perturbed terms, and the term replaced (none for an added
/// constant) and inserted, as signed `syndeom-lean/1` text.
pub fn apply(target: Perturbation, terms: &[ITerm]) -> (Vec<ITerm>, Option<String>, String) {
    let mut out = terms.to_vec();
    match target {
        Perturbation::Sign(p) => {
            let before = out[p];
            out[p].c = -out[p].c;
            let after = out[p];
            (out, Some(signed_lean(before)), signed_lean(after))
        }
        Perturbation::Coefficient(p) | Perturbation::Constant(p) => {
            let before = out[p];
            out[p].c += before.c.signum();
            let after = out[p];
            (out, Some(signed_lean(before)), signed_lean(after))
        }
        Perturbation::ConstantAdd => {
            let added = ITerm::mono(1, 0, 0);
            out.push(added);
            (out, None, signed_lean(added))
        }
        Perturbation::Exponent(p, var) => {
            let before = out[p];
            if let Base::Mono(i, j) = before.base {
                out[p].base = if var == 0 {
                    Base::Mono(i + 1, j)
                } else {
                    Base::Mono(i, j + 1)
                };
            }
            let after = out[p];
            (out, Some(signed_lean(before)), signed_lean(after))
        }
    }
}

/// A point of the witness grid at which a step's left side exceeds its right side, with the two
/// values; every number an exact fraction in lowest terms (`"1/2"`, `"-1"`, `"3/4"`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Witness {
    pub x: String,
    pub y: String,
    pub left: String,
    pub right: String,
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// `num / den` in lowest terms, `den > 0`: `"n"` or `"n/d"`.
pub fn fraction(num: i128, den: i128) -> String {
    let g = gcd(num.unsigned_abs(), den.unsigned_abs()).max(1);
    let (n, d) = (num / g as i128, den / g as i128);
    let (n, d) = if d < 0 { (-n, -d) } else { (n, d) };
    if d == 1 {
        n.to_string()
    } else {
        format!("{n}/{d}")
    }
}

fn degree(e: &[ITerm]) -> u32 {
    e.iter().map(|t| t.base.degree()).max().unwrap_or(0)
}

/// `2^d · e(x2 / 2, y2 / 2)`, exactly, for `d` at least the largest degree in `e` and at least 1.
fn scaled(e: &[ITerm], x2: i64, y2: i64, d: u32) -> i128 {
    e.iter()
        .map(|t| {
            let c = i128::from(t.c);
            match t.base {
                Base::Mono(i, j) => {
                    c * i128::from(x2).pow(i) * i128::from(y2).pow(j) * (1i128 << (d - i - j))
                }
                Base::Abs(f) => c * i128::from(f.doubled(x2, y2)) * (1i128 << (d - 1)),
            }
        })
        .sum()
}

/// The witness grid's points `(X, Y)` (`x = X / 2`, `y = Y / 2`), in search order.
pub fn grid() -> Vec<(i64, i64)> {
    let b = WITNESS_HALF_BOUND;
    let mut pts: Vec<(i64, i64)> = (-b..=b)
        .flat_map(|x| (-b..=b).map(move |y| (x, y)))
        .collect();
    pts.sort_by_key(|&(x, y)| (x.abs() + y.abs(), x, y));
    pts
}

/// The first grid point at which `left` exceeds `right` — so the inequality `left ≤ right` is
/// false there — or `None` when there is none on the grid.
pub fn witness(left: &[ITerm], right: &[ITerm]) -> Option<Witness> {
    witness_where(left, right, &[])
}

/// [`witness`] among the grid points at which every one of `assumptions` holds (0.9.0): under
/// assumptions an inequality is false only where they hold and it fails.
pub fn witness_where(
    left: &[ITerm],
    right: &[ITerm],
    assumptions: &[Assumption],
) -> Option<Witness> {
    let d = degree(left).max(degree(right)).max(1);
    grid()
        .into_iter()
        .filter(|&(x2, y2)| assumptions.iter().all(|a| a.holds(x2, y2)))
        .find_map(|(x2, y2)| {
            let (l, r) = (scaled(left, x2, y2, d), scaled(right, x2, y2, d));
            (l > r).then(|| Witness {
                x: fraction(i128::from(x2), 2),
                y: fraction(i128::from(y2), 2),
                left: fraction(l, 1i128 << d),
                right: fraction(r, 1i128 << d),
            })
        })
}

/// An admitted perturbation at a site: the target, the perturbed terms in place, the term replaced
/// and inserted, and the witness that the perturbed step is false.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub target: Perturbation,
    pub terms: Vec<ITerm>,
    pub replaced: Option<String>,
    pub inserted: String,
    pub witness: Witness,
}

/// The admitted targets of `kind` at chain step `c`: those whose perturbed step `e_{c-1} ≤ e_c'`
/// is false at a grid point where the instance's assumptions hold (0.9.0; a 0.8.0 instance has
/// none), and whose perturbed expression occurs exactly once in the site's text (so that the
/// informal record's span is unique), in position order.
pub fn site_candidates(kind: &str, d: &Derivation, c: usize) -> Vec<Candidate> {
    let left = &d.e[c - 1];
    let atom = atom(d.atoms[c - 1]);
    let assumptions = d.assumptions();
    targets(kind, &d.e[c])
        .into_iter()
        .filter_map(|target| {
            let (terms, replaced, inserted) = apply(target, &d.e[c]);
            let witness = witness_where(left, &terms, &assumptions)?;
            unique_span(&chain_text(atom, left, &terms), &latex(&terms))?;
            Some(Candidate {
                target,
                terms,
                replaced,
                inserted,
                witness,
            })
        })
        .collect()
}

/// The injector for FLAW-0001 on `ineq_chain` (ADR-0011 D5; the module docs): the site and the
/// target drawn on `injector/FLAW-0001/1` (the site only when the spec says `auto`) among the
/// admitted ones; the site's term perturbed in place; `propagated` adding every later step's
/// increment to the perturbed expression, `local` changing the site alone. The record's dials
/// carry the perturbation, the site (a plan step index), the term replaced and inserted
/// (`monomial`, as on `ring_chain`), the witness, the site's text or fragment replaced and
/// inserted, and every original text or fragment the variant changed.
fn inject(
    d: &Derivation,
    faithful: &Plan,
    spec: &FlawSpec,
    target: Target,
    seed: u64,
) -> Result<(Plan, Injection), String> {
    check_spec(spec, target)?;
    let propagated = match spec.sub_variant.as_deref() {
        Some("propagated") => true,
        Some("local") => false,
        _ => return Err("FLAW-0001's sub_variant is \"propagated\" or \"local\"".into()),
    };
    let sub = spec.sub_variant.as_deref().unwrap_or_default();
    let expected = if propagated {
        Severity::Fatal
    } else {
        Severity::Repairable
    };
    if spec.severity != expected {
        return Err(format!(
            "FLAW-0001 {sub} is {expected:?} (ADR-0011 D5), not {:?}",
            spec.severity
        ));
    }
    exact_keys(&spec.dials, &["perturbation"], "FLAW-0001's dials")?;
    let kind = spec.dials["perturbation"]
        .as_str()
        .filter(|k| PERTURBATIONS.contains(k))
        .ok_or(format!(
            "FLAW-0001's perturbation is one of {PERTURBATIONS:?}"
        ))?;
    let n = d.n();
    // the chain steps follow the lemma steps and, from 0.9.0, the derivation steps
    let off = d.plan_index(0);
    let last = if propagated { "" } else { ", not the last" };
    let steps: Vec<usize> = (1..=n)
        .filter(|&c| d.lemma_of(c).is_none() && (propagated || c < n))
        .collect();
    if steps.is_empty() {
        return Err(format!(
            "no eligible site for FLAW-0001 {sub}: it needs a linarith-closed chain step{}",
            if propagated { "" } else { " before the last" }
        ));
    }
    let admits = |c: usize| !site_candidates(kind, d, c).is_empty();
    let mut stream = Stream::new(seed, "injector/FLAW-0001/1");
    let c = match spec.site {
        None => {
            let eligible: Vec<usize> = steps.iter().copied().filter(|&c| admits(c)).collect();
            if eligible.is_empty() {
                return Err(format!(
                    "no eligible {kind} perturbation for FLAW-0001 {sub}: at every linarith-closed chain step{last} each candidate leaves the step's inequality true"
                ));
            }
            eligible[stream.below(eligible.len() as u64) as usize]
        }
        Some(k) => {
            let c = (k as usize).saturating_sub(off);
            if !steps.contains(&c) {
                return Err(format!(
                    "site {k} is not an eligible step: FLAW-0001 {sub} sits at a linarith-closed chain step (plan steps {} to {}{last})",
                    off + 1,
                    off + n
                ));
            }
            if !admits(c) {
                return Err(format!(
                    "no eligible {kind} perturbation at step {k}: each candidate leaves the step's inequality true"
                ));
            }
            c
        }
    };
    let candidates = site_candidates(kind, d, c);
    let chosen = &candidates[stream.below(candidates.len() as u64) as usize];

    // The flawed derivation: the site's term perturbed in place; under `propagated`, every later
    // step's increment added to the perturbed expression.
    let mut flawed = d.clone();
    flawed.e[c] = chosen.terms.clone();
    if propagated {
        for k in c + 1..=n {
            flawed.e[k] = add(&flawed.e[k - 1], atom(d.atoms[k - 1]).increment);
        }
    }
    let plan = if propagated {
        // step 0 is untouched (D5): the claim of record stays the faithful one, so the chain ends
        // away from it
        let mut plan = plan_of(&flawed, faithful.truth.clone());
        plan.claim = faithful.claim.clone();
        plan.statement = faithful.statement.clone();
        plan
    } else {
        let mut plan = faithful.clone();
        plan.steps[off + c - 1] = chain_step(&flawed, c);
        plan
    };
    let site = off + c;
    let site_step = &plan.steps[site - 1];
    let faithful_site = &faithful.steps[site - 1];
    let inserted = latex(&flawed.e[c]);
    if unique_span(&site_step.text, &inserted).is_none() {
        return Err("the perturbed expression occurs exactly once in the site step".into());
    }
    let mut original_steps = Map::new();
    let mut original_fragments = Map::new();
    for (k, (f, s)) in faithful.steps.iter().zip(&plan.steps).enumerate() {
        let key = (k + 1).to_string();
        if s.text != f.text {
            original_steps.insert(key.clone(), json!(f.text));
        }
        if s.fragment != f.fragment || s.lemma != f.lemma {
            let lines = match &f.lemma {
                Some(_) => lemma_lines(f)?,
                None => f.fragment.clone(),
            };
            original_fragments.insert(key, json!(lines));
        }
    }
    let w = &chosen.witness;
    let with = |extra: Vec<(&str, Value)>| {
        let mut dials = spec.dials.clone();
        dials.insert("site".into(), json!(site));
        dials.insert(
            "monomial".into(),
            json!({"replaced": chosen.replaced, "inserted": chosen.inserted}),
        );
        dials.insert(
            "witness".into(),
            json!({"x": w.x, "y": w.y, "left": w.left, "right": w.right}),
        );
        for (k, v) in extra {
            dials.insert(k.into(), v);
        }
        Value::Object(dials)
    };
    let informal_dials = with(vec![
        ("inserted", json!(inserted)),
        ("replaced", json!(latex(&d.e[c]))),
        ("original_steps", Value::Object(original_steps)),
    ]);
    let formal_dials = with(vec![
        ("inserted", json!(site_step.fragment)),
        ("replaced", json!(faithful_site.fragment)),
        ("original_fragments", Value::Object(original_fragments)),
    ]);
    let injection = Injection {
        instance: 1,
        class: "FLAW-0001".to_string(),
        sub_variant: spec.sub_variant.clone(),
        severity: spec.severity,
        lean_catchable: LeanCatchable::YesKernel,
        site,
        informal_inserted: inserted,
        informal_dials,
        formal_inserted: site_step.fragment.clone(),
        formal_dials,
    };
    Ok((plan, injection))
}

/// The plan step index (1-based) of chain step `c` in an instance with `m` lemmas and no
/// derivation step (every 0.8.0 instance); [`Derivation::plan_index`] counts those too.
pub fn plan_index(m: usize, c: usize) -> usize {
    m + c
}

// ---- FLAW-0005 `unshown` (0.9.0) ----------------------------------------------------------------

/// The label of the stream that draws the hypothesis FLAW-0005 `unshown` leaves unshown (D4).
pub const UNSHOWN_LABEL: &str = "injector/FLAW-0005/1";

/// The sites FLAW-0005 `unshown` may take in an instance: for each derived hypothesis the chain
/// applies, in order of first application, the plan step index of that first application in the
/// control. A spec's explicit `site` names one of these.
pub fn unshown_sites(d: &Derivation) -> Vec<usize> {
    d.hypotheses()
        .iter()
        .filter_map(|&h| d.applications(h).first().map(|&c| d.plan_index(c)))
        .collect()
}

/// The injector for FLAW-0005 `unshown` on `ineq_chain` (ADR-0011 D5; the module docs): one
/// derived hypothesis, drawn on `injector/FLAW-0005/1` among those the chain applies (or named by
/// the spec's site, the first step that applies it), loses the step that derives it — the
/// informal step and its `have` line — and nothing else changes. The record sits at the first
/// application, whose plan index is one less than in the control. Its dials carry the mode, the
/// site, the named theorem and the hypothesis (`theorem`, `hypothesis`, D5), the site and every
/// application as the control numbers them, the removed step's index and its text or `have` line
/// (`replaced`, `original_steps` / `original_fragments`; nothing is inserted), and the
/// application as it stands.
fn inject_unshown(
    d: &Derivation,
    faithful: &Plan,
    spec: &FlawSpec,
    target: Target,
    seed: u64,
) -> Result<(Plan, Injection), String> {
    check_spec(spec, target)?;
    if spec.sub_variant.is_some() {
        return Err("FLAW-0005 has no sub_variant: its mode is a dial (ADR-0011 D5)".into());
    }
    exact_keys(&spec.dials, &["mode"], "FLAW-0005's dials")?;
    match spec.dials["mode"].as_str() {
        Some("unshown") => {}
        Some("violated") => {
            return Err(format!(
                "FLAW-0005 violated needs a hand-authored violating object and is s2_template-only (ADR-0011 D6); {INEQ_CHAIN} realizes unshown"
            ));
        }
        _ => return Err("FLAW-0005's mode is \"unshown\" or \"violated\"".into()),
    }
    if spec.severity != Severity::Gap {
        return Err(format!(
            "FLAW-0005 unshown is Gap (ADR-0011 D5: the hypothesis is true but unshown), not {:?}",
            spec.severity
        ));
    }
    let hyps = d.hypotheses();
    let sites = unshown_sites(d);
    if hyps.is_empty() || sites.len() != hyps.len() {
        return Err(
            "no eligible site for FLAW-0005 unshown: no chain step of this instance applies a theorem to a derived hypothesis"
                .into(),
        );
    }
    let pos = match spec.site {
        None => Stream::new(seed, UNSHOWN_LABEL).below(hyps.len() as u64) as usize,
        Some(k) => sites.iter().position(|&s| s as u64 == k).ok_or(format!(
            "site {k} is not an eligible step: FLAW-0005 unshown sits at the first chain step that applies a theorem to a derived hypothesis (plan steps {sites:?})"
        ))?,
    };
    let h = hyps[pos];
    let hyp = HYPOTHESES
        .get(h)
        .ok_or("a derived hypothesis is in the table")?;
    let control_site = sites[pos];
    let chain_steps = d.applications(h);
    let theorem = chain_steps
        .first()
        .and_then(|&c| hypothesis_atom(d.atoms[c - 1]))
        .map(|a| a.theorem)
        .ok_or("the site applies a hypothesis atom")?;
    let applications: Vec<usize> = chain_steps.iter().map(|&c| d.plan_index(c)).collect();

    // The derivation steps follow the lemma steps, in order of first application.
    let removed = d.sites.len() + pos + 1;
    let removed_step = faithful
        .steps
        .get(removed - 1)
        .filter(|s| **s == hypothesis_step(hyp))
        .ok_or("the removed step is the hypothesis's derivation step")?
        .clone();
    let mut plan = faithful.clone();
    plan.steps.remove(removed - 1);
    let site = control_site - 1;
    let site_step = plan
        .steps
        .get(site - 1)
        .ok_or("the application is a plan step")?;
    let hypothesis_text = format!("${}$", hyp.latex);
    if plan.steps.iter().any(|s| s.text.contains(&hypothesis_text)) {
        return Err("the hypothesis is stated nowhere once its derivation is removed".into());
    }

    let key = removed.to_string();
    let with = |extra: Vec<(&str, Value)>| {
        let mut dials = spec.dials.clone();
        dials.insert("site".into(), json!(site));
        dials.insert("theorem".into(), json!(theorem));
        dials.insert("hypothesis".into(), json!(hyp.lean));
        dials.insert("control_site".into(), json!(control_site));
        dials.insert("applications".into(), json!(applications));
        dials.insert("removed_step".into(), json!(removed));
        dials.insert("inserted".into(), Value::Null);
        for (k, v) in extra {
            dials.insert(k.into(), v);
        }
        Value::Object(dials)
    };
    let mut original_steps = Map::new();
    original_steps.insert(key.clone(), json!(removed_step.text));
    let mut original_fragments = Map::new();
    original_fragments.insert(key, json!(removed_step.fragment));
    let informal_dials = with(vec![
        ("hypothesis_text", json!(hypothesis_text)),
        ("application", json!(site_step.text)),
        ("replaced", json!(removed_step.text)),
        ("original_steps", Value::Object(original_steps)),
    ]);
    let formal_dials = with(vec![
        ("application", json!(site_step.fragment)),
        ("replaced", json!(removed_step.fragment)),
        ("original_fragments", Value::Object(original_fragments)),
    ]);
    let injection = Injection {
        instance: 1,
        class: "FLAW-0005".to_string(),
        sub_variant: None,
        severity: spec.severity,
        lean_catchable: LeanCatchable::YesKernel,
        site,
        // nothing is inserted: the informal record is an omission point (ADR-0001 D3)
        informal_inserted: String::new(),
        informal_dials,
        formal_inserted: site_step.fragment.clone(),
        formal_dials,
    };
    Ok((plan, injection))
}

// ---- FLAW-0007 `unused` and FLAW-0013 (0.10.0) -------------------------------------------------

/// An atom instance (0.10.0; the module docs): the hypothesis-free atom `ATOMS[atom]` added to
/// the left side of chain step `step` (1-based), the inequality `e_{step-1} ≤ e_{step-1} +
/// increment`. It holds for all real `x` and `y`, whatever the instance assumes, because every
/// atom of [`ATOMS`] does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtomInstance {
    pub step: usize,
    pub atom: usize,
}

/// The two sides of an atom instance, and its atom. An instance that names no chain step of the
/// derivation, or no atom of [`ATOMS`], is refused.
pub fn instance_sides(
    d: &Derivation,
    i: AtomInstance,
) -> Result<(Expr, Expr, &'static Atom), String> {
    let atom = ATOMS
        .get(i.atom)
        .ok_or("an atom instance's atom is one of the hypothesis-free atoms")?;
    let left = i
        .step
        .checked_sub(1)
        .filter(|_| i.step <= d.n())
        .and_then(|k| d.e.get(k))
        .ok_or("an atom instance starts from the left side of a chain step")?;
    Ok((left.clone(), add(left, atom.increment), atom))
}

/// Whether `base` carries every absolute value `atom` consumes. A faithful chain expression never
/// has a negative absolute-value term (each one a step consumes is in `e_0`), so an atom is added
/// only where this holds.
fn carries_abs_source(base: &[ITerm], atom: &Atom) -> bool {
    atom.source.iter().all(|s| match s.base {
        Base::Abs(_) => base.iter().any(|t| t.base == s.base && t.c >= s.c),
        Base::Mono(..) => true,
    })
}

/// The atom instances the chain does not use (0.10.0), by step and then in table order: at each
/// chain step, every atom of [`ATOMS`] whose increment is not the one the chain adds there and
/// whose absolute-value source the step's left side carries. The expressions `e_0..e_n` are
/// pairwise distinct, so such an inequality is no step of the chain. This is the material of an
/// unused lemma and of an `unused-lemma` paragraph.
pub fn unused_instances(d: &Derivation) -> Vec<AtomInstance> {
    let mut out = Vec::new();
    // step k + 1 adds `atoms[k]` to `e[k]`
    for (k, (&own, left)) in d.atoms.iter().zip(&d.e).enumerate() {
        let own = atom(own).increment;
        for (at, a) in ATOMS.iter().enumerate() {
            if a.increment != own && carries_abs_source(left, a) {
                out.push(AtomInstance {
                    step: k + 1,
                    atom: at,
                });
            }
        }
    }
    out
}

/// The atom instances the chain uses that are closed statements (0.10.0), in chain order: each
/// chain step whose own atom is hypothesis-free, lemma-cited or not. This is the material of a
/// `re-derivation` paragraph: the step's inequality stated and proved once more.
pub fn used_instances(d: &Derivation) -> Vec<AtomInstance> {
    d.atoms
        .iter()
        .enumerate()
        .filter(|&(_, &at)| at < ATOMS.len())
        .map(|(k, &at)| AtomInstance {
            step: k + 1,
            atom: at,
        })
        .collect()
}

/// Whether two instances state one inequality: the same step and the same increment. A square and
/// the AM–GM atom of the same pair do (`(x - y)^2 ≥ 0` and `2xy ≤ x^2 + y^2`).
fn same_inequality(a: AtomInstance, b: AtomInstance) -> bool {
    a.step == b.step
        && ATOMS.get(a.atom).map(|x| x.increment) == ATOMS.get(b.atom).map(|x| x.increment)
}

/// How many distinct inequalities a pool states. The pool lists its instances by step, as
/// [`unused_instances`] and [`used_instances`] do.
pub fn inequalities(pool: &[AtomInstance]) -> usize {
    pool.iter()
        .enumerate()
        .filter(|&(k, &i)| {
            !pool[..k]
                .iter()
                .rev()
                .take_while(|p| p.step == i.step)
                .any(|&p| same_inequality(p, i))
        })
        .count()
}

/// One instance drawn from `pool` without replacement: one draw below the pool's length, and
/// every instance that states the drawn inequality leaves the pool with it, so no two lemmas or
/// paragraphs of an artifact state one inequality. `None` when the pool is empty.
fn draw_instance(stream: &mut Stream, pool: &mut Vec<AtomInstance>) -> Option<AtomInstance> {
    if pool.is_empty() {
        return None;
    }
    let pick = pool.remove(stream.below(pool.len() as u64) as usize);
    pool.retain(|&p| !same_inequality(p, pick));
    Some(pick)
}

fn unused_name(i: usize) -> String {
    format!("{MAIN_DECLARATION}_unused_{i}")
}

fn pad_name(i: usize) -> String {
    format!("{MAIN_DECLARATION}_pad_{i}")
}

/// FLAW-0007 `unused` on `ineq_chain` (ADR-0011 D5; 0.10.0; the module docs): `count` lemma steps,
/// each stating an atom instance the chain does not use, drawn without replacement on
/// `injector/FLAW-0007/1`, inserted after the cited lemmas in document order and numbered after
/// them, and cited by nothing. No faithful step changes and no cited lemma is renumbered. Each
/// lemma is its own instance, cosmetic and `YES-TOOLING`, with a record in each file the artifact
/// has: the informal record spans the whole step, the formal one is the declaration at its first
/// line (check T, as on `ring_chain`). The dials carry the spec's dials, the site, the atom's id,
/// the chain step whose left side the lemma starts from (`chain_step`, numbered in the chain;
/// `base_step`, its plan index in this artifact), the inserted text or lines, and no original.
fn insert_unused(
    d: &Derivation,
    faithful: &Plan,
    spec: &FlawSpec,
    target: Target,
    seed: u64,
) -> Result<(Plan, Vec<Injection>), String> {
    check_spec(spec, target)?;
    match spec.sub_variant.as_deref() {
        Some("unused") => {}
        Some("vacuous") => {
            return Err(
                "FLAW-0007 vacuous needs hand-authored unsatisfiable hypotheses and is s2_template-only (ADR-0011 D6)"
                    .into(),
            );
        }
        _ => return Err("FLAW-0007's sub_variant is \"unused\" in s2_grammar".into()),
    }
    if spec.severity != Severity::Cosmetic {
        return Err("FLAW-0007 unused is cosmetic (ADR-0011 D5)".into());
    }
    if spec.site.is_some() {
        return Err(
            "FLAW-0007 unused's lemmas follow the cited lemmas, so its site is \"auto\"".into(),
        );
    }
    exact_keys(
        &spec.dials,
        &["count", "length_steps"],
        "FLAW-0007 unused's dials",
    )?;
    let count = spec.dials["count"]
        .as_u64()
        .filter(|c| (UNUSED_COUNT_RANGE.0..=UNUSED_COUNT_RANGE.1).contains(c))
        .ok_or(format!(
            "FLAW-0007 unused's count is {} to {} on {INEQ_CHAIN}",
            UNUSED_COUNT_RANGE.0, UNUSED_COUNT_RANGE.1
        ))? as usize;
    if spec.dials["length_steps"].as_u64() != Some(UNUSED_LENGTH_STEPS) {
        return Err(format!(
            "FLAW-0007 unused's length_steps is {UNUSED_LENGTH_STEPS} in s2_grammar: each unused lemma is one inequality"
        ));
    }
    let mut pool = unused_instances(d);
    let available = inequalities(&pool);
    if count > available {
        return Err(format!(
            "FLAW-0007 unused's count is at most {available} on this instance: its chain leaves that many inequalities unused"
        ));
    }
    let m = d.sites.len();
    // the chain follows the cited lemmas, the unused lemmas and the derivation steps
    let chain_offset = m + count + d.hypotheses().len();
    let mut stream = Stream::new(seed, UNUSED_LABEL);
    let mut plan = faithful.clone();
    let mut out = Vec::new();
    for i in 1..=count {
        let inst = draw_instance(&mut stream, &mut pool)
            .ok_or("an inequality the chain does not use remains to be drawn")?;
        let (a, b, atom) = instance_sides(d, inst)?;
        let site = m + i;
        let step = stated_lemma(site, unused_name(i), &a, &b, atom);
        let lines = lemma_lines(&step)?;
        plan.steps.insert(site - 1, step.clone());
        let with = |extra: Vec<(&str, Value)>| {
            let mut dials = spec.dials.clone();
            dials.insert("site".into(), json!(site));
            dials.insert("atom".into(), json!(atom.id));
            dials.insert("chain_step".into(), json!(inst.step));
            dials.insert("base_step".into(), json!(chain_offset + inst.step));
            for (k, v) in extra {
                dials.insert(k.into(), v);
            }
            Value::Object(dials)
        };
        out.push(Injection {
            instance: i as u64,
            class: "FLAW-0007".to_string(),
            sub_variant: Some("unused".to_string()),
            severity: Severity::Cosmetic,
            lean_catchable: LeanCatchable::YesTooling,
            site,
            informal_inserted: step.text.clone(),
            informal_dials: with(vec![
                ("inserted", json!(step.text)),
                ("replaced", Value::Null),
                ("original_steps", json!({})),
            ]),
            formal_inserted: lines.clone(),
            formal_dials: with(vec![
                ("inserted", json!(lines)),
                ("replaced", Value::Null),
                ("original_fragments", json!({})),
                ("declaration", json!(unused_name(i))),
            ]),
        });
    }
    Ok((plan, out))
}

/// FLAW-0013 on `ineq_chain` (ADR-0011 D2 `pad`, D5; 0.10.0; the module docs): `count` whole
/// paragraphs of true irrelevant material, each with its matching unused declaration `…_pad_<i>`,
/// drawn on the stream `padding`. Per paragraph: a kind among the spec's kinds that still have
/// material in this instance, in the spec's order (`re-derivation`: a chain step whose atom is
/// hypothesis-free, stated again; `unused-lemma`: an atom instance the chain does not use); then
/// an instance of that kind, without replacement; then, under `drawn`, a position before a step of
/// the plan as it then stands (`before`: every paragraph before the first step, in drawn order).
/// One record per paragraph in each file, each paragraph its own instance. The config's
/// `padding_ratio` is recorded as the `ratio` dial and compared only after rendering (D4, D8). The
/// record carries the atom's id and the chain step (`chain_step`, numbered in the chain;
/// `base_step`, its plan index in this artifact) where a seed's material would carry `paragraph`.
fn pad(
    version: GrammarVersion,
    d: &Derivation,
    faithful: &Plan,
    spec: &FlawSpec,
    ratio: f64,
    target: Target,
    seed: u64,
) -> Result<(Plan, Vec<PaddingInsertion>), String> {
    check_spec(spec, target)?;
    if spec.sub_variant.is_some() {
        return Err("FLAW-0013 has no sub-variant".into());
    }
    if spec.site.is_some() {
        return Err(
            "FLAW-0013's positions are drawn from the padding stream, so its site is \"auto\""
                .into(),
        );
    }
    exact_keys(
        &spec.dials,
        &["kinds", "count", "placement"],
        "FLAW-0013's dials",
    )?;
    let kinds: Vec<PaddingKind> = spec.dials["kinds"]
        .as_array()
        .ok_or("FLAW-0013's kinds is an array")?
        .iter()
        .map(|k| serde_json::from_value(k.clone()).map_err(|_| format!("unknown padding kind {k}")))
        .collect::<Result<_, _>>()?;
    if kinds.is_empty() {
        return Err("FLAW-0013's kinds names at least one kind".into());
    }
    if kinds
        .iter()
        .enumerate()
        .any(|(k, kind)| kinds[..k].contains(kind))
    {
        return Err("FLAW-0013's kinds names each kind once".into());
    }
    if let Some(k) = kinds.iter().find(|k| !PADDING_KINDS.contains(k)) {
        return Err(format!(
            "s2_grammar {} carries no {} padding material on {INEQ_CHAIN}: a generated paragraph is a re-derivation or an unused-lemma",
            version.as_str(),
            k.as_str()
        ));
    }
    let count = spec.dials["count"]
        .as_u64()
        .filter(|c| (PADDING_COUNT_RANGE.0..=PADDING_COUNT_RANGE.1).contains(c))
        .ok_or(format!(
            "FLAW-0013's count is {} to {} in s2_grammar",
            PADDING_COUNT_RANGE.0, PADDING_COUNT_RANGE.1
        ))?;
    let before = match spec.dials["placement"].as_str() {
        Some("before") => true,
        Some("drawn") => false,
        _ => return Err("FLAW-0013's placement is \"before\" or \"drawn\"".into()),
    };
    let mut pools: Vec<(PaddingKind, Vec<AtomInstance>)> = kinds
        .iter()
        .map(|&kind| {
            let pool = match kind {
                PaddingKind::ReDerivation => used_instances(d),
                _ => unused_instances(d),
            };
            (kind, pool)
        })
        .collect();
    let available: usize = pools.iter().map(|(_, pool)| inequalities(pool)).sum();
    if count as usize > available {
        return Err(format!(
            "FLAW-0013's count is at most {available} on this instance: it has material for that many paragraphs of the kinds named"
        ));
    }
    /// Which inserted paragraph a step of the padded plan is, if it is one.
    struct Marker {
        instance: u64,
        kind: PaddingKind,
        chain_step: usize,
        atom: &'static str,
    }
    let mut stream = Stream::new(seed, PADDING_LABEL);
    let mut steps: Vec<(Step, Option<Marker>)> =
        faithful.steps.iter().cloned().map(|s| (s, None)).collect();
    for instance in 1..=count {
        let live: Vec<usize> = (0..pools.len())
            .filter(|&k| !pools[k].1.is_empty())
            .collect();
        if live.is_empty() {
            return Err("a padding kind with material remains to be drawn".into());
        }
        let which = live[stream.below(live.len() as u64) as usize];
        let kind = pools[which].0;
        let inst = draw_instance(&mut stream, &mut pools[which].1)
            .ok_or("a padding paragraph remains to be drawn")?;
        let (a, b, atom) = instance_sides(d, inst)?;
        let lead = match kind {
            PaddingKind::ReDerivation => "We check once more that for",
            _ => "Note the inequality: for",
        };
        let position = if before {
            (instance - 1) as usize
        } else {
            stream.below(steps.len() as u64) as usize
        };
        let step = Step {
            text: format!("{lead} {}", closed_text(&a, &b, atom)),
            fragment: closed_proof(atom),
            lemma: None,
            padding: Some(PaddingHeader {
                kind,
                name: pad_name(instance as usize),
                claim: closed_claim(&a, &b),
            }),
            premises: Vec::new(),
        };
        let marker = Marker {
            instance,
            kind,
            chain_step: inst.step,
            atom: atom.id,
        };
        steps.insert(position, (step, Some(marker)));
    }
    let mut plan = faithful.clone();
    plan.steps = steps.iter().map(|(s, _)| s.clone()).collect();
    // where each faithful step stands in the padded plan: the chain steps are the faithful
    // plan's last `n`
    let faithful_at: Vec<usize> = steps
        .iter()
        .enumerate()
        .filter(|(_, (_, marker))| marker.is_none())
        .map(|(k, _)| k + 1)
        .collect();
    let chain_first = faithful
        .steps
        .len()
        .checked_sub(d.n())
        .ok_or("the faithful plan holds the chain")?;
    let mut out: Vec<PaddingInsertion> = Vec::new();
    for (k, (step, marker)) in steps.iter().enumerate() {
        let Some(Marker {
            instance,
            kind,
            chain_step,
            atom,
        }) = marker
        else {
            continue;
        };
        let site = k + 1;
        let declaration = step
            .padding
            .as_ref()
            .map(|p| p.name.clone())
            .ok_or("a padding step carries its header")?;
        let base_step = faithful_at
            .get(chain_first + chain_step - 1)
            .ok_or("the chain step is a step of the padded plan")?;
        let with = |extra: Vec<(&str, Value)>| {
            let mut dials = spec.dials.clone();
            dials.insert("ratio".into(), json!(ratio));
            dials.insert("site".into(), json!(site));
            dials.insert("kind".into(), json!(kind.as_str()));
            dials.insert("atom".into(), json!(atom));
            dials.insert("chain_step".into(), json!(chain_step));
            dials.insert("base_step".into(), json!(base_step));
            for (key, v) in extra {
                dials.insert(key.into(), v);
            }
            Value::Object(dials)
        };
        out.push(PaddingInsertion {
            instance: *instance,
            kind: *kind,
            paragraph: *instance,
            site,
            text: step.text.clone(),
            declaration: declaration.clone(),
            informal_dials: with(vec![
                ("inserted", json!(step.text)),
                ("replaced", Value::Null),
            ]),
            formal_dials: with(vec![
                ("inserted", json!(padding_lines(step)?)),
                ("replaced", Value::Null),
                ("declaration", json!(declaration)),
            ]),
        });
    }
    out.sort_by_key(|i| i.instance);
    Ok((plan, out))
}

#[cfg(test)]
mod tests {
    //! The module's own version gates. `grammar::prepare_with` asks `realizes_on` first, so no
    //! config reaches them from outside the crate, and a mutation that opened one survived every
    //! integration test (packet 17). These tests call [`prepare`] directly.

    use serde_json::json;

    use super::*;
    use crate::grammar::parse_config;

    fn refusal(version: GrammarVersion, flaws: Value, ratio: f64) -> String {
        let config = json!({
            "grammar": INEQ_CHAIN,
            "length": {"n_steps": 8, "n_lemmas": 0},
            "target": "pair",
            "flaws": flaws,
            "padding_ratio": ratio,
        });
        let cfg = parse_config(&config).expect("a well-formed config");
        prepare(version, &cfg, &config, String::new(), 7).expect_err("the class is gated")
    }

    #[test]
    fn a_class_is_refused_under_every_version_before_the_one_that_adds_it() {
        let unshown = json!([{"class": "FLAW-0005", "sub_variant": null, "severity": "gap",
            "site": "auto", "dials": {"mode": "unshown"}}]);
        let unused = json!([{"class": "FLAW-0007", "sub_variant": "unused",
            "severity": "cosmetic", "site": "auto", "dials": {"count": 1, "length_steps": 1}}]);
        let padding = json!([{"class": "FLAW-0013", "sub_variant": null, "severity": "cosmetic",
            "site": "auto",
            "dials": {"kinds": ["re-derivation"], "count": 1, "placement": "drawn"}}]);
        assert_eq!(
            refusal(GrammarVersion::V0_8_0, unshown, 0.0),
            "FLAW-0005 is not realized on ineq_chain by s2_grammar 0.8.0"
        );
        for version in [GrammarVersion::V0_8_0, GrammarVersion::V0_9_0] {
            assert_eq!(
                refusal(version, unused.clone(), 0.0),
                format!(
                    "FLAW-0007 is not realized on ineq_chain by s2_grammar {}",
                    version.as_str()
                )
            );
            assert_eq!(
                refusal(version, padding.clone(), 0.3),
                format!(
                    "FLAW-0013 is not realized on ineq_chain by s2_grammar {}",
                    version.as_str()
                )
            );
        }
    }
}
