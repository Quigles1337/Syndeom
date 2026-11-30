//! The goldens (ADR-0011 D10): for every seed, the control (where the statement is true) and the
//! FLAWS.md example's flawed artifact, informal and formal, and from the 0.2.0 seeds the pair too;
//! for the grammar `ring_chain` (`s2_grammar` 0.1.0), the controls at two lengths and FLAW-0001,
//! (0.2.0) the short control, FLAW-0007 `unused` and FLAW-0013, (0.3.0) the control with one
//! lemma and FLAW-0009 `axiom` with `truth` true and false, (0.4.0) the short control and
//! FLAW-0010 `a` with `claim` true, (0.5.0) the control with one lemma and FLAW-0003 `cycle`,
//! (0.6.0) the short control and FLAW-0004 `routine-true`, and (0.7.0) the short control and
//! FLAW-0011, the composite of one FLAW-0001 `propagated` `sign` instance; for the grammar
//! `ineq_chain` (`s2_grammar` 0.8.0), the controls at two lengths and FLAW-0001 `propagated` and
//! `local` with the `sign` perturbation, (0.9.0) the controls at two lengths with their
//! hypothesis atoms, FLAW-0005 `unshown` and FLAW-0001 `propagated` under assumptions, and
//! (0.10.0) the short control, FLAW-0007 `unused` and FLAW-0013.
//! Each case directory holds `case.json` (the config, the seed, the engine commit, the toolchain
//! and the harness observation measured at implementation) and the exact bytes: `proof.md` or
//! `Proof.lean`, and `manifest.json`. The test regenerates every case without Lean, from the
//! recorded observation, under the producer version its manifest names (ADR-0011 *Amendments*,
//! Al's ruling 5 on PR 26: the 0.1.0 goldens stay regenerable under the version they name), and
//! compares bytes. If the engine ever disagrees with a golden, the engine is wrong until proven
//! otherwise.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use syndeom_generate::harness::Observation;
use syndeom_generate::prepare_for;
use syndeom_generate::template::{Producer, assemble};
use syndeom_manifest::{Toolchain, content_hash, to_disk_json};

/// The 0.1.0 goldens: each seed's control and FLAWS.md example, informal and formal (Session 40).
const GOLDENS_0_1_0: u64 = 12;
/// The 0.2.0 goldens (Session 41): the true seed's control (informal, formal) and every new
/// seed's FLAWS.md example (informal, formal, pair), regenerated at `c899b073…` after Al's
/// rulings on PR 27 so that they share one engine commit.
const GOLDENS_0_2_0: u64 = 14;
/// The 0.3.0 goldens (Session 42): the `n_lt_two_pow` control (informal, formal), FLAW-0009
/// `axiom` with `truth` true and false (formal, pair each) and FLAW-0007 `unused` (informal,
/// formal, pair), produced at the implementation commit `5a313ddf…` from two byte-identical runs.
const GOLDENS_0_3_0: u64 = 9;
/// The 0.4.0 goldens (Session 43): the `sqrt2_irrational` control (informal, formal), the
/// lightly padded control (FLAW-0013, one re-derivation at a drawn position) and the FLAWS.md
/// FLAW-0013 example (every paragraph of the seed's material before the argument), each as
/// informal, formal and pair, produced at the implementation commit `b54e2f16…` from two
/// byte-identical runs.
const GOLDENS_0_4_0: u64 = 8;
/// The 0.5.0 goldens (Session 44): FLAW-0004 `routine-true` on `sqrt2_irrational` (the hedge
/// drawn, the justification deleted, the proof of `hp` omitted; informal and pair, the formal
/// target being refused) and FLAW-0011 as a commanded composite of one gap instance,
/// `continuity_is_not_uniform`'s FLAW-0002 `forall-exists` (informal and pair), regenerated at
/// `1c0c5fcd…` after Al's rulings 2 and 3 on PR 30 so that they name one engine commit.
const GOLDENS_0_5_0: u64 = 4;
/// The 0.6.0 goldens (Session 45): FLAW-0010 `a` `journal` on `sqrt2_irrational` (the fictional
/// reference drawn and prefixed to the bare claim of step 3; informal and pair, the formal
/// target being refused) and the `bounded_monotone_converges` seed's control (informal, formal),
/// FLAW-0003 `direct` `restated-goal` and `contrapositive` (informal, formal, pair each) and
/// FLAW-0003 `cycle` (informal and pair, the formal target being refused), produced at the
/// implementation commit `ef41a10c…` from two byte-identical runs.
const GOLDENS_0_6_0: u64 = 12;
/// The 0.7.0 goldens (Session 46): the `bolzano_weierstrass` seed's control (informal, formal)
/// and FLAW-0008 for each of D5's five transformations (pair only, the informal and formal
/// targets being refused) and, on `bounded_continuous_sup`, FLAW-0012 (informal, formal, pair),
/// produced at the implementation commit `6dba3615…` from two byte-identical runs.
const GOLDENS_0_7_0: u64 = 10;
/// The `s2_grammar` 0.1.0 goldens (Session 47): on the grammar `ring_chain`, the control at the
/// short length (`n_steps` 4, `n_lemmas` 0) and at the long length (24, 2), informal and formal,
/// and FLAW-0001 `propagated` and `local` with the `sign` perturbation at the short length
/// (informal, formal, pair each), produced at the implementation commit `25ad34fe…` from two
/// byte-identical runs.
const GOLDENS_GRAMMAR_0_1_0: u64 = 10;
/// The `s2_grammar` 0.2.0 goldens (Session 48): on `ring_chain` at the short length, the
/// control (informal, formal — so that the flawed cases' truth reference names a golden),
/// FLAW-0007 `unused` with two generated lemmas (informal, formal, pair) and FLAW-0013 with two
/// drawn paragraphs of the kinds `re-derivation` and `unused-lemma` (informal, formal, pair),
/// produced at the implementation commit `de6965c5…` from two byte-identical runs.
const GOLDENS_GRAMMAR_0_2_0: u64 = 8;
/// The `s2_grammar` 0.3.0 goldens (Session 49): on `ring_chain` at the short length with one
/// lemma (`n_steps` 4, `n_lemmas` 1), the control (informal, formal — the flawed cases' truth
/// reference names the formal one) and FLAW-0009 `axiom` with `truth` true (gap: the cited
/// lemma's declaration replaced by an axiom of the same identity) and false (fatal: an axiom of
/// a false identity, used ex falso at the citing step), formal and pair each, produced at the
/// implementation commit `d3c3851b…` from two byte-identical runs.
const GOLDENS_GRAMMAR_0_3_0: u64 = 6;
/// The `s2_grammar` 0.4.0 goldens (Session 50): on `ring_chain` at the short length (`n_steps`
/// 4, `n_lemmas` 0), the control (informal, formal — the flawed cases' truth reference names
/// the formal one; the bytes the 0.2.0 short control's) and FLAW-0010 `a` with `claim` true and
/// `shape` journal (gap: a ring-closed step's justification replaced by a fictional reference
/// from the template's lexicon; informal and pair, the formal target being refused), produced
/// at the implementation commit `a1d524ae…` from two byte-identical runs.
const GOLDENS_GRAMMAR_0_4_0: u64 = 4;
/// The `s2_grammar` 0.5.0 goldens (Session 51): on `ring_chain` at the short length with one
/// lemma (`n_steps` 4, `n_lemmas` 1), the control (informal, formal — the flawed cases' truth
/// reference names the formal one; the bytes the 0.3.0 control's) and FLAW-0003 `cycle` with
/// `cycle_length` 2 (fatal: the cited lemma's closing note replaced by a citation of the
/// theorem, the chain step citing the lemma unchanged; informal and pair, the formal target
/// being refused), produced at the implementation commit `c6b24094…` from two byte-identical
/// runs.
const GOLDENS_GRAMMAR_0_5_0: u64 = 4;
/// The `s2_grammar` 0.6.0 goldens (Session 52): on `ring_chain` at the short length (`n_steps`
/// 4, `n_lemmas` 0), the control (informal, formal — the flawed cases' truth reference names
/// the formal one; the bytes the 0.1.0 short control's) and FLAW-0004 `routine-true` (cosmetic:
/// a ring-closed step's justification deleted and a drawn hedge prefixed to the bare claim, the
/// `calc` line's tactic omitted with the `by` kept; informal and pair, the formal target being
/// refused), produced at the implementation commit `bc093c4b…` from two byte-identical runs.
const GOLDENS_GRAMMAR_0_6_0: u64 = 4;
/// The `s2_grammar` 0.7.0 goldens (Session 53): on `ring_chain` at the short length (`n_steps`
/// 4, `n_lemmas` 0), the control (informal, formal — the composite's truth reference names the
/// formal one; the bytes the 0.1.0 short control's) and FLAW-0011, the composite embedding one
/// FLAW-0001 `propagated` `sign` instance (fatal: the proof files the 0.1.0 FLAW-0001
/// `propagated` golden's, the composite's records at the statement; informal, formal, pair),
/// produced at the implementation commit `97c6cc6c…` from two byte-identical runs.
const GOLDENS_GRAMMAR_0_7_0: u64 = 5;
/// The `s2_grammar` 0.8.0 goldens (Session 54): on the second grammar, `ineq_chain`, the control
/// at the short length (`n_steps` 4, `n_lemmas` 0) and at a long one (24, 2), informal and formal
/// (the flawed cases' truth reference names the short formal control), and FLAW-0001
/// `propagated` and `local` with the `sign` perturbation at the short length, informal, formal and
/// pair, produced at the implementation commit `677c8165…` from two byte-identical runs.
const GOLDENS_GRAMMAR_0_8_0: u64 = 10;
/// The `s2_grammar` 0.9.0 goldens (Session 56): on `ineq_chain`, the control at a short length
/// (`n_steps` 8, `n_lemmas` 0) and at a long one (24, 2), informal and formal — both carry the
/// hypothesis atoms: three assumptions in the binders and two derivation steps before the chain
/// (the flawed cases' truth reference names the short formal control) — FLAW-0005 `unshown` at
/// the short length (gap: the step deriving `0 ≤ x + y` and its `have` line removed, the two
/// steps that apply `abs_of_nonneg` to it unchanged; informal, formal, pair) and FLAW-0001
/// `propagated` with the `sign` perturbation at the short length (its witness a point where the
/// assumptions hold; informal, formal, pair), produced at the implementation commit
/// `e3c4fa6e…` from two byte-identical runs.
const GOLDENS_GRAMMAR_0_9_0: u64 = 10;
/// The `s2_grammar` 0.10.0 goldens (Session 57): on `ineq_chain` at the short length (`n_steps`
/// 8, `n_lemmas` 0), the control (informal, formal — the flawed cases' truth reference names
/// the formal one; the proof bytes the 0.9.0 short control's), FLAW-0007 `unused` with two
/// lemmas, each stating an atom instance the chain does not use (cosmetic; informal, formal,
/// pair) and FLAW-0013 with five drawn paragraphs, four of the kind `re-derivation` and one of
/// the kind `unused-lemma` (cosmetic; informal, formal, pair), produced at the implementation
/// commit `5774fed7…` from two byte-identical runs.
const GOLDENS_GRAMMAR_0_10_0: u64 = 8;

fn dirs(path: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(path)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    v.sort();
    v
}

#[test]
fn d10_goldens_regenerate_byte_for_byte_under_the_version_they_name() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/goldens");
    let mut by_version: BTreeMap<String, u64> = BTreeMap::new();
    for seed_dir in dirs(&root) {
        for case_dir in dirs(&seed_dir) {
            let case: Value =
                serde_json::from_slice(&fs::read(case_dir.join("case.json")).unwrap()).unwrap();
            let recorded: Value =
                serde_json::from_slice(&fs::read(case_dir.join("manifest.json")).unwrap()).unwrap();
            // the producer and version the manifest names select the code that regenerates it
            // (ADR-0011 D1: two producers behind one interface, each with its own versions)
            let producer = Producer::parse(
                recorded["generator"]["id"].as_str().unwrap(),
                recorded["generator"]["version"].as_str().unwrap(),
            )
            .unwrap_or_else(|| panic!("{case_dir:?} names an unknown producer version"));
            let p = prepare_for(producer, &case["config"], case["seed"].as_u64().unwrap())
                .unwrap_or_else(|e| panic!("{case_dir:?}: {e}"));
            let toolchain: Option<Toolchain> =
                serde_json::from_value(case["toolchain"].clone()).unwrap();
            let observation: Option<Observation> =
                serde_json::from_value(case["observation"].clone()).unwrap();
            let manifest = assemble(
                &p,
                case["engine_commit"].as_str().unwrap(),
                toolchain,
                observation.as_ref(),
            )
            .unwrap_or_else(|e| panic!("{case_dir:?}: {e}"));
            let expect = |name: &str, got: Option<Vec<u8>>| {
                let path = case_dir.join(name);
                match got {
                    Some(bytes) => assert_eq!(fs::read(&path).unwrap(), bytes, "{path:?}"),
                    None => assert!(!path.exists(), "{path:?} should not exist"),
                }
            };
            expect("proof.md", p.informal.clone());
            expect("Proof.lean", p.formal.as_ref().map(|f| f.bytes.clone()));
            expect(
                "manifest.json",
                Some(to_disk_json(&manifest).unwrap().into_bytes()),
            );
            // the manifest pins the golden proof bytes by content_hash
            if let Some(b) = &p.informal {
                let f = manifest.artifact.files.informal.as_ref().unwrap();
                assert_eq!(f.content_hash, content_hash(b));
            }
            if let Some(f) = &p.formal {
                let r = manifest.artifact.files.formal.as_ref().unwrap();
                assert_eq!(r.content_hash, content_hash(&f.bytes));
            }
            *by_version
                .entry(format!("{} {}", producer.id(), producer.version()))
                .or_default() += 1;
        }
    }
    let count = |key: &str| by_version.get(key).copied().unwrap_or(0);
    assert_eq!(
        count("s2_template 0.1.0"),
        GOLDENS_0_1_0,
        "the 0.1.0 goldens"
    );
    assert_eq!(
        count("s2_template 0.2.0"),
        GOLDENS_0_2_0,
        "the 0.2.0 goldens"
    );
    assert_eq!(
        count("s2_template 0.3.0"),
        GOLDENS_0_3_0,
        "the 0.3.0 goldens"
    );
    assert_eq!(
        count("s2_template 0.4.0"),
        GOLDENS_0_4_0,
        "the 0.4.0 goldens"
    );
    assert_eq!(
        count("s2_template 0.5.0"),
        GOLDENS_0_5_0,
        "the 0.5.0 goldens"
    );
    assert_eq!(
        count("s2_template 0.6.0"),
        GOLDENS_0_6_0,
        "the 0.6.0 goldens"
    );
    assert_eq!(
        count("s2_template 0.7.0"),
        GOLDENS_0_7_0,
        "the 0.7.0 goldens"
    );
    assert_eq!(
        count("s2_grammar 0.1.0"),
        GOLDENS_GRAMMAR_0_1_0,
        "the s2_grammar 0.1.0 goldens"
    );
    assert_eq!(
        count("s2_grammar 0.2.0"),
        GOLDENS_GRAMMAR_0_2_0,
        "the s2_grammar 0.2.0 goldens"
    );
    assert_eq!(
        count("s2_grammar 0.3.0"),
        GOLDENS_GRAMMAR_0_3_0,
        "the s2_grammar 0.3.0 goldens"
    );
    assert_eq!(
        count("s2_grammar 0.4.0"),
        GOLDENS_GRAMMAR_0_4_0,
        "the s2_grammar 0.4.0 goldens"
    );
    assert_eq!(
        count("s2_grammar 0.5.0"),
        GOLDENS_GRAMMAR_0_5_0,
        "the s2_grammar 0.5.0 goldens"
    );
    assert_eq!(
        count("s2_grammar 0.6.0"),
        GOLDENS_GRAMMAR_0_6_0,
        "the s2_grammar 0.6.0 goldens"
    );
    assert_eq!(
        count("s2_grammar 0.7.0"),
        GOLDENS_GRAMMAR_0_7_0,
        "the s2_grammar 0.7.0 goldens"
    );
    assert_eq!(
        count("s2_grammar 0.8.0"),
        GOLDENS_GRAMMAR_0_8_0,
        "the s2_grammar 0.8.0 goldens"
    );
    assert_eq!(
        count("s2_grammar 0.9.0"),
        GOLDENS_GRAMMAR_0_9_0,
        "the s2_grammar 0.9.0 goldens"
    );
    assert_eq!(
        count("s2_grammar 0.10.0"),
        GOLDENS_GRAMMAR_0_10_0,
        "the s2_grammar 0.10.0 goldens"
    );
}
