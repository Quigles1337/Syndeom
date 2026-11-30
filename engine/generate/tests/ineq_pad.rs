//! `s2_grammar` 0.10.0 (ADR-0011 D5, D6): FLAW-0007 `unused` and FLAW-0013 on `ineq_chain` — the
//! material (an atom instance: a hypothesis-free atom added to the left side of a chain step; one
//! the chain does not use for an unused lemma and an `unused-lemma` paragraph, one it uses for a
//! `re-derivation`), the unused lemmas (after the cited ones, in their shape, cited by nothing),
//! the padding paragraphs and their unused declarations, the draws (D4), the records and checks
//! (D5, D8), the refusals (D3, D6), determinism and the dispatch (D9), and what 0.10.0 leaves
//! unchanged. Lean is not run here: the observations are the ones packet 17's probes showed (a
//! file with `have` lines, unused lemmas and padding declarations builds with the standard three
//! axioms; the audit tail lists every declaration and no auxiliary constant; the main
//! declaration's closure holds itself and the lemmas it cites).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use syndeom_generate::grammar::{self, GrammarVersion, control_reference};
use syndeom_generate::harness::Observation;
use syndeom_generate::ineq::{
    ATOMS, AbsForm, Atom, AtomInstance, Base, Derivation, Family, INEQ_CHAIN, ITerm,
    MAIN_DECLARATION, PADDING_COUNT_RANGE, PADDING_KINDS, PADDING_LABEL, SOURCE_0_10_0,
    UNUSED_COUNT_RANGE, UNUSED_LABEL, UNUSED_LENGTH_STEPS, WITNESS_HALF_BOUND, add, atom,
    derive_with, inequalities, instance_sides, latex, lean, unused_instances, used_instances,
};
use syndeom_generate::plan::{PaddingKind, lemma_lines, own_declarations, padding_lines};
use syndeom_generate::rng::Stream;
use syndeom_generate::template::{Injection, Prepared, Producer, assemble};
use syndeom_generate::{prepare_any, prepare_for};
use syndeom_manifest::{
    LeanCatchable, Location, Manifest, ProofStatus, Severity, StatementMethod, Toolchain,
    parse_informal_md, parse_lean,
};

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const V: GrammarVersion = GrammarVersion::V0_10_0;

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

fn unused_spec(count: u64) -> Value {
    json!([{
        "class": "FLAW-0007", "sub_variant": "unused", "severity": "cosmetic", "site": "auto",
        "dials": {"count": count, "length_steps": 1}
    }])
}

fn padding_spec(kinds: &Value, count: u64, placement: &str) -> Value {
    json!([{
        "class": "FLAW-0013", "sub_variant": null, "severity": "cosmetic", "site": "auto",
        "dials": {"kinds": kinds, "count": count, "placement": placement}
    }])
}

/// The observation packet 17's probes show: the file builds; `#print axioms` lists the standard
/// three; the audit tail lists the file's own declarations and no auxiliary constant (a `have`
/// adds none); the main declaration uses every cited lemma, and never an unused lemma or a
/// padding declaration, which check T reads.
fn predicted(p: &Prepared) -> Option<Observation> {
    let f = p.formal.as_ref()?;
    let unused: Vec<&str> = p
        .injection
        .iter()
        .chain(&p.further)
        .filter_map(|i| i.formal_dials["declaration"].as_str())
        .collect();
    let pads: Vec<&str> = p.padding.iter().map(|i| i.declaration.as_str()).collect();
    let own = own_declarations(f);
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for d in &own {
        map.insert(d.clone(), Vec::new());
    }
    let mut uses: Vec<String> = own
        .iter()
        .filter(|d| {
            **d != p.plan.main_declaration
                && !unused.contains(&d.as_str())
                && !pads.contains(&d.as_str())
        })
        .cloned()
        .collect();
    uses.sort();
    map.insert(p.plan.main_declaration.clone(), uses);
    Some(Observation {
        exit_code: 0,
        first_error_line: None,
        axioms: Some(vec![
            "propext".into(),
            "Classical.choice".into(),
            "Quot.sound".into(),
        ]),
        used_constants: Some(map),
    })
}

fn measure(p: &Prepared, obs: Option<&Observation>) -> Manifest {
    let tc = p.formal.as_ref().map(|_| toolchain());
    assemble(p, COMMIT, tc, obs).unwrap()
}

fn build(c: &Value, seed: u64) -> (Prepared, Manifest) {
    let p = grammar::prepare_with(V, c, seed).unwrap_or_else(|e| panic!("{c}: {e}"));
    let obs = predicted(&p);
    let m = measure(&p, obs.as_ref());
    (p, m)
}

fn verdict(m: &Manifest) -> Value {
    json!(m.fidelity.verdict)
}

/// A padded config whose commanded `padding_ratio` is the ratio its paragraphs achieve at `seed`
/// (the ratio is compared only in `measure`, ADR-0011 D4), read from a probe at ratio 1 — which
/// is a FAIL verdict, not a refusal.
fn padded(
    n: u64,
    m: u64,
    target: &str,
    kinds: &Value,
    count: u64,
    placement: &str,
    seed: u64,
) -> Value {
    let flaws = padding_spec(kinds, count, placement);
    let mut probe = config(n, m, target, flaws.clone());
    probe["padding_ratio"] = json!(1);
    let (_, pm) = build(&probe, seed);
    assert_eq!(
        verdict(&pm),
        json!("FAIL"),
        "a ratio the count cannot reach is a FAIL verdict, not a refusal"
    );
    let ratio = pm.achieved["padding_ratio"]
        .value
        .as_ref()
        .and_then(Value::as_f64)
        .unwrap();
    assert!(ratio > 0.0 && ratio < 1.0, "{ratio}");
    let mut c = config(n, m, target, flaws);
    c["padding_ratio"] = json!(ratio);
    c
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

fn half_grid() -> Vec<(i128, i128)> {
    let b = i128::from(WITNESS_HALF_BOUND);
    (-b..=b)
        .flat_map(|x| (-b..=b).map(move |y| (x, y)))
        .collect()
}

fn text_of(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// A closed statement's closing note, written apart from the crate's.
fn note(a: &Atom) -> String {
    match a.family {
        Family::Square => format!(
            "it follows from ${}$, since squares are non-negative",
            a.fact
        ),
        Family::AmGm => format!("it follows from the two-term AM-GM inequality ${}$", a.fact),
        Family::Triangle => format!("it follows from the triangle inequality ${}$", a.fact),
        Family::AbsNonneg => panic!("a closed statement never states a hypothesis atom"),
    }
}

/// What a closed statement says after its lead-in, written apart from the crate's.
fn closed(a: &[ITerm], b: &[ITerm], at: &Atom) -> String {
    format!(
        "for all real numbers $x$ and $y$, ${} \\le {}$; {}.",
        latex(a),
        latex(b),
        note(at)
    )
}

fn claim(a: &[ITerm], b: &[ITerm]) -> String {
    format!("∀ x y : ℝ, {} ≤ {}", lean(a), lean(b))
}

fn proof(at: &Atom) -> Vec<String> {
    vec!["intro x y".to_string(), format!("linarith [{}]", at.hint)]
}

fn has_negative_abs(e: &[ITerm]) -> bool {
    e.iter().any(|t| matches!(t.base, Base::Abs(_)) && t.c < 0)
}

/// The instances the chain does not use, from their definition and apart from the crate's
/// enumeration: at each step, each atom of the table whose increment the chain does not add
/// there and whose sum with the step's left side has no negative absolute-value term.
fn unused_by_definition(d: &Derivation) -> Vec<AtomInstance> {
    let mut out = Vec::new();
    for c in 1..=d.n() {
        let own = atom(d.atoms[c - 1]).increment;
        for (at, a) in ATOMS.iter().enumerate() {
            if a.increment != own && !has_negative_abs(&add(&d.e[c - 1], a.increment)) {
                out.push(AtomInstance { step: c, atom: at });
            }
        }
    }
    out
}

/// One draw without replacement as the module documents it: one draw below the pool's length;
/// the instances that state the drawn inequality leave the pool with it.
fn draw(stream: &mut Stream, pool: &mut Vec<AtomInstance>) -> AtomInstance {
    let pick = pool.remove(stream.below(pool.len() as u64) as usize);
    pool.retain(|p| {
        !(p.step == pick.step && ATOMS[p.atom].increment == ATOMS[pick.atom].increment)
    });
    pick
}

fn dial_instance(dials: &Value) -> AtomInstance {
    let id = dials["atom"].as_str().unwrap();
    AtomInstance {
        step: dials["chain_step"].as_u64().unwrap() as usize,
        atom: ATOMS.iter().position(|a| a.id == id).unwrap(),
    }
}

const LENGTHS: &[(usize, usize)] = &[(1, 0), (2, 0), (4, 0), (8, 0), (8, 2), (24, 2), (64, 8)];

#[test]
fn d6_an_atom_instance_is_a_closed_true_inequality_and_the_unused_ones_are_no_chain_step() {
    assert!(SOURCE_0_10_0.contains("outside the S1 corpus"));
    assert_eq!(UNUSED_LABEL, "injector/FLAW-0007/1");
    assert_eq!(PADDING_LABEL, "padding");
    assert_eq!(UNUSED_COUNT_RANGE, (1, 32));
    assert_eq!(PADDING_COUNT_RANGE, (1, 32));
    assert_eq!(UNUSED_LENGTH_STEPS, 1);
    assert_eq!(
        PADDING_KINDS,
        [PaddingKind::ReDerivation, PaddingKind::UnusedLemma]
    );
    // seven distinct increments among the ten atoms: each square of a difference shares its
    // increment with an AM-GM atom
    let increments: BTreeSet<String> = ATOMS.iter().map(|a| lean(a.increment)).collect();
    assert_eq!(increments.len(), 7);
    let grid = half_grid();
    let mut at_most_seven = false;
    let mut with_assumptions = 0;
    for &(n, m) in LENGTHS {
        for seed in 0..40u64 {
            let d = derive_with(V, n, m, seed);
            with_assumptions += usize::from(!d.assumptions().is_empty());
            // no faithful chain expression has a negative absolute-value term, and the
            // expressions are pairwise distinct
            assert!(d.e.iter().all(|e| !has_negative_abs(e)));
            let distinct: BTreeSet<String> = d.e.iter().map(|e| lean(e)).collect();
            assert_eq!(distinct.len(), n + 1);
            let unused = unused_instances(&d);
            assert_eq!(unused, unused_by_definition(&d), "({n}, {m}) seed {seed}");
            let mut stated: BTreeSet<(usize, String)> = BTreeSet::new();
            for &i in &unused {
                // hypothesis-free, so a closed statement over all reals
                assert!(i.atom < ATOMS.len());
                let (a, b, at) = instance_sides(&d, i).unwrap();
                assert_eq!(at, &ATOMS[i.atom]);
                assert_eq!(a, d.e[i.step - 1]);
                assert_eq!(b, add(&a, at.increment));
                // true at every grid point, whatever the instance assumes
                for &(x2, y2) in &grid {
                    assert!(eight(&a, x2, y2) <= eight(&b, x2, y2), "{}", at.id);
                }
                // no step of the chain states it
                for c in 1..=n {
                    assert!(
                        !(d.e[c - 1] == a && d.e[c] == b),
                        "({n}, {m}) seed {seed}: step {c}"
                    );
                }
                assert!(!has_negative_abs(&b));
                stated.insert((i.step, lean(&b)));
            }
            // by step, then in table order
            assert!(
                unused
                    .windows(2)
                    .all(|w| (w[0].step, w[0].atom) < (w[1].step, w[1].atom))
            );
            assert_eq!(inequalities(&unused), stated.len());
            // every instance has material: at least five inequalities per step, at most seven
            assert!(stated.len() >= 5 * n && stated.len() <= 7 * n);
            at_most_seven |= n == 1 && stated.len() == 7;
            // the instances the chain uses: its steps whose own atom is hypothesis-free
            let used = used_instances(&d);
            let want: Vec<AtomInstance> = (1..=n)
                .filter(|&c| d.atoms[c - 1] < ATOMS.len())
                .map(|c| AtomInstance {
                    step: c,
                    atom: d.atoms[c - 1],
                })
                .collect();
            assert_eq!(used, want);
            assert_eq!(inequalities(&used), used.len());
            for &i in &used {
                let (a, b, _) = instance_sides(&d, i).unwrap();
                assert_eq!((a, b), (d.e[i.step - 1].clone(), d.e[i.step].clone()));
                assert!(!unused.contains(&i));
            }
            // an instance outside the derivation or the table is refused
            for bad in [
                AtomInstance { step: 0, atom: 0 },
                AtomInstance {
                    step: n + 1,
                    atom: 0,
                },
                AtomInstance {
                    step: 1,
                    atom: ATOMS.len(),
                },
            ] {
                assert!(instance_sides(&d, bad).is_err());
            }
        }
    }
    assert!(
        at_most_seven,
        "a one-step chain can leave seven inequalities"
    );
    assert!(with_assumptions > 100, "{with_assumptions}");
}

#[test]
fn d5_flaw_0007_unused_states_instances_the_chain_does_not_use_after_the_cited_lemmas() {
    let mut with_derivations = 0;
    for (n, m, count) in [
        (4usize, 0usize, 1usize),
        (8, 0, 2),
        (6, 2, 3),
        (8, 2, 7),
        (24, 2, 13),
        (1, 0, 5),
    ] {
        for seed in [7u64, 0, 1, 2, 3] {
            let (control, _) = build(&config(n as u64, m as u64, "pair", json!([])), seed);
            let c = config(n as u64, m as u64, "pair", unused_spec(count as u64));
            let (p, manifest) = build(&c, seed);
            let d = derive_with(V, n, m, seed);
            let h = d.hypotheses().len();
            with_derivations += usize::from(h > 0);
            // the plan: the cited lemmas, then the unused ones, then the derivation steps and
            // the chain; no faithful step changes, and the statement is untouched
            assert_eq!(control.plan.steps.len(), m + h + n);
            assert_eq!(p.plan.steps.len(), m + count + h + n);
            assert_eq!(p.plan.claim, control.plan.claim);
            assert_eq!(p.plan.statement, control.plan.statement);
            assert_eq!(p.plan.binders, control.plan.binders);
            assert_eq!(p.plan.steps[..m], control.plan.steps[..m]);
            assert_eq!(p.plan.steps[m + count..], control.plan.steps[m..]);
            assert!(p.padding.is_empty() && p.composite.is_none() && p.false_theorem.is_none());
            // a cited lemma, written out apart from the crate
            for (j, &site) in d.sites.iter().enumerate() {
                let s = &p.plan.steps[j];
                let at = atom(d.atoms[site - 1]);
                assert_eq!(
                    s.text,
                    format!(
                        "Lemma {}. For {}",
                        j + 1,
                        &closed(&d.e[site - 1], &d.e[site], at)[4..]
                    )
                );
            }
            // the draw: without replacement on the injector's label, among the instances the
            // chain does not use
            let mut pool = unused_instances(&d);
            let mut stream = Stream::new(seed, "injector/FLAW-0007/1");
            let instances: Vec<&Injection> = p.injection.iter().chain(&p.further).collect();
            assert_eq!(instances.len(), count);
            let listed = unused_by_definition(&d);
            let mut claims: BTreeSet<String> = BTreeSet::new();
            for (i, inj) in instances.iter().enumerate() {
                let number = m + i + 1;
                assert_eq!(inj.instance as usize, i + 1);
                assert_eq!(inj.class, "FLAW-0007");
                assert_eq!(inj.sub_variant.as_deref(), Some("unused"));
                assert_eq!(inj.severity, Severity::Cosmetic);
                assert_eq!(inj.lean_catchable, LeanCatchable::YesTooling);
                assert_eq!(inj.site, number);
                let want = draw(&mut stream, &mut pool);
                let inst = dial_instance(&inj.informal_dials);
                assert_eq!(
                    inst, want,
                    "({n}, {m}, {count}) seed {seed}: lemma {number}"
                );
                assert!(listed.contains(&inst));
                let at = &ATOMS[inst.atom];
                let a = &d.e[inst.step - 1];
                let b = add(a, at.increment);
                // the step: a lemma in a cited lemma's shape, written out apart from the crate
                let s = &p.plan.steps[number - 1];
                let l = s.lemma.as_ref().expect("an unused lemma is a lemma step");
                assert_eq!(l.name, format!("{MAIN_DECLARATION}_unused_{}", i + 1));
                assert_eq!(
                    s.text,
                    format!("Lemma {number}. For {}", &closed(a, &b, at)[4..])
                );
                assert_eq!(l.claim, claim(a, &b));
                assert_eq!(s.fragment, proof(at));
                assert!(s.premises.is_empty() && s.padding.is_none());
                // no two lemmas of the artifact state one inequality, and none states a cited
                // lemma's or a chain step's
                assert!(claims.insert(l.claim.clone()));
                for t in &control.plan.steps {
                    assert!(t.lemma.as_ref().is_none_or(|cl| cl.claim != l.claim));
                    assert!(
                        !t.text
                            .ends_with(&format!("so ${} \\le {}$.", latex(a), latex(&b)))
                    );
                }
                // nothing cites the lemma
                assert!(p.plan.steps.iter().all(|t| {
                    !t.fragment.iter().any(|f| f.contains(&l.name))
                        && t.premises.iter().all(|pr| pr.cites != l.name)
                }));
                // the dials: the spec's, the site, the instance, the inserted text or lines,
                // nothing replaced, no originals
                let base = m + count + h + inst.step;
                assert_eq!(
                    p.plan.steps[base - 1],
                    control.plan.steps[m + h + inst.step - 1]
                );
                let lines = lemma_lines(s).unwrap();
                for dials in [&inj.informal_dials, &inj.formal_dials] {
                    assert_eq!(dials["count"], json!(count));
                    assert_eq!(dials["length_steps"], json!(1));
                    assert_eq!(dials["site"], json!(number));
                    assert_eq!(dials["atom"], json!(at.id));
                    assert_eq!(dials["chain_step"], json!(inst.step));
                    assert_eq!(dials["base_step"], json!(base));
                    assert!(dials["replaced"].is_null());
                }
                assert_eq!(inj.informal_dials["inserted"], json!(s.text));
                assert_eq!(inj.informal_dials["original_steps"], json!({}));
                assert_eq!(inj.formal_dials["inserted"], json!(lines));
                assert_eq!(inj.formal_dials["original_fragments"], json!({}));
                assert_eq!(inj.formal_dials["declaration"], json!(l.name));
                assert_eq!(
                    inj.informal_dials
                        .as_object()
                        .unwrap()
                        .keys()
                        .collect::<Vec<_>>(),
                    [
                        "atom",
                        "base_step",
                        "chain_step",
                        "count",
                        "inserted",
                        "length_steps",
                        "original_steps",
                        "replaced",
                        "site"
                    ]
                );
                assert_eq!(
                    inj.formal_dials
                        .as_object()
                        .unwrap()
                        .keys()
                        .collect::<Vec<_>>(),
                    [
                        "atom",
                        "base_step",
                        "chain_step",
                        "count",
                        "declaration",
                        "inserted",
                        "length_steps",
                        "original_fragments",
                        "replaced",
                        "site"
                    ]
                );
            }
            // the records: two per instance, a valid proof of a true statement whose reference
            // is the 0.10.0 formal control, confirmed under the predicted T
            let gt = manifest.ground_truth.as_ref().unwrap();
            assert_eq!(gt.flaws.len(), 2 * count);
            assert_eq!(gt.proof_status, ProofStatus::Valid);
            assert!(gt.correct);
            assert_eq!(gt.statement_status.value, Some(true));
            assert_eq!(gt.statement_status.method, StatementMethod::LeanKernel);
            assert_eq!(
                gt.statement_status.reference,
                control_reference(V, INEQ_CHAIN, n as u64, m as u64, seed).unwrap()
            );
            let formal = p.formal.as_ref().unwrap();
            let informal = parse_informal_md(p.informal.as_ref().unwrap()).unwrap();
            for r in &gt.flaws {
                assert_eq!(r.class, "FLAW-0007");
                assert_eq!(r.sub_variant.as_deref(), Some("unused"));
                assert_eq!(r.severity, Severity::Cosmetic);
                assert_eq!(r.lean_catchable, LeanCatchable::YesTooling);
                let number = m + r.instance as usize;
                match &r.location {
                    Location::Informal(l) => {
                        assert_eq!(l.step, number as u64);
                        assert_eq!(l.span, [0, informal.steps[number].chars().count() as u64]);
                    }
                    Location::Formal(l) => {
                        assert_eq!(
                            l.declaration,
                            format!("{MAIN_DECLARATION}_unused_{}", r.instance)
                        );
                        assert_eq!(l.line, formal.fragment_lines[number - 1].unwrap()[0]);
                    }
                    other => panic!("{other:?}"),
                }
            }
            assert_eq!(
                manifest.commanded["n_steps"].value,
                json!(m + count + h + n)
            );
            assert_eq!(manifest.commanded["n_lemmas"].value, json!(m + count));
            assert_eq!(manifest.commanded["n_flaws_total"].value, json!(count));
            assert_eq!(manifest.commanded["n_flaws_0007"].value, json!(count));
            assert_eq!(manifest.commanded["lean_build"].value, json!("pass"));
            assert_eq!(
                manifest.commanded["lean_axioms_standard"].value,
                json!(true)
            );
            assert_eq!(
                manifest.achieved["flaws_confirmed"].value,
                Some(json!(count))
            );
            assert_eq!(manifest.achieved["n_lemmas"].value, Some(json!(m + count)));
            assert_eq!(informal.n_lemmas as usize, m + count);
            assert_eq!(verdict(&manifest), json!("PASS"));
            // the formal file: the control's cited lemmas, then the unused ones, then the
            // control's main declaration byte for byte, `have` lines and `calc` block included
            let text = text_of(&formal.bytes);
            let control_text = text_of(&control.formal.as_ref().unwrap().bytes);
            let header = format!("theorem {MAIN_DECLARATION} (x y : ℝ)");
            let (head, main) = text.split_at(text.find(&header).unwrap());
            let (control_head, control_main) =
                control_text.split_at(control_text.find(&header).unwrap());
            assert_eq!(main, control_main);
            let added = head.strip_prefix(control_head).expect("the cited lemmas");
            let mut want = String::new();
            for inj in &instances {
                let lines: Vec<String> =
                    serde_json::from_value(inj.formal_dials["inserted"].clone()).unwrap();
                want.push_str(&lines.join("\n"));
                want.push_str("\n\n");
            }
            assert_eq!(added, want);
            assert_eq!(
                parse_lean(&formal.bytes).unwrap().n_declarations as usize,
                1 + m + count
            );
            // check T refuses confirmation when the main declaration uses an unused lemma,
            // directly or through an auxiliary constant of the file, and when no listing
            // exists; the artifact's verdict is then FAIL, not a refusal
            let name = format!("{MAIN_DECLARATION}_unused_1");
            let mut obs = predicted(&p).unwrap();
            obs.used_constants
                .as_mut()
                .unwrap()
                .get_mut(MAIN_DECLARATION)
                .unwrap()
                .push(name.clone());
            let bad = measure(&p, Some(&obs));
            assert_eq!(
                bad.achieved["flaws_confirmed"].value,
                Some(json!(count - 1))
            );
            assert_eq!(verdict(&bad), json!("FAIL"));
            let mut obs = predicted(&p).unwrap();
            {
                let used = obs.used_constants.as_mut().unwrap();
                used.insert("aux._proof_1".into(), vec![name.clone()]);
                used.get_mut(MAIN_DECLARATION)
                    .unwrap()
                    .push("aux._proof_1".into());
            }
            let bad = measure(&p, Some(&obs));
            assert_eq!(
                bad.achieved["flaws_confirmed"].value,
                Some(json!(count - 1))
            );
            let mut obs = predicted(&p).unwrap();
            obs.used_constants = None;
            let bad = measure(&p, Some(&obs));
            assert_eq!(bad.achieved["flaws_confirmed"].value, Some(json!(0)));
            assert_eq!(verdict(&bad), json!("FAIL"));
            // the informal-only and formal-only targets carry one record per instance and the
            // pair's bytes
            let (pi, mi) = build(
                &config(n as u64, m as u64, "informal", unused_spec(count as u64)),
                seed,
            );
            assert_eq!(mi.ground_truth.as_ref().unwrap().flaws.len(), count);
            assert_eq!(pi.informal, p.informal);
            assert!(!mi.commanded.contains_key("lean_build"));
            assert_eq!(verdict(&mi), json!("PASS"));
            let (pf, mf) = build(
                &config(n as u64, m as u64, "formal", unused_spec(count as u64)),
                seed,
            );
            assert_eq!(mf.ground_truth.as_ref().unwrap().flaws.len(), count);
            assert_eq!(pf.formal.as_ref().unwrap().bytes, formal.bytes);
            assert!(!mf.commanded.contains_key("n_steps"));
            assert_eq!(verdict(&mf), json!("PASS"));
        }
    }
    assert!(with_derivations >= 10, "{with_derivations}");
    // determinism: two preparations agree; another seed draws another chain
    let c = config(6, 1, "pair", unused_spec(2));
    let (p1, m1) = build(&c, 7);
    let (p2, m2) = build(&c, 7);
    assert_eq!(p1, p2);
    assert_eq!(m1, m2);
    let (p3, _) = build(&c, 8);
    assert_ne!(p3.plan.steps, p1.plan.steps);
}

#[test]
fn d3_unsupported_flaw_0007_specs_are_refused_on_ineq_chain() {
    let err = |n: u64, flaws: Value, seed: u64| {
        grammar::prepare_with(V, &config(n, 0, "pair", flaws), seed).unwrap_err()
    };
    let spec = |sub: Value, severity: &str, site: Value, dials: Value| {
        json!([{
            "class": "FLAW-0007", "sub_variant": sub, "severity": severity, "site": site,
            "dials": dials
        }])
    };
    let one = json!({"count": 1, "length_steps": 1});
    assert!(
        err(
            4,
            spec(json!("vacuous"), "fatal", json!("auto"), one.clone()),
            7
        )
        .contains("s2_template-only")
    );
    assert!(
        err(
            4,
            spec(json!(null), "cosmetic", json!("auto"), one.clone()),
            7
        )
        .contains("sub_variant")
    );
    assert!(
        err(
            4,
            spec(json!("unused"), "gap", json!("auto"), one.clone()),
            7
        )
        .contains("cosmetic")
    );
    assert!(
        err(
            4,
            spec(json!("unused"), "cosmetic", json!(1), one.clone()),
            7
        )
        .contains("\"auto\"")
    );
    for dials in [
        json!({"count": 0, "length_steps": 1}),
        json!({"count": 33, "length_steps": 1}),
        json!({"count": "2", "length_steps": 1}),
    ] {
        assert!(
            err(
                4,
                spec(json!("unused"), "cosmetic", json!("auto"), dials),
                7
            )
            .contains("count is 1 to 32")
        );
    }
    assert!(
        err(
            4,
            spec(
                json!("unused"),
                "cosmetic",
                json!("auto"),
                json!({"count": 1, "length_steps": 2})
            ),
            7
        )
        .contains("length_steps is 1")
    );
    // both dials, and no dial the injector records
    for dials in [
        json!({"count": 1}),
        json!({"count": 1, "length_steps": 1, "atom": "tri_x_y"}),
        json!({"count": 1, "length_steps": 1, "chain_step": 1}),
        json!({"count": 1, "length_steps": 1, "base_step": 1}),
    ] {
        assert!(
            err(
                4,
                spec(json!("unused"), "cosmetic", json!("auto"), dials),
                7
            )
            .contains("exactly the keys")
        );
    }
    // a count beyond the instance's material is refused with the number it has
    for seed in 0..20u64 {
        let d = derive_with(V, 1, 0, seed);
        let have = inequalities(&unused_instances(&d));
        assert!((5..=7).contains(&have));
        assert!(
            grammar::prepare_with(V, &config(1, 0, "pair", unused_spec(have as u64)), seed).is_ok()
        );
        let e = err(1, unused_spec(have as u64 + 1), seed);
        assert!(
            e.contains(&format!("count is at most {have} on this instance")),
            "{e}"
        );
    }
    // one spec per artifact; no padding without its spec
    let two = json!([
        unused_spec(1)[0],
        {"class": "FLAW-0001", "sub_variant": "propagated", "severity": "fatal", "site": "auto",
         "dials": {"perturbation": "sign"}}
    ]);
    assert!(err(4, two, 7).contains("one spec per artifact"));
    let mut c = config(4, 0, "pair", unused_spec(1));
    c["padding_ratio"] = json!(0.2);
    assert!(grammar::prepare_with(V, &c, 7).is_err());
    // 0.9.0 never realized the class on ineq_chain: its goldens regenerate under the version
    // they name
    let e = grammar::prepare_with(
        GrammarVersion::V0_9_0,
        &config(4, 0, "pair", unused_spec(1)),
        7,
    )
    .unwrap_err();
    assert!(
        e.contains("FLAW-0007 is not realized on ineq_chain by s2_grammar 0.9.0"),
        "{e}"
    );
}

/// The padding draws as the module documents them, apart from the crate: per paragraph a kind
/// among the kinds that still have material, in the spec's order; an instance of that kind
/// without replacement; then, under `drawn`, a position before a step of the plan as it then
/// stands. Returns, per plan step of the padded plan, the paragraph it is (its instance number,
/// kind and atom instance), if it is one.
fn drawn_padding(
    d: &Derivation,
    seed: u64,
    kinds: &[PaddingKind],
    count: usize,
    before: bool,
    faithful_steps: usize,
) -> Vec<Option<(usize, PaddingKind, AtomInstance)>> {
    let mut pools: Vec<(PaddingKind, Vec<AtomInstance>)> = kinds
        .iter()
        .map(|&k| {
            let pool = if k == PaddingKind::ReDerivation {
                used_instances(d)
            } else {
                unused_instances(d)
            };
            (k, pool)
        })
        .collect();
    let mut stream = Stream::new(seed, "padding");
    let mut steps: Vec<Option<(usize, PaddingKind, AtomInstance)>> = vec![None; faithful_steps];
    for instance in 1..=count {
        let live: Vec<usize> = (0..pools.len())
            .filter(|&k| !pools[k].1.is_empty())
            .collect();
        let which = live[stream.below(live.len() as u64) as usize];
        let kind = pools[which].0;
        let inst = draw(&mut stream, &mut pools[which].1);
        let position = if before {
            instance - 1
        } else {
            stream.below(steps.len() as u64) as usize
        };
        steps.insert(position, Some((instance, kind, inst)));
    }
    steps
}

#[test]
fn d5_flaw_0013_pads_with_atom_instances_and_their_unused_declarations() {
    let both = json!(["re-derivation", "unused-lemma"]);
    let mut kinds_seen: BTreeSet<&str> = BTreeSet::new();
    let mut between_derivations = false;
    for (n, m, kinds, count, placement) in [
        (8usize, 0usize, json!(["re-derivation"]), 1usize, "drawn"),
        (8, 0, json!(["unused-lemma"]), 2, "before"),
        (8, 0, both.clone(), 3, "drawn"),
        (6, 2, both.clone(), 5, "drawn"),
        (4, 1, json!(["unused-lemma", "re-derivation"]), 4, "drawn"),
        (24, 2, both.clone(), 32, "before"),
        (24, 2, both.clone(), 32, "drawn"),
    ] {
        for seed in [7u64, 0, 1, 2] {
            let (nn, mm) = (n as u64, m as u64);
            let (control, _) = build(&config(nn, mm, "pair", json!([])), seed);
            let c = padded(nn, mm, "pair", &kinds, count as u64, placement, seed);
            let (p, manifest) = build(&c, seed);
            let d = derive_with(V, n, m, seed);
            let h = d.hypotheses().len();
            let ratio = c["padding_ratio"].as_f64().unwrap();
            let kind_list: Vec<PaddingKind> = serde_json::from_value(kinds.clone()).unwrap();
            // the padded plan: the control's steps in their order, with the paragraphs among
            // them; the statement untouched; no injected instance
            assert!(p.injection.is_none() && p.further.is_empty() && p.composite.is_none());
            assert_eq!(p.padding.len(), count);
            assert_eq!(p.plan.steps.len(), m + h + n + count);
            assert_eq!(p.plan.statement, control.plan.statement);
            assert_eq!(p.plan.claim, control.plan.claim);
            assert_eq!(p.plan.binders, control.plan.binders);
            let faithful: Vec<_> = p
                .plan
                .steps
                .iter()
                .filter(|s| s.padding.is_none())
                .cloned()
                .collect();
            assert_eq!(faithful, control.plan.steps);
            // the draws, reproduced apart from the crate
            let want = drawn_padding(
                &d,
                seed,
                &kind_list,
                count,
                placement == "before",
                m + h + n,
            );
            assert_eq!(want.len(), p.plan.steps.len());
            let faithful_at: Vec<usize> = (1..=want.len())
                .filter(|&k| want[k - 1].is_none())
                .collect();
            let unused = unused_by_definition(&d);
            let mut claims: BTreeSet<String> = BTreeSet::new();
            let mut declared: Vec<(usize, String)> = Vec::new();
            for (i, ins) in p.padding.iter().enumerate() {
                assert_eq!(ins.instance as usize, i + 1);
                let (site, (instance, kind, inst)) = want
                    .iter()
                    .enumerate()
                    .find_map(|(k, w)| w.filter(|w| w.0 == i + 1).map(|w| (k + 1, w)))
                    .expect("the paragraph is drawn");
                assert_eq!(instance, i + 1);
                assert_eq!(
                    ins.site, site,
                    "({n}, {m}) seed {seed}: paragraph {instance}"
                );
                assert_eq!(ins.kind, kind);
                assert_eq!(ins.paragraph, ins.instance);
                assert!(kind_list.contains(&kind));
                kinds_seen.insert(kind.as_str());
                if placement == "before" {
                    assert_eq!(site, i + 1);
                } else {
                    between_derivations |= h == 2 && m == 0 && site == 2;
                }
                assert_eq!(dial_instance(&ins.informal_dials), inst);
                let at = &ATOMS[inst.atom];
                let a = &d.e[inst.step - 1];
                let b = add(a, at.increment);
                // the material by kind
                let lead = match kind {
                    PaddingKind::ReDerivation => {
                        // a chain step whose own atom is hypothesis-free, stated again
                        assert_eq!(d.atoms[inst.step - 1], inst.atom);
                        assert_eq!(b, d.e[inst.step]);
                        "We check once more that"
                    }
                    PaddingKind::UnusedLemma => {
                        assert!(unused.contains(&inst));
                        "Note the inequality:"
                    }
                    other => panic!("{other:?}"),
                };
                // the step: a plain paragraph with its unused declaration, written out apart
                // from the crate
                let s = &p.plan.steps[site - 1];
                let header = s.padding.as_ref().expect("a padding step");
                assert_eq!(s.text, format!("{lead} {}", closed(a, &b, at)));
                assert_eq!(ins.text, s.text);
                assert!(!s.text.starts_with("Lemma "));
                assert!(s.lemma.is_none() && s.premises.is_empty());
                assert_eq!(header.kind, kind);
                assert_eq!(header.name, format!("{MAIN_DECLARATION}_pad_{}", i + 1));
                assert_eq!(ins.declaration, header.name);
                assert_eq!(header.claim, claim(a, &b));
                assert_eq!(s.fragment, proof(at));
                // no two paragraphs state one inequality, and nothing cites a declaration
                assert!(claims.insert(header.claim.clone()));
                assert!(p.plan.steps.iter().all(|t| {
                    !t.fragment.iter().any(|f| f.contains(&header.name))
                        && t.premises.iter().all(|pr| pr.cites != header.name)
                }));
                declared.push((site, header.name.clone()));
                // the dials: the spec's, the ratio, the site, the kind, the instance, the
                // inserted text or lines, nothing replaced
                let base = faithful_at[m + h + inst.step - 1];
                assert_eq!(
                    p.plan.steps[base - 1],
                    control.plan.steps[m + h + inst.step - 1]
                );
                for dials in [&ins.informal_dials, &ins.formal_dials] {
                    assert_eq!(dials["kinds"], kinds);
                    assert_eq!(dials["count"], json!(count));
                    assert_eq!(dials["placement"], json!(placement));
                    assert_eq!(dials["ratio"], json!(ratio));
                    assert_eq!(dials["site"], json!(site));
                    assert_eq!(dials["kind"], json!(kind.as_str()));
                    assert_eq!(dials["atom"], json!(at.id));
                    assert_eq!(dials["chain_step"], json!(inst.step));
                    assert_eq!(dials["base_step"], json!(base));
                    assert!(dials["replaced"].is_null());
                }
                assert_eq!(ins.informal_dials["inserted"], json!(s.text));
                assert_eq!(
                    ins.formal_dials["inserted"],
                    json!(padding_lines(s).unwrap())
                );
                assert_eq!(ins.formal_dials["declaration"], json!(header.name));
                assert_eq!(
                    ins.informal_dials
                        .as_object()
                        .unwrap()
                        .keys()
                        .collect::<Vec<_>>(),
                    [
                        "atom",
                        "base_step",
                        "chain_step",
                        "count",
                        "inserted",
                        "kind",
                        "kinds",
                        "placement",
                        "ratio",
                        "replaced",
                        "site"
                    ]
                );
                assert_eq!(
                    ins.formal_dials.as_object().unwrap().len(),
                    ins.informal_dials.as_object().unwrap().len() + 1
                );
            }
            // the records: two per paragraph — informal `NO` over the whole step, formal
            // `YES-TOOLING` at the declaration's first line — a valid proof of a true statement
            let gt = manifest.ground_truth.as_ref().unwrap();
            assert_eq!(gt.flaws.len(), 2 * count);
            assert_eq!(gt.proof_status, ProofStatus::Valid);
            assert!(gt.correct);
            assert_eq!(
                gt.statement_status.reference,
                control_reference(V, INEQ_CHAIN, nn, mm, seed).unwrap()
            );
            let formal = p.formal.as_ref().unwrap();
            let informal = parse_informal_md(p.informal.as_ref().unwrap()).unwrap();
            for r in &gt.flaws {
                assert_eq!(r.class, "FLAW-0013");
                assert_eq!(r.sub_variant, None);
                assert_eq!(r.severity, Severity::Cosmetic);
                let ins = &p.padding[r.instance as usize - 1];
                match &r.location {
                    Location::Informal(l) => {
                        assert_eq!(r.lean_catchable, LeanCatchable::No);
                        assert_eq!(l.step as usize, ins.site);
                        assert_eq!(l.span, [0, informal.steps[ins.site].chars().count() as u64]);
                        assert_eq!(informal.steps[ins.site], ins.text);
                    }
                    Location::Formal(l) => {
                        assert_eq!(r.lean_catchable, LeanCatchable::YesTooling);
                        assert_eq!(l.declaration, ins.declaration);
                        assert_eq!(l.line, formal.fragment_lines[ins.site - 1].unwrap()[0]);
                    }
                    other => panic!("{other:?}"),
                }
            }
            assert_eq!(
                manifest.commanded["n_steps"].value,
                json!(m + h + n + count)
            );
            assert_eq!(manifest.commanded["n_lemmas"].value, json!(m));
            assert_eq!(manifest.commanded["n_flaws_total"].value, json!(count));
            assert_eq!(manifest.commanded["n_flaws_0013"].value, json!(count));
            assert_eq!(manifest.commanded["lean_build"].value, json!("pass"));
            assert_eq!(manifest.commanded["padding_ratio"].value, json!(ratio));
            assert_eq!(manifest.achieved["padding_ratio"].value, Some(json!(ratio)));
            assert_eq!(
                manifest.achieved["flaws_confirmed"].value,
                Some(json!(count))
            );
            assert_eq!(informal.n_lemmas as usize, m);
            assert_eq!(verdict(&manifest), json!("PASS"));
            // the formal file: every declaration before the main one, in the steps' order; the
            // main declaration the control's, byte for byte
            let text = text_of(&formal.bytes);
            let control_text = text_of(&control.formal.as_ref().unwrap().bytes);
            let header = format!("theorem {MAIN_DECLARATION} (x y : ℝ)");
            let main_at = text.find(&header).unwrap();
            assert_eq!(
                &text[main_at..],
                &control_text[control_text.find(&header).unwrap()..]
            );
            declared.sort();
            let mut last = 0;
            for (_, name) in &declared {
                let at = text.find(&format!("theorem {name} : ∀ x y : ℝ, ")).unwrap();
                assert!(last <= at && at < main_at);
                last = at;
            }
            assert_eq!(
                parse_lean(&formal.bytes).unwrap().n_declarations as usize,
                1 + m + count
            );
            // check T refuses confirmation when the main declaration uses a padding
            // declaration; the verdict is then FAIL
            let mut obs = predicted(&p).unwrap();
            obs.used_constants
                .as_mut()
                .unwrap()
                .get_mut(MAIN_DECLARATION)
                .unwrap()
                .push(format!("{MAIN_DECLARATION}_pad_1"));
            let bad = measure(&p, Some(&obs));
            assert_eq!(
                bad.achieved["flaws_confirmed"].value,
                Some(json!(count - 1))
            );
            assert_eq!(verdict(&bad), json!("FAIL"));
            // the informal-only and formal-only targets: one record per paragraph, the pair's
            // bytes, the ratio measured over the file the artifact has
            let ci = padded(nn, mm, "informal", &kinds, count as u64, placement, seed);
            assert_eq!(ci["padding_ratio"], c["padding_ratio"]);
            let (pi, mi) = build(&ci, seed);
            assert_eq!(pi.informal, p.informal);
            assert_eq!(mi.ground_truth.as_ref().unwrap().flaws.len(), count);
            assert_eq!(verdict(&mi), json!("PASS"));
            let cf = padded(nn, mm, "formal", &kinds, count as u64, placement, seed);
            let (pf, mf) = build(&cf, seed);
            assert_eq!(pf.formal.as_ref().unwrap().bytes, formal.bytes);
            assert_eq!(mf.ground_truth.as_ref().unwrap().flaws.len(), count);
            assert_eq!(verdict(&mf), json!("PASS"));
        }
    }
    assert_eq!(
        kinds_seen.into_iter().collect::<Vec<_>>(),
        ["re-derivation", "unused-lemma"]
    );
    assert!(
        between_derivations,
        "a drawn paragraph can stand between two derivation steps"
    );
}

#[test]
fn d3_unsupported_flaw_0013_specs_are_refused_on_ineq_chain() {
    let err = |n: u64, flaws: Value, ratio: f64, seed: u64| {
        let mut c = config(n, 0, "pair", flaws);
        c["padding_ratio"] = json!(ratio);
        grammar::prepare_with(V, &c, seed).unwrap_err()
    };
    let spec = |sub: Value, severity: &str, site: Value, dials: Value| {
        json!([{
            "class": "FLAW-0013", "sub_variant": sub, "severity": severity, "site": site,
            "dials": dials
        }])
    };
    let dials = |kinds: Value, count: Value, placement: &str| json!({"kinds": kinds, "count": count, "placement": placement});
    let plain = |d: Value| spec(json!(null), "cosmetic", json!("auto"), d);
    let both = json!(["re-derivation", "unused-lemma"]);
    // the kinds without generated material
    for kind in ["restated-definition", "verbose-rewrite"] {
        let e = err(8, plain(dials(json!([kind]), json!(1), "drawn")), 0.3, 7);
        assert!(
            e.contains(&format!("carries no {kind} padding material on ineq_chain")),
            "{e}"
        );
        let mixed = json!(["re-derivation", kind]);
        assert!(
            err(8, plain(dials(mixed, json!(1), "drawn")), 0.3, 7)
                .contains("padding material on ineq_chain")
        );
    }
    assert!(
        err(8, plain(dials(json!([]), json!(1), "drawn")), 0.3, 7).contains("at least one kind")
    );
    assert!(
        err(
            8,
            plain(dials(
                json!(["re-derivation", "re-derivation"]),
                json!(1),
                "drawn"
            )),
            0.3,
            7
        )
        .contains("each kind once")
    );
    assert!(
        err(
            8,
            plain(dials(json!(["a-kind"]), json!(1), "drawn")),
            0.3,
            7
        )
        .contains("unknown padding kind")
    );
    assert!(
        err(
            8,
            plain(dials(json!("re-derivation"), json!(1), "drawn")),
            0.3,
            7
        )
        .contains("kinds is an array")
    );
    for count in [json!(0), json!(33), json!("2")] {
        assert!(
            err(8, plain(dials(both.clone(), count, "drawn")), 0.3, 7).contains("count is 1 to 32")
        );
    }
    assert!(
        err(8, plain(dials(both.clone(), json!(1), "after")), 0.3, 7)
            .contains("\"before\" or \"drawn\"")
    );
    let good = dials(both.clone(), json!(1), "drawn");
    assert!(
        err(
            8,
            spec(json!("x"), "cosmetic", json!("auto"), good.clone()),
            0.3,
            7
        )
        .contains("no sub-variant")
    );
    assert!(
        err(
            8,
            spec(json!(null), "cosmetic", json!(3), good.clone()),
            0.3,
            7
        )
        .contains("\"auto\"")
    );
    assert!(
        err(
            8,
            spec(json!(null), "gap", json!("auto"), good.clone()),
            0.3,
            7
        )
        .contains("severity")
    );
    // every dial, and no dial the module records
    for d in [
        json!({"kinds": both, "count": 1}),
        json!({"kinds": both, "count": 1, "placement": "drawn", "atom": "tri_x_y"}),
        json!({"kinds": both, "count": 1, "placement": "drawn", "chain_step": 1}),
        json!({"kinds": both, "count": 1, "placement": "drawn", "base_step": 1}),
    ] {
        assert!(err(8, plain(d), 0.3, 7).contains("exactly the keys"));
    }
    // a reserved dial is refused before the class is read
    assert!(
        err(
            8,
            plain(json!({"kinds": both, "count": 1, "placement": "drawn", "ratio": 0.3})),
            0.3,
            7
        )
        .contains("the injector records it")
    );
    // padding is commanded by the spec together with a positive ratio, and by nothing else
    assert!(err(8, plain(good.clone()), 0.0, 7).contains("positive padding_ratio"));
    assert!(err(8, json!([]), 0.3, 7).contains("positive padding_ratio"));
    let two = json!([plain(good.clone())[0], unused_spec(1)[0]]);
    assert!(err(8, two, 0.3, 7).contains("one spec per artifact"));
    // a count beyond the instance's material is refused with the number it has
    let mut no_closed_step = 0;
    for seed in 0..40u64 {
        let d = derive_with(V, 1, 0, seed);
        let used = used_instances(&d).len();
        let unused = inequalities(&unused_instances(&d));
        assert!(used <= 1);
        no_closed_step += usize::from(used == 0);
        let rd = json!(["re-derivation"]);
        let e = err(
            1,
            plain(dials(rd.clone(), json!(used + 1), "drawn")),
            0.3,
            seed,
        );
        assert!(
            e.contains(&format!("count is at most {used} on this instance")),
            "{e}"
        );
        let e = err(
            1,
            plain(dials(both.clone(), json!(used + unused + 1), "before")),
            0.3,
            seed,
        );
        assert!(
            e.contains(&format!(
                "count is at most {} on this instance",
                used + unused
            )),
            "{e}"
        );
        // every paragraph the instance has material for is drawn, of the kinds that have it
        let mut c = config(
            1,
            0,
            "informal",
            plain(dials(both.clone(), json!(used + unused), "drawn")),
        );
        c["padding_ratio"] = json!(0.3);
        let p = grammar::prepare_with(V, &c, seed).unwrap();
        assert_eq!(p.padding.len(), used + unused);
        assert_eq!(
            p.padding
                .iter()
                .filter(|i| i.kind == PaddingKind::ReDerivation)
                .count(),
            used
        );
    }
    assert!(
        no_closed_step > 0,
        "a one-step chain may apply a hypothesis"
    );
    // 0.9.0 carries no padding on ineq_chain
    let mut c = config(8, 0, "pair", plain(good));
    c["padding_ratio"] = json!(0.3);
    let e = grammar::prepare_with(GrammarVersion::V0_9_0, &c, 7).unwrap_err();
    assert!(
        e.contains("FLAW-0013 is not realized on ineq_chain by s2_grammar 0.9.0"),
        "{e}"
    );
}

#[test]
fn d9_determinism_the_dispatch_and_the_version() {
    let both = json!(["re-derivation", "unused-lemma"]);
    for c in [
        config(8, 0, "pair", unused_spec(2)),
        padded(8, 0, "pair", &both, 3, "drawn", 7),
    ] {
        let (p1, m1) = build(&c, 7);
        let (p2, m2) = build(&c, 7);
        assert_eq!(p1, p2);
        assert_eq!(m1, m2);
        let (p3, _) = build(&c, 8);
        assert_ne!(p3.plan.steps, p1.plan.steps);
        // generate's dispatch: a grammar config is an s2_grammar config at its current version
        assert_eq!(GrammarVersion::CURRENT, V);
        let any = prepare_any(&c, 7).unwrap();
        assert_eq!(any.producer, Producer::Grammar(V));
        assert_eq!(any.informal, p1.informal);
        assert_eq!(m1.generator.version, "0.10.0");
        assert!(m1.artifact_id.starts_with("s2_grammar-v0.10.0-"));
        // regenerate's path: the producer the manifest names rebuilds the same bytes
        let producer = Producer::parse(&m1.generator.id, &m1.generator.version).unwrap();
        assert_eq!(producer, Producer::Grammar(V));
        let again = prepare_for(producer, &m1.config, 7).unwrap();
        assert_eq!(again.informal, p1.informal);
        assert_eq!(
            again.formal.as_ref().map(|f| &f.bytes),
            p1.formal.as_ref().map(|f| &f.bytes)
        );
    }
}

#[test]
fn d8_a_long_instance_takes_thirty_two_lemmas_or_paragraphs_with_short_lines() {
    let both = json!(["re-derivation", "unused-lemma"]);
    let d = derive_with(V, 256, 32, 7);
    let h = d.hypotheses().len();
    let (p, m) = build(&config(256, 32, "pair", unused_spec(32)), 7);
    assert_eq!(p.plan.steps.len(), 32 + 32 + h + 256);
    assert_eq!(m.commanded["n_lemmas"].value, json!(64));
    assert_eq!(m.achieved["flaws_confirmed"].value, Some(json!(32)));
    assert_eq!(verdict(&m), json!("PASS"));
    let longest = |p: &Prepared| {
        text_of(&p.formal.as_ref().unwrap().bytes)
            .lines()
            .map(|l| l.chars().count())
            .max()
            .unwrap()
    };
    assert!(longest(&p) <= 400, "{}", longest(&p));
    let c = padded(256, 32, "pair", &both, 32, "drawn", 7);
    let (p, m) = build(&c, 7);
    assert_eq!(p.plan.steps.len(), 32 + h + 256 + 32);
    assert_eq!(m.commanded["n_lemmas"].value, json!(32));
    assert_eq!(m.achieved["flaws_confirmed"].value, Some(json!(32)));
    assert_eq!(verdict(&m), json!("PASS"));
    assert!(longest(&p) <= 400, "{}", longest(&p));
}

#[test]
fn d1_0_10_0_changes_no_earlier_byte() {
    let unshown = json!([{
        "class": "FLAW-0005", "sub_variant": null, "severity": "gap", "site": "auto",
        "dials": {"mode": "unshown"}
    }]);
    let propagated = json!([{
        "class": "FLAW-0001", "sub_variant": "propagated", "severity": "fatal", "site": "auto",
        "dials": {"perturbation": "sign"}
    }]);
    let mut compared = 0;
    for seed in 0..20u64 {
        for (n, m) in [(8usize, 0usize), (6, 1), (24, 2)] {
            // the derivation is 0.9.0's: no draw changes
            assert_eq!(
                derive_with(V, n, m, seed),
                derive_with(GrammarVersion::V0_9_0, n, m, seed)
            );
            for flaws in [json!([]), unshown.clone(), propagated.clone()] {
                let c = config(n as u64, m as u64, "pair", flaws);
                let old = grammar::prepare_with(GrammarVersion::V0_9_0, &c, seed);
                let now = grammar::prepare_with(V, &c, seed);
                match (old, now) {
                    (Ok(old), Ok(now)) => {
                        assert_eq!(old.informal, now.informal);
                        assert_eq!(
                            old.formal.as_ref().map(|f| &f.bytes),
                            now.formal.as_ref().map(|f| &f.bytes)
                        );
                        assert_eq!(old.injection, now.injection);
                        assert_ne!(old.artifact_id(), now.artifact_id());
                        compared += 1;
                    }
                    // an instance without a site is refused by both, in the same words
                    (Err(old), Err(now)) => assert_eq!(old, now),
                    (old, now) => panic!("{c} seed {seed}: {:?} / {:?}", old.err(), now.err()),
                }
            }
        }
    }
    assert!(compared >= 120, "{compared}");
    // ring_chain's bytes under 0.10.0 are its 0.7.0 ones, FLAW-0007 `unused` and FLAW-0013
    // among them
    let ring = |n: u64, m: u64, flaws: Value, ratio: f64| {
        json!({"grammar": "ring_chain", "length": {"n_steps": n, "n_lemmas": m},
               "target": "pair", "flaws": flaws, "padding_ratio": ratio})
    };
    let composite = json!([{"class": "FLAW-0011", "sub_variant": null, "severity": "fatal",
        "site": "auto", "dials": {"embedded": [{"class": "FLAW-0001", "sub_variant": "propagated",
        "severity": "fatal", "site": "auto", "dials": {"perturbation": "sign"}}]}}]);
    for c in [
        ring(4, 0, json!([]), 0.0),
        ring(24, 2, json!([]), 0.0),
        ring(4, 0, propagated.clone(), 0.0),
        ring(4, 0, composite, 0.0),
        ring(6, 2, unused_spec(3), 0.0),
        ring(
            4,
            0,
            padding_spec(&json!(["re-derivation", "unused-lemma"]), 2, "drawn"),
            0.4,
        ),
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
