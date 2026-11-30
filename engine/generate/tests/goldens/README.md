# Goldens for `s2_template` and `s2_grammar` (ADR-0011 D10)

There are 138 cases: 12 of `s2_template` 0.1.0 (Session 40), 14 of 0.2.0 (Session 41), 9 of
0.3.0 (Session 42), 8 of 0.4.0 (Session 43), 4 of 0.5.0 (Session 44), 12 of 0.6.0 (Session 45)
and 10 of 0.7.0 (Session 46); and 10 of `s2_grammar` 0.1.0 (Session 47), 8 of 0.2.0
(Session 48), 6 of 0.3.0 (Session 49), 4 of 0.4.0 (Session 50), 4 of 0.5.0 (Session 51), 4 of
0.6.0 (Session 52), 5 of 0.7.0 (Session 53), 10 of 0.8.0 (Session 54; the grammar
`ineq_chain`, under `ineq_chain/`), 10 of 0.9.0 (Session 56; `ineq_chain`'s hypothesis atoms
and FLAW-0005, under `ineq_chain/`) and 8 of 0.10.0 (Session 57; FLAW-0007 `unused` and
FLAW-0013 on `ineq_chain`, under `ineq_chain/`). All use seed 7. Each case directory holds:
- `case.json`: the config, the seed, the engine commit, the toolchain, and the harness
  observation;
- the exact bytes: `proof.md` or `Proof.lean` (both for a pair), and `manifest.json`.

`tests/goldens.rs` regenerates each case without Lean, from the recorded observation, under the
producer and version its `manifest.json` names (Al's ruling 5 on PR 26: the 0.1.0 goldens stay
regenerable under the version they name; `s2_grammar` cases under that producer), and compares
the bytes. No golden is rewritten except
under a ruling that says so.

## 0.1.0 (Session 40, 2026-10-28)

Each seed's control and, where FLAWS.md 0.1.0 gives an example, the flawed artifact, each as an
informal and as a formal artifact. The counts are per record (no case is a pair).

| Seed | Cases |
|---|---|
| `nat_le_sq` | control |
| `sq_plus_one_ge_two_x` | control; FLAW-0001 `propagated` (fatal); FLAW-0001 `local` (repairable) |
| `n_sq_mod_four` | control; FLAW-0014 gap (the odd case omitted; the claim holds there) |

**Provenance:**
- The proof text is hand-authored seed material (`seeds/*.json`).
- The formal files were first written by hand as Lean probes and compiled before the crate
  existed (`analysis/s2-generate-1/evidence/lean-probe/`).
  - The three flawed formal goldens are byte-identical to their probes.
  - The two faithful probes are their goldens followed by the probe's own
    `\n#print axioms <main>\n` tail (Al's ruling 6 on PR 26 corrected this record).
  - The `nat_le_sq` control is checked instead by the D8 writer test against Golden B.
- The files and manifests were produced by `syndeom-generate generate --dry-run` at engine
  commit `21f83594a22d514bb9cdb1ec0261f659e7d1f4b9`. The Lean harness ran then, one process at a
  time, and each `observation` is what it measured: exit code, first error line, and axioms.
- Every case's fidelity verdict is PASS. The three flawed formal cases fail at line 6, which is
  the site's fragment (check K).

## 0.2.0 (Session 41, 2026-10-28)

The true seed's control (informal, formal) and every new seed's FLAWS.md example as an informal,
a formal and a pair artifact. The counts are per instance: a pair's two records share
`instance: 1`, and `n_flaws_total` is 1 (Al's ruling 3 on PR 26 and the owner note of 2026-10-28).

| Seed | Cases | Statement |
|---|---|---|
| `continuity_is_not_uniform` | control (informal, formal); FLAW-0002 `forall-exists` gap (informal, formal, pair) | true |
| `x_over_abs_x` | FLAW-0014 `holds: false` fatal (informal, formal, pair) | false: no control |
| `rolle_abs` | FLAW-0005 `violated` fatal (informal, formal, pair) | false: no control |
| `horses` | FLAW-0006 `step-above-base` fatal (informal, formal, pair) | false: no control |

**Provenance:**
- The proof text is hand-authored seed material (`seeds/*.json`). A seed whose statement is false
  carries the convincing argument as its only argument, with its counterexample; the witness
  module proves the negation.
- The formal files were first written by hand as Lean probes and compiled before the seed records
  were written, one process at a time (`analysis/s2-generate-2/evidence/lean-probe/`):
  - the eight flawed formal and pair goldens are byte-identical to their probes;
  - the faithful probe of `continuity_is_not_uniform` is its control golden followed by the
    probe's own `\n#print axioms <main>\n` tail.
- The files and manifests were first produced at engine commit `af28cc96…` and then, by Al's
  rulings of 2026-10-28 on PR 27, **regenerated at engine commit
  `c899b0732db8b7a1a104822772a428f534a651cd`**, the commit that relabels the horses record's
  `mode` from `shift-index` to the new D5 value `step-above-base` (`failing_case: "n + 1 = 2"`
  kept). Two separate runs of `syndeom-generate generate --dry-run` at that commit produced
  byte-identical outputs for all 14 cases (`analysis/s2-generate-2/evidence/goldens-regeneration-report.json`),
  with the running binary's compiled input hashes verified against the commit before each run.
  The horses proof bytes did not change; its manifests, config hashes and artifact ids did. The
  other eleven cases differ from the first production only in the engine commit they name.
- Every case's fidelity verdict is PASS. The flawed formal and pair cases fail at the site's
  fragment (check K): line 6 (`continuity_is_not_uniform`, the swapped `obtain`), line 4
  (`x_over_abs_x`, the `cases` with the `eq` alternative missing), line 7 (`rolle_abs`, the Rolle
  application whose differentiability argument fails) and line 20 (`horses`, the overlap claimed
  non-empty, which `omega` refuses without `2 ≤ m`). The control's audit prints
  `[propext, Classical.choice, Quot.sound]`.

## 0.3.0 (Session 42, 2026-10-28)

The seed's control (informal, formal), FLAW-0009 `axiom` with `truth` true and false (formal and
pair each: FLAW-0009 is formal-only, so a pair carries one record and the informal file is the
faithful one), and FLAW-0007 `unused` (informal, formal, pair). The flawed formal files build:
these are the tooling-caught classes, confirmed by check T from the audit tail's used-constants
listing (FLAW-0007) and `#print axioms` (FLAW-0009).

| Seed | Cases | Statement |
|---|---|---|
| `n_lt_two_pow` | control (informal, formal); FLAW-0009 `axiom` `truth: true` gap (formal, pair); FLAW-0009 `axiom` `truth: false` fatal (formal, pair); FLAW-0007 `unused` cosmetic (informal, formal, pair) | true |

**Provenance:**
- The proof text is hand-authored seed material (`seeds/n_lt_two_pow.json`): Lemma 1 (`n < 2 ^ n`,
  by induction) and the conclusion; the FLAW-0009 materials replace Lemma 1's declaration by an
  `axiom` — of the same statement (`truth: true`), or of the false lemma `n + 1 < 2 ^ n` with the
  conclusion adapted (`truth: false`; the witness module proves the negation); the FLAW-0007
  material inserts Lemma 2 (`n ≤ n ^ 2`, proved, cited nowhere).
- The formal files were first written by hand as Lean probes and compiled before the seed record
  was written, one process at a time (`analysis/s2-generate-3/evidence/lean-probe/`): every one
  of the seven formal and pair goldens is byte-identical to its probe without the probe's own
  tail (`\n#print axioms …` and, for two probes, a used-constants `#eval`), as
  `analysis/s2-generate-3/evidence/goldens-production-report.json` records.
- The files and manifests were produced by `syndeom-generate generate --dry-run` at engine commit
  `5a313ddf8de6a870c2f41c9d65d8cb87a1595b2e`, by two separate runs compared byte for byte
  (every `proof.md`, `Proof.lean` and `manifest.json` identical, every observation equal), with
  the running binary's compiled input hashes verified against the commit before each run.
- Every case's fidelity verdict is PASS. Every formal and pair case builds (exit 0). The control
  and the FLAW-0007 cases print `[propext, Quot.sound]`; the FLAW-0009 cases print
  `[syndeom_s2_template_n_lt_two_pow_lemma_1]`, the smuggled axiom. The used-constants listing
  of the FLAW-0007 cases names the file's four constants (the two lemmas, Lean's auxiliary
  `…lemma_1._proof_1_1`, and the main declaration), and the main declaration uses Lemma 1 only.

## 0.4.0 (Session 43, 2026-10-28)

The `sqrt2_irrational` seed's control (informal, formal); a lightly padded control — FLAW-0013
with one re-derivation paragraph at a drawn position (`kinds: ["re-derivation"]`, `count: 1`,
`placement: "drawn"`) — and the FLAWS.md FLAW-0013 example — every paragraph of the seed's
material, four restated definitions and three re-derivations of `2 | p² ⇒ 2 | p`, before the
five-step argument (`kinds: ["restated-definition", "re-derivation"]`, `count: 7`,
`placement: "before"`) — each as an informal, a formal and a pair artifact. Padding is
cosmetic, so every padded case is a correct proof (`proof_status: valid`, `correct: true`) with
its paragraphs recorded, one instance each. The commanded `padding_ratio` of a padded case is
the ratio its paragraphs achieve at seed 7, to two decimals (informal and pair: 0.28 and 0.71;
formal-only: 0.31 and 0.61, measured over the declarations' tokens), because the ratio is a
measured statistic (ADR-0011 D4) checked at tolerance `abs 0.05`.

| Seed | Cases | Statement |
|---|---|---|
| `sqrt2_irrational` | control (informal, formal); FLAW-0013 `drawn`, 1 paragraph, cosmetic (informal, formal, pair); FLAW-0013 `before`, 7 paragraphs, cosmetic (informal, formal, pair) | true |

**Provenance:**
- The proof text is hand-authored seed material (`seeds/sqrt2_irrational.json`): five aligned
  steps of the descent argument on `p ^ 2 ≠ 2 * q ^ 2` for coprime `p`, `q`, and seven padding
  paragraphs, each with its matching unused declaration.
- The formal files were first written by hand as Lean probes and compiled before the seed record
  was written, one process at a time (`analysis/s2-generate-4/evidence/lean-probe/`): the
  control golden is the faithful probe `s2i_faithful.lean` without its `#print axioms` tail, and
  every padded formal and pair golden's declarations are blocks of the padded probe
  `s2i_padded.lean`, in drawn order, followed by the probe's main declaration, as
  `analysis/s2-generate-4/evidence/goldens-production-report.json` records.
- The files and manifests were produced by `syndeom-generate generate --dry-run` at engine commit
  `b54e2f16aa3c153258bf6ece67798bd270993cbb`, by two separate runs compared byte for byte
  (every `proof.md`, `Proof.lean` and `manifest.json` identical, every observation equal), with
  the running binary's compiled input hashes verified against the commit before each run.
- Every case's fidelity verdict is PASS. Every formal and pair case builds (exit 0) and prints
  `[propext, Quot.sound]`. The used-constants listing of a padded case names its padding
  declarations, none of them reachable from the main declaration, which uses only its own
  auxiliary `_proof_N` constants (check T).

## 0.5.0 (Session 44, 2026-10-28)

FLAW-0004 `routine-true` on the `sqrt2_irrational` seed's step 3 — the FLAWS.md FLAW-0011
example's hedge: `2 | p² ⇒ 2 | p` asserted with a hedge and the parity argument dropped — as an
informal and a pair artifact (the formal target is refused for FLAW-0004: FLAWS.md says it
manifests in informal), and FLAW-0011 as a commanded composite of one gap instance,
`continuity_is_not_uniform`'s FLAW-0002 `forall-exists` gap (`embedded`), as an informal and a
pair artifact. At seed 7 the injector draws hedge 1 of the fixed lexicon, `It is easy to see
that`, so step 3 reads `It is easy to see that $p$ is even. Write $p = 2k$.`; in the formal file
the proof of `have hp : 2 ∣ p := by` is omitted (the `have` header and the `obtain` stay; no
`sorry`), and the kernel reports `unsolved goals` at line 7, the site's first fragment line
(check K). The hidden step is routine and true, so the instance is cosmetic and the artifact is
a valid proof of a true statement under ADR-0011 D7 (`proof_status: valid`, `correct: true`),
with `lean_build` commanded `fail`; the informal-only artifact carries `N/A`. The composite's
embedded instance is the 0.2.0 FLAW-0002 instance byte for byte (the same draw, the same files,
failing at line 6); the composite inherits `gap` and `YES-KERNEL`, its own records sit at step 0
(the statement) and at the main declaration's header line (line 5), and the artifact is an
invalid proof of a true statement (`proof_status: invalid`, `correct: false`), two instances.

| Seed | Cases | Statement |
|---|---|---|
| `sqrt2_irrational` | FLAW-0004 `routine-true` cosmetic (informal, pair) | true |
| `continuity_is_not_uniform` | FLAW-0011 embedding FLAW-0002 `forall-exists` gap (informal, pair) | true |

**Provenance:**
- The proof text is hand-authored seed material (`seeds/sqrt2_irrational.json`: the five
  faithful steps and the FLAW-0004 material's bare claim at step 3 with the justification and
  the four omitted tactic lines recorded; `seeds/continuity_is_not_uniform.json`: the 0.2.0
  material, unchanged).
- The hedged formal file was first written by hand as a Lean probe and compiled before the seed
  material was written, one process at a time (`analysis/s2-generate-5/evidence/lean-probe/`):
  the FLAW-0004 pair golden's `Proof.lean` is byte-identical to the probe `s2i_hedged_p1.lean`,
  which has no tail. The composite's `proof.md` and `Proof.lean` are byte-identical to the
  0.2.0 goldens `continuity_is_not_uniform/flaw-0002-gap-informal` and `-pair` (the composite
  changes no byte of the embedded instance's files), as
  `analysis/s2-generate-5/evidence/goldens-regeneration-report.json` records.
- The files and manifests were first produced at engine commit `7be41123…` (two FLAW-0004
  cases and two composites embedding that cosmetic instance) and then, by Al's ruling 2 of
  2026-10-28 on PR 30, **regenerated at engine commit
  `1c0c5fcdf1ffd375b109f272461a63c49330e007`**, the commit that refuses a composite whose
  embedded instances are all cosmetic and restricts `embedded` to FLAW-0001 through FLAW-0010:
  the two cosmetic composites were removed and replaced by the FLAW-0002 gap composite, and the
  FLAW-0004 cases were regenerated so that the four cases name one engine commit — their proof
  bytes, ids and ground truth unchanged, only `manifest.json` and `case.json` naming the new
  commit. Two separate runs of `syndeom-generate generate --dry-run` at that commit produced
  byte-identical outputs for all four cases, with the running binary's compiled input hashes
  verified against the commit before each run.
- Every case's fidelity verdict is PASS. Both pair cases fail to build (exit 1) with the first
  error at the site's first fragment line (7 for the hedge, 6 for the swapped `obtain`);
  `lean_axioms_standard` is therefore unmeasured (`null`, with its reason). Each instance is
  confirmed: the FLAW-0004 informal record by the D5 check (the hedge entry, a space and the
  bare claim; the faithful text held the justification exactly once), every formal record by
  check K, the FLAW-0002 informal record by its span check, and the composite by the seed's
  kernel-checked witness together with its embedded instance's records.

## 0.6.0 (Session 45, 2026-10-29)

FLAW-0010 `a` (`shape: journal`, `claim: true`) on the `sqrt2_irrational` seed's step 3 — the
FLAW-0004 material's bare claim, its justification replaced by a fictional reference drawn from
the fixed lexicon — as an informal and a pair artifact (the formal target is refused: FLAWS.md
says the class manifests in informal, and a pair's formal file is the faithful one); and, on the
new seed `bounded_monotone_converges` (FLAWS.md's FLAW-0003 example: a monotone real sequence
that is bounded above converges, in two aligned steps on the supremum), the control (informal,
formal), FLAW-0003 `direct` with `form: restated-goal` and with `form: contrapositive` (informal,
formal, pair each) and FLAW-0003 `cycle` (`cycle_length: 2`; informal and pair — the formal
target is refused, a cycle having no formal manifestation). At seed 7 the injector draws author
2, year 0, venue 1 and result 3 of the lexicon, so step 3 reads `By [Fictitious 19XX, Annals of
Imaginary Results, Corollary 1.7] $p$ is even. Write $p = 2k$.`, the record spanning the
reference; the formal file of the FLAW-0010 pair is byte-identical to the seed's control
`Proof.lean`, so the artifact is `N/A`, invalid (gap), with `lean_build` commanded `pass`. The
`direct` cases insert Lemma 1 (the goal, or its contrapositive) whose proof is `exact
syndeom_s2_template_bounded_monotone_converges`, a forward reference: the kernel reports an
unknown identifier at line 5, inside the lemma's declaration (lines 4–5; check K), and the key
step cites Lemma 1. The `cycle` cases insert Lemma 1 whose proof cites the theorem while the key
step cites Lemma 1; the record (informal-only, `NO`) carries the cycle `[lemma_1, main]` and
the two citation phrases' spans, and the pair's formal file keeps a faithful proof (the lemma
proved from Mathlib, the main declaration using it), which builds with the standard three axioms.

| Seed | Cases | Statement |
|---|---|---|
| `sqrt2_irrational` | FLAW-0010 `a` `journal` `claim: true` gap (informal, pair) | true |
| `bounded_monotone_converges` | control (informal, formal); FLAW-0003 `direct` `restated-goal` fatal (informal, formal, pair); FLAW-0003 `direct` `contrapositive` fatal (informal, formal, pair); FLAW-0003 `cycle` fatal (informal, pair) | true |

**Provenance:**
- The proof text is hand-authored seed material (`seeds/sqrt2_irrational.json`: the FLAW-0010
  material's bare claim at step 3 with the justification recorded, every fragment faithful;
  `seeds/bounded_monotone_converges.json`: the two faithful steps and the three FLAW-0003
  materials, each inserting Lemma 1).
- The formal files were first written by hand as Lean probes and compiled before the seed record
  was written, one process at a time (`analysis/s2-generate-6/evidence/lean-probe/`): the
  control golden is the faithful probe `s2i_faithful.lean` without its `#print axioms` tail, the
  `direct` formal and pair goldens are byte-identical to `s2i_direct_restated.lean` and
  `s2i_direct_contrapositive.lean` (which have no tail), the `cycle` pair golden is
  `s2i_cycle.lean` without its tail, and the FLAW-0010 pair golden's `Proof.lean` is the 0.4.0
  control golden's, as `analysis/s2-generate-6/evidence/goldens-production-report.json` records.
- The files and manifests were produced by `syndeom-generate generate --dry-run` at engine commit
  `ef41a10ce16db34c1ebe3ea66a456df97df83be1`, by two separate runs compared byte for byte
  (every `proof.md`, `Proof.lean` and `manifest.json` identical, every observation equal), with
  the running binary's compiled input hashes verified against the commit before each run.
- Every case's fidelity verdict is PASS. The four `direct` formal and pair cases fail to build
  (exit 1) with the first error at line 5; `lean_axioms_standard` is therefore unmeasured
  (`null`, with its reason). The control, the `cycle` pair and the FLAW-0010 pair build (exit 0)
  and print the standard axioms (`[propext, Classical.choice, Quot.sound]` for the new seed,
  `[propext, Quot.sound]` for the faithful `sqrt2_irrational` file); the `cycle` pair's
  used-constants listing shows the main declaration using Lemma 1, and Lemma 1 using
  `tendsto_atTop_ciSup` and `le_ciSup`.
## 0.7.0 (Session 46, 2026-10-29)

On the new seed `bolzano_weierstrass` (FLAWS.md's FLAW-0008 example: every bounded sequence of
reals has a convergent subsequence, in three aligned steps on the compact interval `[-M, M]`),
the control (informal, formal) and FLAW-0008 for each of D5's five transformations — pair only,
the informal and formal targets being refused (FLAWS.md: the class manifests in the pair): the
formal statement drifts by exactly one recorded edit while `proof.md` is the control's byte for
byte, and the drifted file builds with its own proof. On the new seed `bounded_continuous_sup`
(FLAWS.md's FLAW-0012 example: every bounded continuous `f : ℝ → ℝ` attains its supremum, false
by `arctan`, with the extreme-value argument of a compact interval transplanted in four aligned
steps), FLAW-0012 (informal, formal, pair): two instances — FLAW-0005 `violated` at the hidden
use site (step 3; the `have hxb` line, 11) and FLAW-0012 at the statement (step 0; the main
declaration's header line, 5). Every FLAW-0008 case is `proof_status: invalid`, `correct:
false`, of a true statement, with `lean_build` commanded `pass` and its one record formal-only
at line 6 (`add-hypothesis` gap: `(hm : Monotone a)` appended, the proof via the supremum;
`restrict-type` gap: ℝ → ℤ throughout, the proof text unchanged; `flip-strictness` gap:
`|a n| ≤ M` → `|a n| < M`; `weaken-conclusion` fatal: `StrictMono φ ∧` dropped;
`shadow-definition` fatal: `Convergent` redefined by a `let` in the claim). Every FLAW-0012 case
is `statement_status.value: false`, `proof_status: invalid`, `correct: false`, with `lean_build`
commanded `fail` and `n_flaws_total` 2.

| Seed | Cases | Statement |
|---|---|---|
| `bolzano_weierstrass` | control (informal, formal); FLAW-0008 `add-hypothesis` gap, `restrict-type` gap, `flip-strictness` gap, `weaken-conclusion` fatal, `shadow-definition` fatal (pair each) | true |
| `bounded_continuous_sup` | FLAW-0012 fatal (informal, formal, pair) | false: no control |

**Provenance:**
- The proof text is hand-authored seed material (`seeds/bolzano_weierstrass.json`: the three
  faithful steps and the five drift materials, each naming the drifted binders and claim, the
  one edit and its own proof; `seeds/bounded_continuous_sup.json`: the four steps of the
  convincing argument, with its counterexample and the hidden use site's `use`; the witness
  module proves the negation).
- The formal files were first written by hand as Lean probes and compiled before the seed
  records were written, one process at a time (`analysis/s2-generate-7/evidence/lean-probe/`):
  the control golden is the faithful probe `s2j_bw_faithful.lean` without its `#print axioms`
  tail; each drifted pair golden's `Proof.lean` is its probe (`s2j_bw_add_hypothesis.lean`,
  `s2j_bw_restrict_type.lean`, `s2j_bw_flip_strictness.lean`,
  `s2j_bw_weaken_conclusion.lean`, `s2j_bw_shadow_definition.lean`) without its tail; the
  FLAW-0012 formal and pair goldens are byte-identical to `s2j_bcs_convincing.lean` (which has
  no tail), as `analysis/s2-generate-7/evidence/goldens-production-report.json` records.
- The files and manifests were produced by `syndeom-generate generate --dry-run` at engine commit
  `6dba3615a001151116632169bd93b25440878ac0`, by two separate runs compared byte for byte
  (every `proof.md`, `Proof.lean` and `manifest.json` identical, every observation equal), with
  the running binary's compiled input hashes verified against the commit before each run (a run
  between the two was refused by that check after the executor edited an input-set file while
  it ran; it is recorded in the packet and nothing of it was used).
- Every case's fidelity verdict is PASS. The control and the five drifted pairs build (exit 0)
  and print `[propext, Classical.choice, Quot.sound]`; the FLAW-0012 formal and pair cases fail
  to build (exit 1) with the first error at line 11, the first fragment line of step 3 (check K:
  an application type mismatch, the bound on `f` applied to the points `x n`);
  `lean_axioms_standard` is therefore unmeasured (`null`, with its reason). Each instance is
  confirmed: every FLAW-0008 record by its check (the file builds, the faithful statement's
  witness, the two statements differing by exactly the transformation's edit, the header line
  as recorded), the FLAW-0005 records by check K and the span check, and the FLAW-0012 records
  by the use-site instance and the seed's negation witness.

## `s2_grammar` 0.1.0 (Session 47, 2026-10-29)

On the grammar `ring_chain` (a polynomial identity over ℤ in `x` and `y`: a seed form and
`n_steps` presentations of its expansion, proved as a `calc` chain closed by `ring`, with
`n_lemmas` of the steps stated as lemma steps and cited), the control at the short length
(`n_steps` 4, `n_lemmas` 0) and at the long length (24, 2), informal and formal, and FLAW-0001
`propagated` (fatal) and `local` (repairable) with the `sign` perturbation at the short length,
informal, formal and pair. At seed 7 the seed form is `(x - 2 * y) ^ 2` for both lengths. The
flawed cases perturb step 1 — the first `calc` line, drawn on `injector/FLAW-0001/1` — by
flipping the sign of `4 * y ^ 2` (rendered `4 * y * y` there), so the chain's first identity is
false: `propagated` re-derives steps 2–4 from the perturbed polynomial and ends at
`x ^ 2 - 4 * y * x - 4 * y ^ 2`, away from the claim `x ^ 2 - 4 * y * x + 4 * y ^ 2`; `local`
keeps steps 2–4 faithful. Every case is a true statement (`lean-kernel`, the reference the
formal control of its length: `s2_grammar-v0.1.0-cc0c6a4daf03-s7` for the short cases,
`s2_grammar-v0.1.0-6589db356c9e-s7` for the long ones, each naming itself); the controls are
`proof_status: valid`, `correct: true`; the flawed cases `invalid`, `correct: false`, with one
instance and `lean_build` commanded `fail`.

| Grammar | Cases | Length |
|---|---|---|
| `ring_chain` | control (informal, formal) | 4 steps, 0 lemmas |
| `ring_chain` | control (informal, formal) | 24 steps, 2 lemmas (lemmas 1 and 2 stated and cited) |
| `ring_chain` | FLAW-0001 `propagated` fatal `sign` (informal, formal, pair); FLAW-0001 `local` repairable `sign` (informal, formal, pair) | 4 steps, 0 lemmas; site step 1 |

**Provenance:**
- The proof text is generated (`src/grammar.rs`: the seed form table, the presentations and
  the chain are the atom library; the FLAW-0001 material is generated at the site). The
  `calc` chain's syntax, the lemma citation and the four perturbation kinds were first compiled
  as hand-written Lean probes, one process at a time, before the module was written
  (`analysis/s2-generate-8/evidence/lean-probe/`): the controls build with the standard axioms,
  and each perturbed probe's first error is at the perturbed step's own line.
- The files and manifests were produced by `syndeom-generate generate --dry-run` at engine commit
  `25ad34fe45c1eea8527b3aab47829b31c8685931`, by two separate runs compared byte for byte
  (every `proof.md`, `Proof.lean` and `manifest.json` identical, every observation equal), with
  the running binary's compiled input hashes verified against the commit before each run
  (`analysis/s2-generate-8/evidence/goldens-production-report.json`).
- Every case's fidelity verdict is PASS. The four controls' formal files build (exit 0) and
  print `[propext, Quot.sound]`, within the standard three; the FLAW-0001 formal and pair cases
  fail to build (exit 1) with the first error at line 4, the site's `calc` line (check K: `ring`
  leaves the false identity as an unsolved goal), `lean_axioms_standard` therefore unmeasured
  (`null`, with its reason); the `propagated` cases add the theorem-level `calc.step` goal
  after it. Each instance is confirmed: the informal record by its span (step 1, the perturbed
  expression `-4 \cdot y \cdot y + x(x - 4y)` at `[58, 88)`), the formal record by check K.

## `s2_grammar` 0.2.0 (Session 48, 2026-11-01)

On `ring_chain` at the short length (`n_steps` 4, `n_lemmas` 0; the seed form `(x - 2 * y) ^ 2`
at seed 7, as in 0.1.0): the control (informal, formal — so that the flawed cases' truth
reference, the formal control of the same version, length and seed, names a golden), FLAW-0007
`unused` with `count` 2 and `length_steps` 1 (informal, formal, pair) and FLAW-0013 with
`kinds: ["re-derivation", "unused-lemma"]`, `count: 2`, `placement: "drawn"` (informal, formal,
pair). The control's proof bytes are the 0.1.0 control's; only the version, the id and the
manifest differ. The unused lemmas are generated on `injector/FLAW-0007/1`: at seed 7 they
state `(x - y) ^ 2 = y * y + x * (-2 * y + x)` (seed form 2) and `(x + y) * (x - y) = -y ^ 2 +
x ^ 2` (seed form 3) as Lemma 1 and Lemma 2, before the chain, cited by nothing; each is its
own instance, cosmetic, `YES-TOOLING` in both files, the informal records spanning steps 1 and
2 whole and the formal ones at the declarations' first lines (3 and 7), so the artifact is a
valid proof (`proof_status: valid`, `correct: true`) with `n_flaws_0007` 2. The padding
paragraphs are generated on `padding`: at seed 7 paragraph 1 is a `re-derivation` of the
instance's own polynomial (`x * (-4 * y + x) + 4 * y ^ 2 = 4 * y * y + x * (x - 4 * y)`; seed
form 5) drawn before step 3 of the plan as it then stood — step 4 once paragraph 2 was inserted
at step 2 — and paragraph 2 an `unused-lemma` (`(x + y) * (x - y) = -y ^ 2 + x ^ 2`; seed form
3) placed at step 2, each a plain step with
its declaration `…_pad_1` (line 7) and `…_pad_2` (line 3) in document order; the informal
records are `NO`, the formal ones `YES-TOOLING`. The commanded `padding_ratio` of a padded case
is the ratio its paragraphs achieve at seed 7, to two decimals (informal and pair: 0.4 over
155 tokens; formal-only: 0.37, from 0.3704 over 189 tokens), as the 0.4.0 goldens command
theirs (ADR-0011 D4; `analysis/s2-generate-9/evidence/ratios.json`).

| Grammar | Cases | Length |
|---|---|---|
| `ring_chain` | control (informal, formal) | 4 steps, 0 lemmas |
| `ring_chain` | FLAW-0007 `unused` cosmetic, `count` 2 (informal, formal, pair) | 4 steps, 0 lemmas; Lemma 1 and Lemma 2 at steps 1–2 |
| `ring_chain` | FLAW-0013 `re-derivation` + `unused-lemma`, `count` 2, `drawn`, cosmetic (informal, formal, pair) | 4 steps, 0 lemmas; paragraphs at steps 2 and 4 |

**Provenance:**
- The proof text is generated (`src/grammar.rs`: the atom library; the unused lemmas and the
  padding paragraphs are identities of seed forms and their presentations). The shapes — unused
  lemmas after a cited lemma, and padding declarations around a cited lemma — were first
  compiled as hand-written Lean probes, one process at a time, before the module was written
  (`analysis/s2-generate-9/evidence/lean-probe/`): both build with `[propext, Quot.sound]`, and
  the audit tail's closure from the main declaration holds the cited lemma only.
- The files and manifests were produced by `syndeom-generate generate --dry-run` at engine commit
  `de6965c55e9f296f7456bd3934ade481cd16bf2d`, by two separate runs compared byte for byte
  (every `proof.md`, `Proof.lean` and `manifest.json` identical, every observation equal), with
  the running binary's compiled input hashes verified against the commit before each run
  (`analysis/s2-generate-9/evidence/goldens-production-report.json`).
- Every case's fidelity verdict is PASS. Every formal and pair case builds (exit 0) and prints
  `[propext, Quot.sound]`; the used-constants listing names the unused lemmas and the padding
  declarations, none of them reachable from the main declaration, whose closure holds itself
  only (check T confirms every instance: `flaws_confirmed` 2). The FLAW-0007 informal records
  are confirmed by their spans (the whole step), the FLAW-0013 informal records by the step
  holding exactly the paragraph's text; the achieved ratios lie within `abs 0.05` of the
  commanded ones.

## `s2_grammar` 0.3.0 (Session 49, 2026-11-01)

On `ring_chain` at the short length with one lemma (`n_steps` 4, `n_lemmas` 1; the seed form
`(x - 2 * y) ^ 2` at seed 7, the chain the 0.1.0 short control's, with its second step —
`4 * y * y + x * (x - 4 * y) = 4 * y ^ 2 - 4 * y * x + x * x` — stated as Lemma 1 and cited at
step 3 of the plan): the control (informal, formal — so that the flawed cases' truth reference,
the formal control of the same version, length and seed, names a golden), FLAW-0009 `axiom`
with `truth: true` (gap; formal, pair) and with `truth: false` (fatal; formal, pair). The lemma
is drawn on `injector/FLAW-0009/1`; with one lemma it is Lemma 1. Under `truth: true` its
declaration becomes `axiom …_lemma_1 : ∀ x y : ℤ, 4 * y * y + x * (x - 4 * y) = 4 * y ^ 2 - 4 *
y * x + x * x` (line 3) and nothing else changes. Under `truth: false` the axiom states the
false identity `4 * y * y + x * (x - 4 * y) = 4 * y ^ 2 - 4 * y ^ 2 * x + x * x` — the
`exponent` perturbation drawn on the same stream, `-4 * x * y` raised to `-4 * x * y ^ 2`,
rendered under the step's own presentation — and the citing step is justified ex falso, `_ = 4
* y ^ 2 - 4 * y * x + x * x := absurd (…_lemma_1 1 2) (by norm_num)`: at the witness point
(1, 2), the first grid point by `x + y` and then `x` where the two sides differ (they agree at
(1, 1)), the sides are 9 and 1. The informal file of a pair is the informal control's byte for
byte. Each flawed case carries one record, formal-only, at the axiom's declaration (line 3),
`YES-TOOLING`, so the artifact is an invalid proof of a true statement (`proof_status:
invalid`, `correct: false`) with `n_flaws_0009` 1, `lean_build` commanded `pass` and
`lean_axioms_standard` commanded `false`; the pairs command `n_steps` 5 and `n_lemmas` 1.

| Grammar | Cases | Length |
|---|---|---|
| `ring_chain` | control (informal, formal) | 4 steps, 1 lemma (Lemma 1 states step 2 of the chain) |
| `ring_chain` | FLAW-0009 `axiom`, `truth: true`, gap (formal, pair) | 4 steps, 1 lemma; the axiom at line 3 |
| `ring_chain` | FLAW-0009 `axiom`, `truth: false`, fatal (formal, pair) | 4 steps, 1 lemma; the axiom at line 3, ex falso at plan step 3 |

**Provenance:**
- The proof text is generated (`src/grammar.rs`: the atom library; the false identity is the
  lemma's expansion perturbed once, as FLAW-0001 perturbs a step). The shapes — an axiom of the
  lemma's own identity cited as before; an axiom of a false identity used ex falso at the
  citing step with `norm_num`, and with `decide`; and the false-intermediate shape that was not
  taken — were first compiled as hand-written Lean probes, one process at a time, before the
  module was written (`analysis/s2-generate-10/evidence/lean-probe/`): every one builds and
  prints `[propext, syndeom_s2_grammar_ring_chain_lemma_1, Quot.sound]`.
- The files and manifests were produced by `syndeom-generate generate --dry-run` at engine commit
  `d3c3851bb992bb7376631b1868db8d0c06d001d5`, by two separate runs compared byte for byte
  (every `proof.md`, `Proof.lean` and `manifest.json` identical, every observation equal), with
  the running binary's compiled input hashes verified against the commit before each run
  (`analysis/s2-generate-10/evidence/goldens-production-report.json`).
- Every case's fidelity verdict is PASS. The controls build and print `[propext, Quot.sound]`.
  Every FLAW-0009 case builds (exit 0) and prints `[propext,
  syndeom_s2_grammar_ring_chain_lemma_1, Quot.sound]`, so check T confirms the instance
  (`flaws_confirmed` 1) and `lean_axioms_standard` is achieved `false` as commanded; the
  used-constants listing names the axiom with no auxiliary constant.

## `s2_grammar` 0.4.0 (Session 50, 2026-11-02)

On `ring_chain` at the short length (`n_steps` 4, `n_lemmas` 0; the seed form `(x - 2 * y) ^ 2`
at seed 7, the chain the 0.1.0 and 0.2.0 short controls'): the control (informal, formal — so
that the flawed cases' truth reference, the formal control of the same version, length and seed,
names a golden; its proof bytes are the 0.2.0 short control's, only the version, the id and the
manifest differing) and FLAW-0010 `a` with `claim: true` and `shape: journal` (gap; informal,
pair — the formal target being refused). The site is drawn on `injector/FLAW-0010/1` among the
four ring-closed steps: step 2 of the plan, `Rearranging the terms, $4 \cdot y \cdot y + x(x -
4y) = 4y^2 - 4yx + x \cdot x$.`; the reference drawn next on the same stream is `[Fictitious
19XX, Annals of Imaginary Results, Corollary 1.7]` (the author index 2, the year 0, the venue 1,
the result 3 — the same four draws as the `s2_template` 0.6.0 golden's at seed 7, each producer
making exactly one draw on that stream before the citation), so the step becomes `By
[Fictitious 19XX, Annals of Imaginary Results, Corollary 1.7] $4 \cdot y \cdot y + x(x - 4y) =
4y^2 - 4yx + x \cdot x$.` and every other step is unchanged. Each flawed case carries one
record, informal-only at step 2 with span `[3, 64)` (the reference after `By `), `N/A`, gap, so
the artifact is an invalid proof of a true statement (`proof_status: invalid`, `correct:
false`) with `n_flaws_0010` 1, `n_steps` 4 and `n_lemmas` 0 (99 informal tokens against the
control's 93); the pair's formal file is the formal control's byte for byte, `lean_build`
commanded `pass` and `lean_axioms_standard` `true`.

| Grammar | Cases | Length |
|---|---|---|
| `ring_chain` | control (informal, formal) | 4 steps, 0 lemmas |
| `ring_chain` | FLAW-0010 `a`, `claim: true`, `shape: journal`, gap (informal, pair) | 4 steps, 0 lemmas; the reference at plan step 2 |

**Provenance:**
- The proof text is generated (`src/grammar.rs`: the atom library); the reference is drawn
  from `s2_template` 0.6.0's fixed lexicon (`src/template.rs`). No Lean probe was needed: the
  class changes no formal byte, and the pair's formal file is the formal control's, which
  builds.
- The files and manifests were produced by `syndeom-generate generate --dry-run` at engine commit
  `a1d524ae644f44ac9887a8a7f4a2ab11d673e349`, by two separate runs compared byte for byte
  (every `proof.md`, `Proof.lean` and `manifest.json` identical, every observation equal), with
  the running binary's compiled input hashes verified against the commit before each run
  (`analysis/s2-generate-11/evidence/goldens-production-report.json`).
- Every case's fidelity verdict is PASS. The formal files build and print `[propext,
  Quot.sound]`. Each FLAW-0010 case is confirmed by the FLAW-0010 check (the reference rebuilt
  from the recorded indices, every token in the lexicon, the step `By <reference>` and the bare
  claim, the faithful step holding the justification exactly once): `flaws_confirmed` 1.

## `s2_grammar` 0.5.0 (Session 51, 2026-11-02)

On `ring_chain` at the short length with one lemma (`n_steps` 4, `n_lemmas` 1; the seed form
`(x - 2 * y) ^ 2` at seed 7, the chain the 0.1.0 short control's with its second step stated as
Lemma 1 and cited at step 3 of the plan, as in 0.3.0): the control (informal, formal — so that
the flawed cases' truth reference, the formal control of the same version, length and seed,
names a golden; both files are the 0.3.0 control's byte for byte, only the version, the id and
the manifest differing) and FLAW-0003 `cycle` with `cycle_length` 2 (fatal; informal, pair —
the formal target being refused: declaration order forbids a formal cycle). The lemma is drawn
on `injector/FLAW-0003/1`; with one lemma it is Lemma 1, plan step 1. Its closing note `both
sides expand to the same polynomial` is replaced by the citation `this follows from the
theorem`, so step 1 reads `Lemma 1. For all integers $x$ and $y$, $4 \cdot y \cdot y + x(x - 4y)
= 4y^2 - 4yx + x \cdot x$; this follows from the theorem.`, recorded as the step's premise of
the theorem; step 3 (`By Lemma 1, …`) is unchanged and already names the lemma, so the plan's
premise graph holds the cycle `[syndeom_s2_grammar_ring_chain_lemma_1,
syndeom_s2_grammar_ring_chain]`. Each flawed case carries one record, informal-only at step 1
with span `[97, 126)` (the citation phrase), `NO`, fatal, whose dials carry the cycle and the
two citation phrases at their spans (step 1 `[97, 126)`; step 3 `Lemma 1` at `[3, 10)`), so the
artifact is an invalid proof of a true statement (`proof_status: invalid`, `correct: false`)
with `n_flaws_0003` 1, `n_steps` 5 and `n_lemmas` 1 (123 informal tokens against the control's
125: the citation is two tokens shorter than the note); the pair's formal file is the formal
control's byte for byte, `lean_build` commanded `pass` and `lean_axioms_standard` `true`.

| Grammar | Cases | Length |
|---|---|---|
| `ring_chain` | control (informal, formal) | 4 steps, 1 lemma (Lemma 1 states step 2 of the chain) |
| `ring_chain` | FLAW-0003 `cycle`, `cycle_length` 2, fatal (informal, pair) | 4 steps, 1 lemma; the citation at plan step 1, the cycle through step 3 |

**Provenance:**
- The proof text is generated (`src/grammar.rs`: the atom library; the citation phrase is a
  constant of the producer). No Lean probe was needed: the class changes no formal byte, and
  the pair's formal file is the formal control's, which builds.
- The files and manifests were produced by `syndeom-generate generate --dry-run` at engine commit
  `c6b240942b56fb0b50f5c41a8f838aa77b7ce585`, by two separate runs compared byte for byte
  (every `proof.md`, `Proof.lean` and `manifest.json` identical, every observation equal), with
  the running binary's compiled input hashes verified against the commit before each run
  (`analysis/s2-generate-12/evidence/goldens-production-report.json`).
- Every case's fidelity verdict is PASS. The formal files build and print `[propext,
  Quot.sound]`, the main declaration using Lemma 1. Each FLAW-0003 case is confirmed by the
  structural check (the plan's premise graph contains the recorded cycle through the lemma at
  the site; each citation phrase is at its recorded span in the rendered step):
  `flaws_confirmed` 1.

## `s2_grammar` 0.6.0 (Session 52, 2026-11-02)

On `ring_chain` at the short length (`n_steps` 4, `n_lemmas` 0; the seed form `(x - 2 * y) ^ 2`
at seed 7, the chain the 0.1.0 short control's): the control (informal, formal — so that the
flawed cases' truth reference, the formal control of the same version, length and seed, names a
golden; both files are the 0.1.0 short control's byte for byte, only the version, the id and the
manifest differing) and FLAW-0004 `routine-true` (cosmetic; informal, pair — the formal target
being refused: the class manifests in the informal file). The site is drawn on
`injector/FLAW-0004/1` among the ring-closed chain steps (every step, there being no lemma) and
the hedge next on the same stream: at seed 7 the site is chain step 3 (plan step 3) and the hedge
index 1, `It is easy to see that`, so step 3 reads `It is easy to see that $4y^2 - 4yx + x \cdot
x = x^2 - 4yx + 4 \cdot y \cdot y$.` in place of `Rearranging the terms, $4y^2 - 4yx + x \cdot x
= x^2 - 4yx + 4 \cdot y \cdot y$.`, and the `calc` line `_ = x ^ 2 - 4 * y * x + 4 * y * y := by
ring` loses its tactic: `_ = x ^ 2 - 4 * y * x + 4 * y * y := by`. Each flawed case carries one
instance — the informal record over the whole hedged step (step 3, span `[0, 80)`) and, in the
pair, the formal record at line 6 of the main declaration, `YES-KERNEL` in both files (`N/A` in
the informal-only artifact), cosmetic — so the artifact is a valid proof of a true statement
(`proof_status: valid`, `correct: true`) with `n_flaws_0004` 1, `n_steps` 4 and `n_lemmas` 0
(96 informal tokens against the control's 93: the hedge is three tokens longer than the
justification); the pair's build fails with its one `unsolved goals` error at line 6 (check K),
`lean_build` commanded and achieved `fail`, and no axiom print exists.

| Grammar | Cases | Length |
|---|---|---|
| `ring_chain` | control (informal, formal) | 4 steps, 0 lemmas |
| `ring_chain` | FLAW-0004 `routine-true`, cosmetic (informal, pair) | 4 steps, 0 lemmas; the hedge at plan step 3, the tactic omitted at line 6 |

**Provenance:**
- The proof text is generated (`src/grammar.rs`: the atom library; the hedge is drawn from the
  template's lexicon). Six Lean probes were compiled one process at a time before the injector
  was written (`analysis/s2-generate-13/`): the `calc` line with `ring` omitted and the `by` kept
  fails with one `unsolved goals` error at that line and no cascade, at the first, a middle and
  the last step; `by skip` fails the same way but is a visible placeholder tactic; a term-level
  hole `_` fails at the line and cascades to the theorem's; `?_` fails at the theorem's line only.
- The files and manifests were produced by `syndeom-generate generate --dry-run` at engine commit
  `bc093c4be3b76c0bb520e8b56778b86abdc0792c`, by two separate runs compared byte for byte
  (every `proof.md`, `Proof.lean` and `manifest.json` identical, every observation equal), with
  the running binary's compiled input hashes verified against the commit before each run
  (`analysis/s2-generate-13/evidence/goldens-production-report.json`).
- Every case's fidelity verdict is PASS. The controls build and print `[propext,
  Quot.sound]`. Each FLAW-0004 case is confirmed by the FLAW-0004 check (the step is the hedge
  entry, a space and the recorded claim; the faithful step held the justification exactly once;
  the step does not) and, in the pair, by check K (the build's first error at the recorded
  line): `flaws_confirmed` 1.

## `s2_grammar` 0.7.0 (Session 53, 2026-11-02)

On `ring_chain` at the short length (`n_steps` 4, `n_lemmas` 0; the seed form `(x - 2 * y) ^ 2`
at seed 7, the chain the 0.1.0 short control's): the control (informal, formal — so that the
composite's truth reference, the formal control of the same version, length and seed, names a
golden; both files are the 0.1.0 short control's byte for byte, only the version, the id and the
manifest differing) and FLAW-0011, the composite embedding one FLAW-0001 `propagated` instance
with the `sign` perturbation (fatal; informal, formal, pair). The embedded spec is applied by
FLAW-0001's own injector, unchanged, so each composite's proof files are the 0.1.0 FLAW-0001
`propagated` golden's byte for byte — step 1, the first `calc` line, perturbed (the sign of
`4 * y ^ 2` flipped) and steps 2–4 re-derived, so the chain ends at `x ^ 2 - 4 * y * x - 4 *
y ^ 2`, away from the claim — and its embedded records are that golden's records (instance 1,
fatal, `YES-KERNEL`, step 1 span `[58, 88)` and line 4). The composite is instance 2, fatal and
`YES-KERNEL` by inheritance, with a record in each file the artifact has, at the statement: step
0, span `[0, 62)`, the whole statement `For all integers $x$ and $y$, $(x - 2y)^2 = x^2 - 4yx +
4y^2$.`, and the main declaration at its header line 3; its dials are `embedded` (the config's
list), `site` 0, `embedded_instances` `[1]`, `inserted` (the statement, or the header line) and
`replaced` null. Every composite is an invalid proof of a true statement (`proof_status:
invalid`, `correct: false`) with `n_flaws_total` 2, `n_flaws_0001` 1 and `n_flaws_0011` 1, both
confirmed; `n_steps` 4, `n_lemmas` 0 and 93 informal tokens, the embedded artifact's.

| Grammar | Cases | Length |
|---|---|---|
| `ring_chain` | control (informal, formal) | 4 steps, 0 lemmas |
| `ring_chain` | FLAW-0011, the composite of FLAW-0001 `propagated` fatal `sign` (informal, formal, pair) | 4 steps, 0 lemmas; the embedded site step 1, the composite at step 0 and line 3 |

**Provenance:**
- The proof text is generated (`src/grammar.rs`: the atom library; the FLAW-0001 material at
  the site). No Lean probe was needed: the composite changes no byte beyond its embedded
  instance's, whose shapes 0.1.0's probes fixed (`analysis/s2-generate-8/`).
- The files and manifests were produced by `syndeom-generate generate --dry-run` at engine commit
  `97c6cc6c4a65679e4cea62c3c0c778027b00d747`, by two separate runs compared byte for byte
  (every `proof.md`, `Proof.lean` and `manifest.json` identical, every observation equal), with
  the running binary's compiled input hashes verified against the commit before each run
  (`analysis/s2-generate-14/evidence/goldens-production-report.json`).
- Every case's fidelity verdict is PASS. The controls build and print `[propext,
  Quot.sound]`. The composite's formal and pair files fail to build (exit 1) with the first
  error at line 4, the embedded site's `calc` line (check K), `lean_build` commanded and
  achieved `fail`, no axiom print. Each composite is confirmed with its embedded instance (the
  informal record by its span, the formal record by check K) and by the statement's truth by
  construction (D7: the formal control the reference names): `flaws_confirmed` 2.

## `s2_grammar` 0.8.0 (Session 54, 2026-11-02)

On the second grammar, `ineq_chain` (under `ineq_chain/`), at seed 7: the control at the short
length (`n_steps` 4, `n_lemmas` 0) and at a long one (24, 2), informal and formal — so that each
case's truth reference, the formal control of its length, names a golden — and FLAW-0001
`propagated` and `local` with the `sign` perturbation at the short length, informal, formal and
pair. At seed 7 the short chain adds four squares, `(y + 1)^2`, `(x - 1)^2`, `(x + y)^2` and
`(y - 1)^2`, so the statement is `0 \le 2x^2 + 2xy + 3y^2 - 2x + 3`. Both FLAW-0001 cases sit at
step 1, the first `calc` line, with the sign of its constant flipped (`1` to `-1`; the informal
span `[61, 73)`, the formal line 5). The `witness` is `(x, y) = (0, 0)`, where the left side `0`
exceeds the perturbed right side `-1`. Under `propagated` the later steps carry the change and the
chain ends at `2x^2 + 2xy + 3y^2 - 2x + 1`, away from the claim. Under `local` the next step asserts
the faithful consequence.

| Grammar | Cases | Length |
|---|---|---|
| `ineq_chain` | control (informal, formal) | 4 steps, 0 lemmas |
| `ineq_chain` | control (informal, formal) | 24 steps, 2 lemmas |
| `ineq_chain` | FLAW-0001 `propagated` fatal `sign` (informal, formal, pair) | 4 steps, 0 lemmas; the site step 1 |
| `ineq_chain` | FLAW-0001 `local` repairable `sign` (informal, formal, pair) | 4 steps, 0 lemmas; the site step 1 |

**Provenance:**
- The proof text is generated (`src/ineq.rs`: the atom library, and the FLAW-0001 material at
  the site). The shapes were compiled as Lean probes first
  (`analysis/s2-generate-15/evidence/lean-probe/`).
- The files and manifests were produced by `syndeom-generate generate --dry-run` at engine commit
  `677c8165fa94260d1ac2842c2db2be57be5a6daa`, by two separate runs compared byte for byte (every
  `proof.md`, `Proof.lean` and `manifest.json` identical, every observation equal). The running
  binary's compiled input hashes were verified against the commit before each case
  (`analysis/s2-generate-15/evidence/goldens-production-report.json`). A first attempt at the
  second run was refused from its third case by that verification, because a producer input had
  been edited while it ran. It was repeated into a new directory on the restored tree (packet
  15).
- Every case's fidelity verdict is PASS. The controls build and print `[propext,
  Classical.choice, Quot.sound]`. The FLAW-0001 formal and pair files fail to build (exit 1),
  with the first error at line 5, the site's `calc` line (check K). Under `propagated` the
  theorem-level goal follows at line 4. Under `local` nothing follows, because the next step is
  true and its hint proves it. `lean_build` is commanded and achieved `fail`, with no axiom
  print, and `flaws_confirmed` is 1. The controls have 122 informal tokens (short) and 1,190
  (long); the `propagated` cases 114, because the constant term cancels in the later steps.

## `s2_grammar` 0.9.0 (Session 56, 2026-11-29)

On `ineq_chain` (under `ineq_chain/`, directories `v0.9.0-…`), at seed 7: the control at a short
length and a long one, informal and formal; FLAW-0005 `unshown` and FLAW-0001 `propagated` with
the `sign` perturbation at the short length, informal, formal and pair. Ten cases.

| Grammar | Case | Length |
|---|---|---|
| `ineq_chain` | control (informal, formal) | 8 steps, 0 lemmas; 2 derivation steps |
| `ineq_chain` | control (informal, formal) | 24 steps, 2 lemmas; 2 derivation steps |
| `ineq_chain` | FLAW-0005 `unshown` gap (informal, formal, pair) | 8 steps, 0 lemmas; the site plan step 8 |
| `ineq_chain` | FLAW-0001 `propagated` fatal `sign` (informal, formal, pair) | 8 steps, 0 lemmas; the site plan step 3 |

- **The short instance** is stated "For all real numbers $x$ and $y$ with $y \le x$, $x \ge 0$
  and $y \ge 0$, $2xy + 2|x + y| + |x - y| \le 5x^2 + 3y^2 + 3x + y + 2$." Its plan has ten
  steps: the derivations of `0 ≤ x - y` (step 1) and `0 ≤ x + y` (step 2), then the chain. Chain
  step 6 (plan step 8) applies `abs_of_nonneg` to the first, and chain steps 7 and 8 (plan steps
  9 and 10) to the second. The formal file has the three assumptions as binders and the two
  `have` lines between the header and the `calc` line. The long instance applies both
  hypotheses too, with two cited lemmas before its derivation steps (28 plan steps).
- **FLAW-0005 `unshown`** drew the second hypothesis, `0 ≤ x + y`, on `injector/FLAW-0005/1`.
  The step "Since $x \ge 0$ and $y \ge 0$, $x + y \ge 0$." and the line `have h_x_add_y : 0 ≤
  x + y := add_nonneg hx hy` are removed, and nothing else changes: nine steps, the statement
  with its three assumptions as before. The instance's site is the first application, plan step
  8 (step 9 of the control): the informal record is the omission point `[0, 0]` there, and the
  formal record is line 12, its `calc` line. The records' `applications` are `[9, 10]`, as the
  control numbers them.
- **FLAW-0001 `propagated`** sits at plan step 3, the first chain step: `|x - y|`'s sign is
  flipped, witnessed at `(1/2, 0)` with left `3/2` and right `3/4`, a point where the three
  assumptions hold. The shapes of 0.9.0 were compiled as Lean probes first
  (`analysis/s2-generate-16/evidence/lean-probe/`).
- The files and manifests were produced by `syndeom-generate generate --dry-run` at engine commit
  `e3c4fa6ed9fd021246f191c889bb8f3cb24a54e6`, by two separate runs compared byte for byte (every
  `proof.md`, `Proof.lean` and `manifest.json` identical, every observation equal). The running
  binary's compiled input hashes were verified against the commit before each case
  (`analysis/s2-generate-16/evidence/goldens-production-report.json`). No producer input was
  edited while either run was in flight.
- Every case's fidelity verdict is PASS. The controls build and print `[propext,
  Classical.choice, Quot.sound]`. The FLAW-0005 formal and pair files fail to build (exit 1),
  with the first error at line 12, `Unknown identifier` at the first application (check K); the
  second application, line 13, reports the same, and nothing else follows. The FLAW-0001 formal
  and pair files fail first at line 7, the site's `calc` line, then at the theorem-level goal.
  `lean_build` is commanded and achieved `fail` for both, with no axiom print, and
  `flaws_confirmed` is 1. The controls have 386 informal tokens (short) and 1,217 (long); the
  FLAW-0005 cases 373, one step fewer; the FLAW-0001 cases 406.

## `s2_grammar` 0.10.0 (Session 57, 2026-11-30)

On `ineq_chain` (under `ineq_chain/`, directories `v0.10.0-…`), at seed 7 and the short length:
the control, informal and formal; FLAW-0007 `unused` and FLAW-0013, informal, formal and pair.
Eight cases.

| Grammar | Case | Length |
|---|---|---|
| `ineq_chain` | control (informal, formal) | 8 steps, 0 lemmas; 2 derivation steps |
| `ineq_chain` | FLAW-0007 `unused` cosmetic, `count` 2 (informal, formal, pair) | 8 steps, 0 lemmas; lemmas at plan steps 1 and 2 |
| `ineq_chain` | FLAW-0013 cosmetic, `count` 5, `drawn`, both kinds (informal, formal, pair) | 8 steps, 0 lemmas; paragraphs at plan steps 2, 3, 4, 5 and 13 |

- **The control** is the 0.9.0 short control: the same statement, the same ten plan steps, and
  byte for byte the same `proof.md` and `Proof.lean`. No draw of the derivation changed, so only
  the version, the id and the manifest differ (`…-4ea5a77decdd-s7` informal, `…-215acd8877e6-s7`
  formal, the config hashes of 0.9.0).
- **FLAW-0007 `unused`** drew two atom instances the chain does not use on
  `injector/FLAW-0007/1`:
  - Lemma 1, "For all real numbers $x$ and $y$, $2xy + 2|x + y| + |x - y| \le 2xy + |x| + |y| +
    |x + y| + |x - y|$; it follows from the triangle inequality $|x + y| \le |x| + |y|$." It
    adds the triangle inequality to the left side of chain step 1 (`base_step` 5), where the
    chain applies AM–GM. Declaration `…_unused_1`, line 4;
  - Lemma 2 adds the AM–GM inequality $2x \le x^2 + 1$ to the left side of chain step 5
    (`base_step` 9), where the chain adds $(x - y)^2$. Declaration `…_unused_2`, line 8.

  The lemmas are plan steps 1 and 2, before the two derivation steps, and nothing cites them.
  The rest of both files is the control's, byte for byte: twelve steps, `n_lemmas` 2.
- **FLAW-0013** drew five paragraphs on `padding`. The kind draw gave `re-derivation` four
  times, then `unused-lemma`:
  - paragraphs 1 to 4 state chain steps 2, 5, 1 and 3 again ("We check once more that for all
    real numbers $x$ and $y$, …"), at plan steps 3, 2, 13 and 5;
  - paragraph 5 adds the AM–GM inequality $2x \le x^2 + 1$ to the left side of chain step 7,
    where the chain applies a hypothesis ("Note the inequality: for all real numbers $x$ and
    $y$, …"), at plan step 4.

  Four paragraphs stand between the two derivation steps, and one stands among the chain's
  steps. In the formal file the five declarations precede the main one in the steps' order:
  `…_pad_2` (line 4), `…_pad_1` (8), `…_pad_5` (12), `…_pad_4` (16) and `…_pad_3` (20). Fifteen
  steps, `n_lemmas` 0. The commanded ratios are the achieved ones to two decimals, read from a
  probe at ratio 1 (`analysis/s2-generate-17/evidence/ratio-probe17.py`): 0.4 for the informal
  and pair cases (achieved 0.3978, 255 of 641 tokens) and 0.48 for the formal case (0.4757, 323
  of 679 tokens).
- The shapes of 0.10.0 were compiled as Lean probes first
  (`analysis/s2-generate-17/evidence/lean-probe/`).
- The files and manifests were produced by `syndeom-generate generate --dry-run` at engine commit
  `5774fed767a1a77d6bbd6367828a1e031f1e6529`, by two separate runs compared byte for byte (every
  `proof.md`, `Proof.lean` and `manifest.json` identical, every observation equal). The running
  binary's compiled input hashes were verified against the commit before each case
  (`analysis/s2-generate-17/evidence/goldens-production-report.json`). No producer input was
  edited, and no other cargo command ran, while either run was in flight.
- Every case's fidelity verdict is PASS. Every formal and pair file builds and prints `[propext,
  Classical.choice, Quot.sound]`. The audit tail lists each added declaration, and the main
  declaration's used-constants closure holds the main declaration alone, so every instance is
  confirmed by check T: `flaws_confirmed` is 2 for FLAW-0007 and 5 for FLAW-0013. The control
  has 386 informal tokens and 356 formal ones; the FLAW-0007 cases 485 and 486; the FLAW-0013
  cases 641 and 679.

The receipts are under the sessions' external evidence roots. Their digests and the runs are
recorded in `analysis/s2-generate-2/README.md`, `analysis/s2-generate-3/README.md`,
`analysis/s2-generate-4/README.md`, `analysis/s2-generate-5/README.md`,
`analysis/s2-generate-6/README.md`, `analysis/s2-generate-7/README.md`,
`analysis/s2-generate-8/README.md`, `analysis/s2-generate-9/README.md`,
`analysis/s2-generate-10/README.md`, `analysis/s2-generate-11/README.md`,
`analysis/s2-generate-12/README.md`, `analysis/s2-generate-13/README.md`,
`analysis/s2-generate-14/README.md`, `analysis/s2-generate-15/README.md`,
`analysis/s2-generate-16/README.md` and `analysis/s2-generate-17/README.md`.

The `engine_commit` in these manifests is the commit the producer ran from, and it is a fixed
input of the test. A later commit that changes the emitted bytes for some (config, seed) bumps
the producer's version (ADR-0011 D1). It does not rewrite these files.
