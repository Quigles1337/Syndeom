//! `s2_grammar` 0.9.0 (ADR-0011 D5, D6): the hypothesis atoms of `ineq_chain` and FLAW-0005
//! `unshown` — the atoms (a named theorem applied to a hypothesis derived from the statement's
//! assumptions), the derivation (the same labels, a hypothesis atom's step never a lemma), the
//! plan and its two renderings (the assumptions in the statement and the binders; one derivation
//! step per hypothesis before the chain, its `have` line before the `calc` block), the control's
//! ground truth and statistics (D7, D8), FLAW-0001 under assumptions (a witness where they hold),
//! FLAW-0005 `unshown` with its records and checks (D5), the refusals (D3, D6), determinism and
//! the dispatch (D9), and what 0.9.0 leaves unchanged. Lean is not run here: the observations are
//! the ones packet 16's probes showed (a control with `have` lines builds with the standard three
//! axioms; without a `have` line the first error is an unknown identifier at the first
//! application's `calc` line). Every preparation here runs under 0.9.0, whose derivation and bytes
//! 0.10.0 leaves unchanged (`tests/ineq_pad.rs`).

use serde_json::{Value, json};
use syndeom_generate::grammar::{self, GrammarVersion, PERTURBATIONS, control_reference};
use syndeom_generate::harness::Observation;
use syndeom_generate::ineq::{
    ATOMS, AbsForm, Assumption, Base, Derivation, Family, HYPOTHESES, HYPOTHESIS_ATOMS, INEQ_CHAIN,
    ITerm, MAIN_DECLARATION, UNSHOWN_LABEL, WITNESS_HALF_BOUND, add, apply, atom, atom_count,
    derive, derive_with, hypothesis_atom, latex, lean, lemma_label, site_candidates, step_label,
    targets, unshown_sites,
};
use syndeom_generate::rng::Stream;
use syndeom_generate::template::{Prepared, Producer, assemble};
use syndeom_generate::{prepare_any, prepare_for};
use syndeom_manifest::{
    LeanCatchable, Location, Manifest, ProofStatus, Severity, StatementMethod, Toolchain,
    parse_informal_md,
};

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const V: GrammarVersion = GrammarVersion::V0_9_0;

fn toolchain() -> Toolchain {
    Toolchain {
        lean: "leanprover/lean4:v4.34.1".into(),
        mathlib: "d13f23b723b8a846827a245b89c10fc7d3f11612".into(),
    }
}

fn config(n: u64, m: u64, target: &str, flaws: Value) -> Value {
    json!({
        "grammar": "ineq_chain",
        "length": {"n_steps": n, "n_lemmas": m},
        "target": target,
        "flaws": flaws,
        "padding_ratio": 0,
    })
}

fn unshown(site: Value) -> Value {
    json!([{
        "class": "FLAW-0005", "sub_variant": null, "severity": "gap", "site": site,
        "dials": {"mode": "unshown"}
    }])
}

fn flaw_0001(sub: &str, severity: &str, perturbation: &str) -> Value {
    json!([{
        "class": "FLAW-0001", "sub_variant": sub, "severity": severity, "site": "auto",
        "dials": {"perturbation": perturbation}
    }])
}

/// The observation packet 16's probes show: an injected instance fails first at the site's `calc`
/// line (check K); a control builds, and `#print axioms` lists the standard three.
fn predicted(p: &Prepared) -> Option<Observation> {
    let f = p.formal.as_ref()?;
    Some(match &p.injection {
        Some(inj) => Observation {
            exit_code: 1,
            first_error_line: f.fragment_lines[inj.site - 1].map(|r| r[0]),
            axioms: None,
            used_constants: None,
        },
        None => Observation {
            exit_code: 0,
            first_error_line: None,
            axioms: Some(vec![
                "propext".into(),
                "Classical.choice".into(),
                "Quot.sound".into(),
            ]),
            used_constants: None,
        },
    })
}

fn build(c: &Value, seed: u64) -> (Prepared, Manifest) {
    let p = grammar::prepare_with(V, c, seed).unwrap_or_else(|e| panic!("{c}: {e}"));
    let obs = predicted(&p);
    let tc = p.formal.as_ref().map(|_| toolchain());
    let m = assemble(&p, COMMIT, tc, obs.as_ref()).unwrap_or_else(|e| panic!("{c}: {e}"));
    (p, m)
}

fn verdict(m: &Manifest) -> Value {
    json!(m.fidelity.verdict)
}

/// `8 · e(x2 / 2, y2 / 2)`, exactly — written apart from the crate's own evaluation (every degree
/// here is at most 3).
fn eight(e: &[ITerm], x2: i128, y2: i128) -> i128 {
    e.iter()
        .map(|t| {
            let c = i128::from(t.c);
            match t.base {
                Base::Mono(i, j) => c * x2.pow(i) * y2.pow(j) * 2i128.pow(3 - i - j),
                Base::Abs(f) => {
                    let v = match f {
                        AbsForm::X => x2,
                        AbsForm::Y => y2,
                        AbsForm::XPlusY => x2 + y2,
                        AbsForm::XSubY => x2 - y2,
                    };
                    c * 4 * v.abs()
                }
            }
        })
        .sum()
}

/// Whether an assumption, read from its Lean text, holds at `(x2 / 2, y2 / 2)` — written apart
/// from the crate's `holds`.
fn holds(lean: &str, x2: i128, y2: i128) -> bool {
    match lean {
        "y ≤ x" => y2 <= x2,
        "0 ≤ x" => x2 >= 0,
        "0 ≤ y" => y2 >= 0,
        other => panic!("no assumption {other}"),
    }
}

/// Twice the quantity a derived hypothesis says is non-negative, read from its Lean text.
fn hypothesis_quantity(lean: &str, x2: i128, y2: i128) -> i128 {
    match lean {
        "0 ≤ x - y" => x2 - y2,
        "0 ≤ x + y" => x2 + y2,
        other => panic!("no hypothesis {other}"),
    }
}

fn half_grid() -> Vec<(i128, i128)> {
    let b = i128::from(WITNESS_HALF_BOUND);
    (-b..=b)
        .flat_map(|x| (-b..=b).map(move |y| (x, y)))
        .collect()
}

fn domain(d: &Derivation) -> Vec<(i128, i128)> {
    let assumptions = d.assumptions();
    half_grid()
        .into_iter()
        .filter(|&(x2, y2)| assumptions.iter().all(|a| holds(a.lean(), x2, y2)))
        .collect()
}

fn text_of(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// The first seeds at which a 0.9.0 instance of the given length applies a derived hypothesis.
fn seeds_with_sites(n: usize, m: usize, want: usize) -> Vec<u64> {
    (0..400u64)
        .filter(|&s| !derive_with(V, n, m, s).hypotheses().is_empty())
        .take(want)
        .collect()
}

#[test]
fn d6_a_hypothesis_atom_applies_a_named_theorem_to_a_derived_hypothesis() {
    assert_eq!(HYPOTHESIS_ATOMS.len(), 2);
    assert_eq!(HYPOTHESES.len(), 2);
    assert_eq!(atom_count(GrammarVersion::V0_8_0), 10);
    assert_eq!(atom_count(V), 12);
    assert!(syndeom_generate::ineq::SOURCE_0_9_0.contains("outside the S1 corpus"));
    // the binders' order is the enum's
    assert!(Assumption::YLeX < Assumption::XNonneg && Assumption::XNonneg < Assumption::YNonneg);
    for (i, h) in HYPOTHESIS_ATOMS.iter().enumerate() {
        let at = ATOMS.len() + i;
        assert_eq!(hypothesis_atom(at), Some(h));
        assert_eq!(atom(at), &h.atom);
        assert_eq!(h.atom.family, Family::AbsNonneg);
        assert_eq!(h.theorem, "abs_of_nonneg");
        let hyp = &HYPOTHESES[h.hypothesis];
        // the hint applies the theorem to the derived hypothesis by its `have` name
        assert_eq!(h.atom.hint, format!("{} {}", h.theorem, hyp.name));
        // the theorem turns the absolute value the left side carries into the quantity itself
        let [source] = h.atom.source else {
            panic!("one source term")
        };
        let Base::Abs(form) = source.base else {
            panic!("the source is an absolute value")
        };
        assert_eq!(source.c, 1);
        let quantity = form.text().trim_matches('|').to_string();
        assert_eq!(h.atom.fact, format!("{} = {quantity}", form.text()));
        assert_eq!(hyp.lean, format!("0 ≤ {quantity}"));
        assert_eq!(hyp.latex, format!("{quantity} \\ge 0"));
        assert!(!hyp.assumes.is_empty());
        // every assumption the proof term uses is one the hypothesis lists
        for a in hyp.assumes {
            assert!(hyp.proof.split(' ').any(|w| w == a.name()), "{}", a.name());
        }
        let mut inside = 0;
        let mut needed = false;
        for (x2, y2) in half_grid() {
            let assumed = hyp.assumes.iter().all(|a| holds(a.lean(), x2, y2));
            let q = hypothesis_quantity(hyp.lean, x2, y2);
            if assumed {
                inside += 1;
                // the derivation is sound: the hypothesis holds wherever its assumptions do
                assert!(q >= 0, "{} at ({x2}, {y2})", hyp.name);
                // and there the atom is an equality, so the step it closes is true
                assert_eq!(eight(h.atom.increment, x2, y2), 0, "{}", h.atom.id);
            }
            // the increment is the quantity minus its absolute value: negative exactly where
            // the hypothesis fails, so the theorem's hypothesis is needed
            assert_eq!(eight(h.atom.increment, x2, y2), 4 * (q - q.abs()));
            needed |= q < 0;
        }
        assert!(inside > 0 && needed, "{}", h.atom.id);
        // no constant: every constant of a chain stays positive (Al's rulings on PR 40)
        assert!(h.atom.increment.iter().all(|t| !t.is_constant()));
    }
    for (at, plain) in ATOMS.iter().enumerate() {
        assert_eq!(hypothesis_atom(at), None);
        assert_eq!(atom(at), plain);
    }
    assert_eq!(hypothesis_atom(ATOMS.len() + HYPOTHESIS_ATOMS.len()), None);
    // the crate's own `holds` agrees with the one written here
    for a in [Assumption::YLeX, Assumption::XNonneg, Assumption::YNonneg] {
        for (x2, y2) in half_grid() {
            assert_eq!(a.holds(x2 as i64, y2 as i64), holds(a.lean(), x2, y2));
        }
    }
}

#[test]
fn d6_the_derivation_keeps_its_labels_and_never_gives_a_lemma_a_hypothesis_atom() {
    let mut with_hypotheses = 0;
    for seed in 0..60u64 {
        for (n, m) in [(1usize, 0usize), (4, 0), (6, 2), (8, 8), (24, 2), (64, 0)] {
            let d = derive_with(V, n, m, seed);
            let old = derive(n, m, seed);
            assert_eq!(derive_with(GrammarVersion::V0_8_0, n, m, seed), old);
            // the lemma sites are 0.8.0's
            assert_eq!(d.sites, old.sites);
            if m >= 1 {
                let first = Stream::new(seed, &lemma_label(1)).below(n as u64) as usize + 1;
                assert!(d.sites.contains(&first));
            }
            for k in 1..=n {
                // one draw on the step's own label: below the ten atoms when a lemma states the
                // step, below the twelve otherwise
                let bound = if d.sites.contains(&k) { 10 } else { 12 };
                let drawn = Stream::new(seed, &step_label(k)).below(bound) as usize;
                assert_eq!(d.atoms[k - 1], drawn, "seed {seed} step {k}");
                if d.lemma_of(k).is_some() {
                    assert!(hypothesis_atom(d.atoms[k - 1]).is_none());
                }
            }
            let mut sources: Vec<ITerm> = Vec::new();
            for &at in &d.atoms {
                sources = add(&sources, atom(at).source);
            }
            assert_eq!(d.e[0], sources, "e_0 is the sum of the sources");
            let points = domain(&d);
            assert!(
                !points.is_empty(),
                "the assumptions are jointly satisfiable"
            );
            for k in 1..=n {
                assert_eq!(d.e[k], add(&d.e[k - 1], atom(d.atoms[k - 1]).increment));
                // every faithful step is true wherever the assumptions hold
                for &(x2, y2) in &points {
                    assert!(eight(&d.e[k - 1], x2, y2) <= eight(&d.e[k], x2, y2));
                }
            }
            for e in &d.e {
                assert!(e.iter().all(|t| !t.is_constant() || t.c > 0));
            }
            // the hypotheses, in order of first application, and where each is applied
            let hyps = d.hypotheses();
            let mut seen: Vec<usize> = Vec::new();
            for &at in &d.atoms {
                if let Some(h) = hypothesis_atom(at)
                    && !seen.contains(&h.hypothesis)
                {
                    seen.push(h.hypothesis);
                }
            }
            assert_eq!(hyps, seen);
            for &h in &hyps {
                let apps = d.applications(h);
                assert!(!apps.is_empty());
                for c in 1..=n {
                    let is = hypothesis_atom(d.atoms[c - 1]).is_some_and(|a| a.hypothesis == h);
                    assert_eq!(apps.contains(&c), is);
                }
            }
            assert_eq!(d.plan_index(1), m + hyps.len() + 1);
            assert_eq!(unshown_sites(&d).len(), hyps.len());
            if n == m {
                assert!(hyps.is_empty(), "every step a lemma: no hypothesis atom");
            }
            with_hypotheses += usize::from(!hyps.is_empty());
        }
    }
    assert!(with_hypotheses > 100, "{with_hypotheses}");
}

/// Both files of a control, written out from the derivation apart from the crate's plan.
fn expected(d: &Derivation) -> (String, String) {
    let n = d.n();
    let m = d.sites.len();
    let hyps = d.hypotheses();
    let assumptions = d.assumptions();
    let clause = match assumptions.len() {
        0 => String::new(),
        1 => format!(" with ${}$", assumptions[0].latex()),
        k => format!(
            " with {} and ${}$",
            assumptions[..k - 1]
                .iter()
                .map(|a| format!("${}$", a.latex()))
                .collect::<Vec<_>>()
                .join(", "),
            assumptions[k - 1].latex()
        ),
    };
    let mut md = format!(
        "# An inequality in two real variables\n\n**Theorem.** For all real numbers $x$ and $y${clause}, ${} \\le {}$.\n\n**Proof.**\n\n",
        latex(&d.e[0]),
        latex(&d.e[n])
    );
    let mut lean_file =
        String::from("import Mathlib.Basic.Real.Basic\nimport Mathlib.Tactic.Linarith\n\n");
    let mut k = 0;
    for (j, &s) in d.sites.iter().enumerate() {
        k += 1;
        let at = &ATOMS[d.atoms[s - 1]];
        let note = match at.family {
            Family::Square => format!(
                "it follows from ${}$, since squares are non-negative",
                at.fact
            ),
            Family::AmGm => format!(
                "it follows from the two-term AM-GM inequality ${}$",
                at.fact
            ),
            Family::Triangle => format!("it follows from the triangle inequality ${}$", at.fact),
            Family::AbsNonneg => panic!("a hypothesis atom's step is never a lemma"),
        };
        md.push_str(&format!(
            "**Step {k}.** Lemma {}. For all real numbers $x$ and $y$, ${} \\le {}$; {note}.\n\n",
            j + 1,
            latex(&d.e[s - 1]),
            latex(&d.e[s])
        ));
        lean_file.push_str(&format!(
            "theorem {MAIN_DECLARATION}_lemma_{} : ∀ x y : ℝ, {} ≤ {} := by\n  intro x y\n  linarith [{}]\n\n",
            j + 1,
            lean(&d.e[s - 1]),
            lean(&d.e[s]),
            at.hint
        ));
    }
    let binders: String = assumptions
        .iter()
        .map(|a| format!(" ({} : {})", a.name(), a.lean()))
        .collect();
    lean_file.push_str(&format!(
        "theorem {MAIN_DECLARATION} (x y : ℝ){binders} : {} ≤ {} := by\n",
        lean(&d.e[0]),
        lean(&d.e[n])
    ));
    for &h in &hyps {
        k += 1;
        let hyp = &HYPOTHESES[h];
        let since = match hyp.assumes {
            [a] => format!("${}$", a.latex()),
            [a, b] => format!("${}$ and ${}$", a.latex(), b.latex()),
            other => panic!("{other:?}"),
        };
        md.push_str(&format!(
            "**Step {k}.** Since {since}, ${}$.\n\n",
            hyp.latex
        ));
        lean_file.push_str(&format!(
            "  have {} : {} := {}\n",
            hyp.name, hyp.lean, hyp.proof
        ));
    }
    assert_eq!(k, m + hyps.len());
    for c in 1..=n {
        k += 1;
        let at = atom(d.atoms[c - 1]);
        let (a, b) = (&d.e[c - 1], &d.e[c]);
        let (text, proof) = match d.lemma_of(c) {
            Some(j) => (
                format!("By Lemma {j}, ${} \\le {}$.", latex(a), latex(b)),
                format!("{MAIN_DECLARATION}_lemma_{j} x y"),
            ),
            None => {
                let reason = match at.family {
                    Family::Square => format!("Since squares are non-negative, ${}$", at.fact),
                    Family::AmGm => format!("By the two-term AM-GM inequality, ${}$", at.fact),
                    Family::Triangle => format!("By the triangle inequality, ${}$", at.fact),
                    Family::AbsNonneg => format!(
                        "Since the absolute value of a non-negative number is the number itself, ${}$",
                        at.fact
                    ),
                };
                (
                    format!("{reason}, so ${} \\le {}$.", latex(a), latex(b)),
                    format!("by linarith [{}]", at.hint),
                )
            }
        };
        md.push_str(&format!("**Step {k}.** {text}\n\n"));
        if c == 1 {
            lean_file.push_str(&format!("  calc {} ≤ {} := {proof}\n", lean(a), lean(b)));
        } else {
            lean_file.push_str(&format!("    _ ≤ {} := {proof}\n", lean(b)));
        }
    }
    md.push_str("∎\n");
    (md, lean_file)
}

#[test]
fn d2_the_plan_states_the_assumptions_and_derives_each_hypothesis_before_the_chain() {
    let mut stated = 0;
    for seed in [7u64, 1, 2, 3, 5, 11] {
        for (n, m) in [(4usize, 0usize), (8, 0), (6, 1), (24, 2)] {
            let d = derive_with(V, n, m, seed);
            let (p, manifest) = build(&config(n as u64, m as u64, "pair", json!([])), seed);
            assert_eq!(p.producer, Producer::Grammar(V));
            assert_eq!(manifest.generator.version, "0.9.0");
            assert!(manifest.artifact_id.starts_with("s2_grammar-v0.9.0-"));
            let (md, lean_file) = expected(&d);
            assert_eq!(
                text_of(p.informal.as_ref().unwrap()),
                md,
                "seed {seed} ({n}, {m})"
            );
            assert_eq!(text_of(&p.formal.as_ref().unwrap().bytes), lean_file);
            // D8: the plan's steps are the lemmas, the derivations and the chain
            let h = d.hypotheses().len();
            assert_eq!(manifest.commanded["n_steps"].value, json!(n + m + h));
            assert_eq!(manifest.commanded["n_lemmas"].value, json!(m));
            assert_eq!(manifest.achieved["n_steps"].value, Some(json!(n + m + h)));
            assert_eq!(verdict(&manifest), json!("PASS"));
            if h == 0 {
                // an instance without a hypothesis atom is stated as in 0.8.0
                assert_eq!(p.plan.binders, "(x y : ℝ)");
                assert!(
                    p.plan
                        .statement
                        .starts_with("For all real numbers $x$ and $y$, $")
                );
            } else {
                stated += 1;
                assert!(p.plan.binders.starts_with("(x y : ℝ) ("));
                assert!(p.plan.statement.contains(" with $"));
                // each hypothesis is stated exactly once, in its own step, before the chain
                let steps = parse_informal_md(p.informal.as_ref().unwrap())
                    .unwrap()
                    .steps;
                for (i, &hy) in d.hypotheses().iter().enumerate() {
                    let needle = format!("${}$", HYPOTHESES[hy].latex);
                    let holders: Vec<usize> = (0..steps.len())
                        .filter(|&k| steps[k].contains(&needle))
                        .collect();
                    assert_eq!(holders, vec![m + i + 1]);
                }
                // the `have` lines stand between the header and the `calc` line
                let formal = p.formal.as_ref().unwrap();
                let lines: Vec<&str> = lean_file.lines().collect();
                let main = formal.main_line as usize;
                for i in 0..h {
                    assert!(
                        lines[main + i].starts_with("  have h_"),
                        "{}",
                        lines[main + i]
                    );
                    assert_eq!(
                        formal.fragment_lines[m + i],
                        Some([(main + i + 1) as u64, (main + i + 1) as u64])
                    );
                }
                assert!(lines[main + h].starts_with("  calc "));
            }
        }
    }
    assert!(stated >= 8, "{stated}");
    // seed 7 at (8, 0), the goldens' instance: both hypotheses, the second applied twice
    let d = derive_with(V, 8, 0, 7);
    assert_eq!(d.hypotheses(), vec![0, 1]);
    assert_eq!(d.applications(0), vec![6]);
    assert_eq!(d.applications(1), vec![7, 8]);
    assert_eq!(unshown_sites(&d), vec![8, 9]);
    assert_eq!(
        d.assumptions(),
        vec![Assumption::YLeX, Assumption::XNonneg, Assumption::YNonneg]
    );
    let (p, _) = build(&config(8, 0, "pair", json!([])), 7);
    assert_eq!(
        p.plan.binders,
        "(x y : ℝ) (hxy : y ≤ x) (hx : 0 ≤ x) (hy : 0 ≤ y)"
    );
    assert!(p.plan.statement.starts_with(
        "For all real numbers $x$ and $y$ with $y \\le x$, $x \\ge 0$ and $y \\ge 0$, $"
    ));
}

#[test]
fn d7_a_control_is_correct_and_its_truth_names_the_0_9_0_formal_control() {
    for (n, m) in [(8u64, 0u64), (24, 2), (4, 0)] {
        let (_, fm) = build(&config(n, m, "formal", json!([])), 7);
        let reference = format!("{}:{MAIN_DECLARATION}", fm.artifact_id);
        assert_eq!(
            reference,
            control_reference(V, INEQ_CHAIN, n, m, 7).unwrap()
        );
        assert_ne!(
            reference,
            control_reference(GrammarVersion::V0_8_0, INEQ_CHAIN, n, m, 7).unwrap()
        );
        for target in ["informal", "formal", "pair"] {
            let (_, manifest) = build(&config(n, m, target, json!([])), 7);
            let gt = manifest.ground_truth.as_ref().unwrap();
            assert!(gt.flaws.is_empty());
            assert_eq!(gt.proof_status, ProofStatus::Valid);
            assert!(gt.correct);
            assert_eq!(gt.statement_status.value, Some(true));
            assert_eq!(gt.statement_status.method, StatementMethod::LeanKernel);
            assert_eq!(gt.statement_status.reference, reference);
            if target != "informal" {
                assert_eq!(manifest.commanded["lean_build"].value, json!("pass"));
                assert_eq!(
                    manifest.commanded["lean_axioms_standard"].value,
                    json!(true)
                );
            }
            assert_eq!(verdict(&manifest), json!("PASS"));
        }
    }
}

#[test]
fn d5_flaw_0005_unshown_removes_the_derivation_and_the_application_names_an_unknown_identifier() {
    let mut built = 0;
    let mut shared = 0;
    for (n, m) in [(8usize, 0usize), (6, 1), (4, 0), (24, 2), (1, 0)] {
        for seed in seeds_with_sites(n, m, 6) {
            let d = derive_with(V, n, m, seed);
            let hyps = d.hypotheses();
            let sites = unshown_sites(&d);
            let (control, cm) = build(&config(n as u64, m as u64, "pair", json!([])), seed);
            let c = config(n as u64, m as u64, "pair", unshown(json!("auto")));
            let (p, manifest) = build(&c, seed);
            built += 1;
            let inj = p.injection.as_ref().expect("an injected instance");
            assert_eq!(inj.class, "FLAW-0005");
            assert_eq!(inj.sub_variant, None);
            assert_eq!(inj.severity, Severity::Gap);
            assert_eq!(inj.lean_catchable, LeanCatchable::YesKernel);
            // `auto`: one draw on the injector's label among the hypotheses the chain applies
            let pos = Stream::new(seed, UNSHOWN_LABEL).below(hyps.len() as u64) as usize;
            assert_eq!(UNSHOWN_LABEL, "injector/FLAW-0005/1");
            let hyp = &HYPOTHESES[hyps[pos]];
            let apps = d.applications(hyps[pos]);
            shared += usize::from(apps.len() > 1);
            let control_site = d.plan_index(apps[0]);
            assert_eq!(control_site, sites[pos]);
            let removed = m + pos + 1;
            let site = control_site - 1;
            assert_eq!(inj.site, site);
            // the flawed plan is the control's without the derivation step; step 0 is untouched
            let mut want = control.plan.clone();
            let gone = want.steps.remove(removed - 1);
            assert_eq!(p.plan, want);
            assert_eq!(p.plan.statement, control.plan.statement);
            assert_eq!(p.plan.binders, control.plan.binders);
            assert_eq!(
                gone.text,
                format!(
                    "Since {}, ${}$.",
                    hyp.assumes
                        .iter()
                        .map(|a| format!("${}$", a.latex()))
                        .collect::<Vec<_>>()
                        .join(" and "),
                    hyp.latex
                )
            );
            let have = format!("have {} : {} := {}", hyp.name, hyp.lean, hyp.proof);
            assert_eq!(gone.fragment, vec![have.clone()]);
            // the formal file is the control's without exactly the `have` line
            let formal = p.formal.as_ref().unwrap();
            let control_text = text_of(&control.formal.as_ref().unwrap().bytes);
            let have_line = format!("  {have}\n");
            assert_eq!(control_text.matches(&have_line).count(), 1);
            assert_eq!(text_of(&formal.bytes), control_text.replace(&have_line, ""));
            // every application still names the hypothesis, which no line now introduces
            let flawed_text = text_of(&formal.bytes);
            assert!(!flawed_text.contains(&format!("have {} ", hyp.name)));
            assert_eq!(
                flawed_text
                    .matches(&format!("[abs_of_nonneg {}]", hyp.name))
                    .count(),
                apps.len()
            );
            // the informal file is the control's without the step, the later steps renumbered
            let steps = parse_informal_md(p.informal.as_ref().unwrap())
                .unwrap()
                .steps;
            let control_steps = parse_informal_md(control.informal.as_ref().unwrap())
                .unwrap()
                .steps;
            let mut want_steps = control_steps.clone();
            want_steps.remove(removed);
            assert_eq!(steps, want_steps);
            let needle = format!("${}$", hyp.latex);
            assert!(steps.iter().all(|t| !t.contains(&needle)), "never stated");
            assert_eq!(
                control_steps.iter().filter(|t| t.contains(&needle)).count(),
                1
            );
            // the dials (D5: theorem, hypothesis, mode; the resolved site; what was removed)
            let dl = &inj.informal_dials;
            let fd = &inj.formal_dials;
            for dials in [dl, fd] {
                assert_eq!(dials["mode"], json!("unshown"));
                assert_eq!(dials["site"], json!(site));
                assert_eq!(dials["theorem"], json!("abs_of_nonneg"));
                assert_eq!(dials["hypothesis"], json!(hyp.lean));
                assert_eq!(dials["control_site"], json!(control_site));
                assert_eq!(
                    dials["applications"],
                    json!(apps.iter().map(|&c| d.plan_index(c)).collect::<Vec<_>>())
                );
                assert_eq!(dials["removed_step"], json!(removed));
                assert!(dials["inserted"].is_null());
            }
            assert_eq!(dl["hypothesis_text"], json!(needle));
            assert_eq!(dl["replaced"], json!(gone.text));
            assert_eq!(
                dl["original_steps"],
                json!({removed.to_string(): gone.text})
            );
            assert_eq!(dl["application"], json!(steps[site]));
            assert_eq!(steps[site], control_steps[control_site]);
            assert_eq!(fd["replaced"], json!([have]));
            assert_eq!(
                fd["original_fragments"],
                json!({removed.to_string(): [have]})
            );
            assert_eq!(fd["application"], json!(p.plan.steps[site - 1].fragment));
            assert_eq!(
                dl.as_object().unwrap().keys().collect::<Vec<_>>(),
                [
                    "application",
                    "applications",
                    "control_site",
                    "hypothesis",
                    "hypothesis_text",
                    "inserted",
                    "mode",
                    "original_steps",
                    "removed_step",
                    "replaced",
                    "site",
                    "theorem"
                ]
            );
            assert_eq!(
                fd.as_object().unwrap().keys().collect::<Vec<_>>(),
                [
                    "application",
                    "applications",
                    "control_site",
                    "hypothesis",
                    "inserted",
                    "mode",
                    "original_fragments",
                    "removed_step",
                    "replaced",
                    "site",
                    "theorem"
                ]
            );
            // the records: one instance, an omission point at the application and its calc line
            let gt = manifest.ground_truth.as_ref().unwrap();
            assert_eq!(gt.flaws.len(), 2);
            assert_eq!(gt.proof_status, ProofStatus::Invalid);
            assert!(!gt.correct);
            assert_eq!(gt.statement_status.value, Some(true));
            assert_eq!(
                gt.statement_status.reference,
                cm.ground_truth.as_ref().unwrap().statement_status.reference
            );
            let line = formal.fragment_lines[site - 1].unwrap()[0];
            assert_eq!(
                line + 1,
                control.formal.as_ref().unwrap().fragment_lines[control_site - 1].unwrap()[0]
            );
            for r in &gt.flaws {
                assert_eq!((r.instance, r.class.as_str()), (1, "FLAW-0005"));
                assert_eq!(r.sub_variant, None);
                assert_eq!(r.severity, Severity::Gap);
                assert_eq!(r.lean_catchable, LeanCatchable::YesKernel);
                match &r.location {
                    Location::Informal(l) => {
                        assert_eq!(l.step, site as u64);
                        assert_eq!(l.span, [0, 0], "an omission point (ADR-0001 D3)");
                    }
                    Location::Formal(l) => {
                        assert_eq!(l.declaration, MAIN_DECLARATION);
                        assert_eq!(l.line, line);
                        let text = flawed_text.lines().nth(line as usize - 1).unwrap();
                        assert!(text.contains(&format!("abs_of_nonneg {}", hyp.name)));
                    }
                    other => panic!("{other:?}"),
                }
            }
            // D8: one step fewer than the control; the build is commanded to fail
            let h = hyps.len();
            assert_eq!(cm.commanded["n_steps"].value, json!(n + m + h));
            assert_eq!(manifest.commanded["n_steps"].value, json!(n + m + h - 1));
            assert_eq!(
                manifest.achieved["n_steps"].value,
                Some(json!(n + m + h - 1))
            );
            assert_eq!(manifest.commanded["n_lemmas"].value, json!(m));
            assert_eq!(manifest.commanded["lean_build"].value, json!("fail"));
            assert!(!manifest.commanded.contains_key("lean_axioms_standard"));
            assert_eq!(manifest.commanded["n_flaws_total"].value, json!(1));
            assert_eq!(manifest.commanded["n_flaws_0005"].value, json!(1));
            assert_eq!(manifest.achieved["flaws_confirmed"].value, Some(json!(1)));
            assert_eq!(verdict(&manifest), json!("PASS"));
            // a build that passes, or fails first elsewhere, is a FAIL, not a refusal
            for obs in [
                Observation {
                    exit_code: 0,
                    first_error_line: None,
                    axioms: Some(vec!["propext".into()]),
                    used_constants: None,
                },
                Observation {
                    exit_code: 1,
                    first_error_line: Some(line + 1),
                    axioms: None,
                    used_constants: None,
                },
            ] {
                let bad = assemble(&p, COMMIT, Some(toolchain()), Some(&obs)).unwrap();
                assert_eq!(verdict(&bad), json!("FAIL"));
            }
            // A file that states the hypothesis does not confirm the record, wherever the
            // statement stands: the removed step restated after the chain, or another sentence
            // that states the hypothesis. Each case keeps the application at the site and its
            // step count as commanded, so only the "stated nowhere" condition can refuse it
            // (packet 16's mutation `hypothesis-check-dropped` passed every test before these
            // cases existed).
            for extra in [gone.text.clone(), format!("Recall that {needle}.")] {
                let mut plan = p.plan.clone();
                plan.steps.push(syndeom_generate::plan::Step {
                    text: extra,
                    fragment: Vec::new(),
                    lemma: None,
                    padding: None,
                    premises: Vec::new(),
                });
                let mut stated = p.clone();
                stated.informal = Some(syndeom_generate::plan::render_informal(&plan).unwrap());
                stated.plan = plan;
                stated.formal = None;
                stated.target = syndeom_generate::template::Target::Informal;
                let stale = assemble(&stated, COMMIT, None, None).unwrap();
                assert_eq!(
                    stale.achieved["n_steps"].value,
                    Some(stale.commanded["n_steps"].value.clone())
                );
                assert_eq!(stale.achieved["flaws_confirmed"].value, Some(json!(0)));
                assert_eq!(verdict(&stale), json!("FAIL"), "the hypothesis is stated");
            }
            // the informal-only and formal-only targets carry one record each, same site
            let flaws = unshown(json!("auto"));
            let (pi, mi) = build(&config(n as u64, m as u64, "informal", flaws.clone()), seed);
            assert_eq!(mi.ground_truth.as_ref().unwrap().flaws.len(), 1);
            assert_eq!(pi.injection.as_ref().unwrap().site, site);
            assert_eq!(pi.informal, p.informal);
            assert!(!mi.commanded.contains_key("lean_build"));
            assert_eq!(verdict(&mi), json!("PASS"));
            let (pf, mf) = build(&config(n as u64, m as u64, "formal", flaws), seed);
            assert_eq!(mf.ground_truth.as_ref().unwrap().flaws.len(), 1);
            assert_eq!(pf.formal.as_ref().unwrap().bytes, formal.bytes);
            assert_eq!(verdict(&mf), json!("PASS"));
        }
    }
    assert!(built >= 24, "{built}");
    assert!(
        shared >= 1,
        "a hypothesis applied by two steps was exercised"
    );
}

#[test]
fn d5_an_explicit_site_is_the_first_application_of_a_derived_hypothesis() {
    let mut refused_second = 0;
    for seed in seeds_with_sites(12, 1, 10) {
        let d = derive_with(V, 12, 1, seed);
        let sites = unshown_sites(&d);
        let hyps = d.hypotheses();
        for (pos, &k) in sites.iter().enumerate() {
            let (p, manifest) = build(&config(12, 1, "pair", unshown(json!(k))), seed);
            let inj = p.injection.as_ref().unwrap();
            assert_eq!(inj.site, k - 1);
            assert_eq!(inj.informal_dials["control_site"], json!(k));
            assert_eq!(
                inj.informal_dials["hypothesis"],
                json!(HYPOTHESES[hyps[pos]].lean)
            );
            assert_eq!(verdict(&manifest), json!("PASS"));
        }
        // every other plan step is refused: a lemma, a derivation step, a step that applies no
        // hypothesis, and a later application of a hypothesis already applied
        for k in 1..=(d.plan_index(12) + 1) {
            if sites.contains(&k) {
                continue;
            }
            let e = grammar::prepare_with(V, &config(12, 1, "pair", unshown(json!(k))), seed)
                .unwrap_err();
            assert!(e.contains("is not an eligible step"), "{e}");
            let later = hyps
                .iter()
                .any(|&h| d.applications(h)[1..].iter().any(|&c| d.plan_index(c) == k));
            refused_second += usize::from(later);
        }
    }
    assert!(
        refused_second >= 1,
        "a second application was offered as a site and refused"
    );
}

#[test]
fn d3_unsupported_flaw_0005_specs_are_refused() {
    let seed = seeds_with_sites(8, 0, 1)[0];
    let spec = |sub: Value, severity: &str, dials: Value| {
        json!([{"class": "FLAW-0005", "sub_variant": sub, "severity": severity,
                "site": "auto", "dials": dials}])
    };
    let err = |flaws: Value, target: &str| {
        grammar::prepare_with(V, &config(8, 0, target, flaws), seed).unwrap_err()
    };
    assert!(grammar::prepare_with(V, &config(8, 0, "pair", unshown(json!("auto"))), seed).is_ok());
    // `violated` is s2_template-only (D6)
    let e = err(
        spec(Value::Null, "fatal", json!({"mode": "violated"})),
        "pair",
    );
    assert!(e.contains("s2_template-only"), "{e}");
    // the mode is a dial, not a sub-variant; it is `unshown` or `violated`
    let e = err(
        spec(json!("unshown"), "gap", json!({"mode": "unshown"})),
        "pair",
    );
    assert!(e.contains("no sub_variant"), "{e}");
    let e = err(spec(Value::Null, "gap", json!({"mode": "hidden"})), "pair");
    assert!(e.contains("\"unshown\" or \"violated\""), "{e}");
    // `unshown` is a gap (the hypothesis is true)
    for severity in ["fatal", "cosmetic", "repairable"] {
        assert!(
            grammar::prepare_with(
                V,
                &config(
                    8,
                    0,
                    "pair",
                    spec(Value::Null, severity, json!({"mode": "unshown"}))
                ),
                seed
            )
            .is_err(),
            "{severity}"
        );
    }
    let e = err(
        spec(Value::Null, "fatal", json!({"mode": "unshown"})),
        "pair",
    );
    assert!(e.contains("is Gap"), "{e}");
    // the dials are exact: what the injector writes is not a config dial
    for dials in [
        json!({}),
        json!({"mode": "unshown", "theorem": "abs_of_nonneg"}),
        json!({"mode": "unshown", "hypothesis": "0 ≤ x - y"}),
        json!({"mode": "unshown", "removed_step": 1}),
    ] {
        assert!(
            grammar::prepare_with(
                V,
                &config(8, 0, "pair", spec(Value::Null, "gap", dials.clone())),
                seed
            )
            .is_err(),
            "{dials}"
        );
    }
    // an instance that applies no derived hypothesis has no site
    let bare = (0..400u64)
        .find(|&s| derive_with(V, 4, 0, s).hypotheses().is_empty())
        .unwrap();
    let e =
        grammar::prepare_with(V, &config(4, 0, "pair", unshown(json!("auto"))), bare).unwrap_err();
    assert!(e.contains("no eligible site for FLAW-0005 unshown"), "{e}");
    // every step a lemma: no hypothesis atom, so no site, at any seed
    for s in 0..20u64 {
        assert!(
            grammar::prepare_with(V, &config(3, 3, "pair", unshown(json!("auto"))), s).is_err()
        );
    }
    // 0.8.0 does not realize the class on the grammar, and no version does on ring_chain
    let e = grammar::prepare_with(
        GrammarVersion::V0_8_0,
        &config(8, 0, "pair", unshown(json!("auto"))),
        seed,
    )
    .unwrap_err();
    assert!(
        e.contains("FLAW-0005 is not realized on ineq_chain by s2_grammar 0.8.0"),
        "{e}"
    );
    let ring = json!({"grammar": "ring_chain", "length": {"n_steps": 8, "n_lemmas": 0},
        "target": "pair", "flaws": unshown(json!("auto")), "padding_ratio": 0});
    assert!(grammar::prepare_with(V, &ring, seed).is_err());
    // the other classes, padding and two specs stay refused on ineq_chain
    for k in (1..=14).filter(|k| ![1, 5].contains(k)) {
        let flaws = json!([{"class": format!("FLAW-{k:04}"), "sub_variant": null,
            "severity": "gap", "site": "auto", "dials": {}}]);
        assert!(
            grammar::prepare_with(V, &config(8, 0, "pair", flaws), seed).is_err(),
            "{k}"
        );
    }
    let mut padded = config(8, 0, "pair", json!([]));
    padded["padding_ratio"] = json!(0.2);
    assert!(grammar::prepare_with(V, &padded, seed).is_err());
    let mut two = unshown(json!("auto")).as_array().unwrap().clone();
    two.extend(
        flaw_0001("propagated", "fatal", "sign")
            .as_array()
            .unwrap()
            .clone(),
    );
    assert!(grammar::prepare_with(V, &config(8, 0, "pair", json!(two)), seed).is_err());
}

#[test]
fn d5_flaw_0001_under_assumptions_is_false_where_they_hold() {
    let mut admitted = 0;
    let mut outside_only = 0;
    let mut built = 0;
    for seed in seeds_with_sites(8, 0, 10) {
        let d = derive_with(V, 8, 0, seed);
        let points = domain(&d);
        let off = d.plan_index(0);
        for c in 1..=8usize {
            for kind in PERTURBATIONS {
                let candidates = site_candidates(kind, &d, c);
                for target in targets(kind, &d.e[c]) {
                    let (terms, _, _) = apply(target, &d.e[c]);
                    let falsified = points
                        .iter()
                        .any(|&(x2, y2)| eight(&d.e[c - 1], x2, y2) > eight(&terms, x2, y2));
                    let anywhere = half_grid()
                        .iter()
                        .any(|&(x2, y2)| eight(&d.e[c - 1], x2, y2) > eight(&terms, x2, y2));
                    let found = candidates.iter().find(|x| x.target == target);
                    if let Some(x) = found {
                        admitted += 1;
                        assert!(
                            falsified,
                            "an admitted target is false where the assumptions hold"
                        );
                        // the witness is a point of the domain
                        let w = &x.witness;
                        let half = |s: &str| -> i128 {
                            match s.split_once('/') {
                                Some((k, "2")) => k.parse().unwrap(),
                                None => 2 * s.parse::<i128>().unwrap(),
                                _ => panic!("{s}"),
                            }
                        };
                        let (x2, y2) = (half(&w.x), half(&w.y));
                        assert!(
                            points.contains(&(x2, y2)),
                            "the witness satisfies the assumptions"
                        );
                        assert!(eight(&d.e[c - 1], x2, y2) > eight(&terms, x2, y2));
                    } else if falsified {
                        // not admitted although false on the domain: only the uniqueness filter
                        let text = latex(&terms);
                        let site = format!("so ${} \\le {text}$.", latex(&d.e[c - 1]));
                        assert!(
                            site.matches(&text).count() > 1 || latex(&d.e[c - 1]).contains(&text)
                        );
                    }
                    outside_only += usize::from(anywhere && !falsified);
                }
            }
        }
        // a FLAW-0001 instance on an instance with derivation steps sits after them
        for (sub, severity) in [("propagated", "fatal"), ("local", "repairable")] {
            let c = config(8, 0, "pair", flaw_0001(sub, severity, "sign"));
            if let Ok(p) = grammar::prepare_with(V, &c, seed) {
                let obs = predicted(&p);
                let manifest = assemble(&p, COMMIT, Some(toolchain()), obs.as_ref()).unwrap();
                let site = p.injection.as_ref().unwrap().site;
                assert!(site > off && site <= off + 8);
                assert_eq!(verdict(&manifest), json!("PASS"));
                // the derivation steps are untouched
                let control =
                    grammar::prepare_with(V, &config(8, 0, "pair", json!([])), seed).unwrap();
                assert_eq!(p.plan.steps[..off], control.plan.steps[..off]);
                assert_eq!(p.plan.binders, control.plan.binders);
                built += 1;
            }
        }
    }
    assert!(admitted > 50, "{admitted}");
    assert!(built >= 10, "{built}");
    assert!(
        outside_only >= 1,
        "some perturbation fails only outside the assumptions, and is not admitted"
    );
}

#[test]
fn d9_determinism_the_dispatch_and_the_version() {
    let seed = seeds_with_sites(8, 0, 1)[0];
    let c = config(8, 0, "pair", unshown(json!("auto")));
    let (p1, m1) = build(&c, seed);
    let (p2, m2) = build(&c, seed);
    assert_eq!(p1, p2);
    assert_eq!(m1, m2);
    // generate's dispatch: a grammar config is an s2_grammar config at its current version,
    // whose bytes for a 0.9.0 config are 0.9.0's
    assert!(GrammarVersion::CURRENT >= V);
    let any = prepare_any(&c, seed).unwrap();
    assert_eq!(any.producer, Producer::Grammar(GrammarVersion::CURRENT));
    assert_eq!(any.informal, p1.informal);
    assert_eq!(
        any.formal.as_ref().map(|f| &f.bytes),
        p1.formal.as_ref().map(|f| &f.bytes)
    );
    // regenerate's path: the producer the manifest names rebuilds the same bytes
    let producer = Producer::parse(&m1.generator.id, &m1.generator.version).unwrap();
    assert_eq!(producer, Producer::Grammar(V));
    let again = prepare_for(producer, &m1.config, seed).unwrap();
    assert_eq!(again.informal, p1.informal);
    assert_eq!(
        again.formal.as_ref().map(|f| &f.bytes),
        p1.formal.as_ref().map(|f| &f.bytes)
    );
}

#[test]
fn d8_a_long_instance_renders_and_measures_with_short_lines() {
    let mut longest = 0;
    for seed in [7u64, 8, 9] {
        let d = derive_with(V, 256, 32, seed);
        let h = d.hypotheses().len();
        assert_eq!(h, 2, "a long chain applies both hypotheses");
        let (p, manifest) = build(&config(256, 32, "pair", json!([])), seed);
        assert_eq!(manifest.commanded["n_steps"].value, json!(288 + h));
        assert_eq!(manifest.commanded["n_lemmas"].value, json!(32));
        assert_eq!(verdict(&manifest), json!("PASS"));
        let text = text_of(&p.formal.unwrap().bytes);
        longest = longest.max(text.lines().map(|l| l.chars().count()).max().unwrap());
        let (pf, mf) = build(&config(256, 0, "formal", unshown(json!("auto"))), seed);
        assert_eq!(verdict(&mf), json!("PASS"));
        assert!(pf.injection.is_some());
    }
    assert!(longest <= 400, "{longest}");
}

#[test]
fn d1_0_9_0_changes_no_earlier_byte() {
    // ineq_chain under 0.8.0 is 0.8.0's derivation: no hypothesis atom, no assumption
    for seed in 0..40u64 {
        for (n, m) in [(4usize, 0usize), (24, 2)] {
            let d = derive(n, m, seed);
            assert!(d.atoms.iter().all(|&at| at < ATOMS.len()));
            assert!(d.hypotheses().is_empty() && d.assumptions().is_empty());
            assert_eq!(d.plan_index(1), m + 1);
            let p = grammar::prepare_with(
                GrammarVersion::V0_8_0,
                &config(n as u64, m as u64, "pair", json!([])),
                seed,
            )
            .unwrap();
            assert_eq!(p.plan.binders, "(x y : ℝ)");
            assert_eq!(p.plan.steps.len(), n + m);
        }
    }
    // ring_chain's bytes under 0.9.0 are its 0.7.0 ones
    let ring = |n: u64, m: u64, flaws: Value| {
        json!({"grammar": "ring_chain", "length": {"n_steps": n, "n_lemmas": m},
               "target": "pair", "flaws": flaws, "padding_ratio": 0})
    };
    let composite = json!([{"class": "FLAW-0011", "sub_variant": null, "severity": "fatal",
        "site": "auto", "dials": {"embedded": [{"class": "FLAW-0001", "sub_variant": "propagated",
        "severity": "fatal", "site": "auto", "dials": {"perturbation": "sign"}}]}}]);
    for c in [
        ring(4, 0, json!([])),
        ring(24, 2, json!([])),
        ring(4, 0, flaw_0001("propagated", "fatal", "sign")),
        ring(6, 1, flaw_0001("local", "repairable", "exponent")),
        ring(4, 0, composite),
    ] {
        let now = grammar::prepare_with(V, &c, 7).unwrap();
        let old = prepare_for(Producer::Grammar(GrammarVersion::V0_7_0), &c, 7).unwrap();
        assert_eq!(now.producer, Producer::Grammar(V));
        assert_eq!(old.informal, now.informal);
        assert_eq!(
            old.formal.as_ref().map(|f| &f.bytes),
            now.formal.as_ref().map(|f| &f.bytes)
        );
        assert_ne!(old.artifact_id(), now.artifact_id());
    }
}
