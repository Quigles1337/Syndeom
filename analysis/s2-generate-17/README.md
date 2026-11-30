# S2 implementation packet 17 — `s2_grammar` 0.10.0 (ADR-0011, Session 57, 2026-11-30)

This packet records the seventeenth implementation session of ADR-0011 (D11): `s2_grammar`
0.10.0, FLAW-0007 `unused` and FLAW-0013 on the grammar `ineq_chain` (D5, D6), built probes
first, as STATE's NEXT ordered (Al's ruling 6 on PR 43). It also holds the probes, a measurement
of how much material two readings leave an instance, the goldens' production and the mutation
checks. Nothing here is a result: no CLAIM, no fidelity sweep, no artifact under `corpora/`.

Branch `claude/s2-grammar-0.10.0`, from `main` `a7480ba23b2ecf5a265dc10b0becef9b33bc5773` (PR 43's
merge):

| Commit | What |
|---|---|
| `5774fed767a1a77d6bbd6367828a1e031f1e6529` | the 0.10.0 producer: `src/ineq.rs` (the atom instances, FLAW-0007 `unused`, FLAW-0013, one unit test), `src/grammar.rs` (the version, `realizes_on`, `GENERATOR_VERSION`), `src/lib.rs`, `tests/ineq_pad.rs` (new), `tests/ineq_hyp.rs`, `tests/grammar.rs`, the crate README |
| `543b4673cad49e87af64e68bfcae0bed272b0a18` | the 8 goldens of `s2_grammar` 0.10.0, produced at `5774fed7…`, the goldens README and the count (138 cases) |
| the record commit | this packet, ADR-0011 *Amendments*, STATE and HANDOFF Session 57 |

## The probes (STATE's NEXT, step 3)

`evidence/lean-probe/`. Eight shapes were written by hand before any change in the crate. An
authoring aid, `make_probes.py` (no result authority, SD10), concatenates hand-written blocks:
every expression in it was typed from the 0.9.0 short control golden and the atom table, and
nothing in it is computed. `run.sh` (byte-identical to packet 16's) compiles every probe one Lean
process at a time from `lean/`. Each probe ends with the harness's audit tail, and
`read_tail.py` reads the listing apart from the crate's `harness.rs`. There was one run,
2026-11-30T05:04:00Z–05:05:12Z (`probes-1.log`), after the ORIENT gate had ended.

| Probe | What it holds | Result |
|---|---|---|
| `s2u_control_no_lemma` | the 0.9.0 short control golden, with the audit tail | builds; `[propext, Classical.choice, Quot.sound]`; the tail lists the main declaration alone: its two `have` lines add no auxiliary constant |
| `s2u_control` | the same with chain step 2 stated as Lemma 1 and cited | builds; the tail lists the two declarations; the closure from the main one is both |
| `s2u_unused_bare` | three unused lemmas in **bare** form after the cited one: atoms the chain does not use, each from its own source (`0 ≤ y ^ 2 - 2 * y + 1`, `2 * x ≤ x ^ 2 + 1`, `\|x + y\| ≤ \|x\| + \|y\|`) | builds; all three listed and outside the closure; **two linter warnings**, `x` unreferenced at line 8 and `y` at line 12: a one-variable atom under `∀ x y : ℝ` |
| `s2u_unused_step` | four unused lemmas in **step** form: an atom added to a chain expression where the chain adds another (`e_0` and a square; `e_3` and the triangle inequality; `e_5` and AM–GM; `e_7` and a square) | builds, with no warning; all four listed and outside the closure |
| `s2u_padded` | five padding declarations on either side of the cited lemma: a chain step again; an instance the chain does not use; the lemma-cited step again, which is the lemma's claim under another name; a bare atom the chain uses; a bare atom it does not use | builds; all five listed and outside the closure; one warning, at the bare one-variable declaration (line 24) |
| `s2u_step_neg_abs` | the triangle inequality added to `e_8`, which carries no `\|x + y\|`, so the right side ends `+ \|x\| + \|y\| - \|x + y\|` | builds; outside the closure. Lean does not object |
| `s2u_restated_definition` | two restatements of the absolute value's definition as unused declarations (`abs_eq_max_neg`; `abs_of_nonneg` with `abs_of_neg`) | builds; both outside the closure |
| `s2u_hyp_atom_closed` | marked as expected to fail: a hypothesis atom's step, `e_5 ≤ e_6`, as a closed statement over all reals | fails as marked: `linarith failed` at line 10, the declaration's own proof line |

What the probes decided:
- **The shape.** A closed statement `theorem … : ∀ x y : ℝ, a ≤ b := by intro x y; linarith
  [hint]` builds for every hypothesis-free atom on every base tried, bases that carry `|x - y|`
  among them, beside a main declaration with binders and `have` lines, and with no new import.
- **Check T on a file with `have` lines.** A `have` adds no auxiliary constant. The audit tail
  lists exactly the file's declarations. The closure from the main declaration is itself and
  the lemmas it cites, and every added declaration lies outside it. Check T reads such a file
  as it reads `ring_chain`'s.
- **A hypothesis atom is never stated closed.** Its step is false where the assumptions fail,
  and no hint closes it.
- **A bare one-variable atom draws a linter warning** under `∀ x y : ℝ`. Six of the ten atoms
  mention one variable. The step form drew none.
- **A paragraph may repeat a cited lemma's claim** under another declaration name.
- **Lean accepts a negative absolute-value term and a restated definition.** Whether to build
  either is not Lean's to decide (readings 211 and 215).

## How much material each reading leaves (measured before the design)

STATE's NEXT says: "On `ineq_chain` the material is an atom instance the chain does not use."
Two readings were measured on the 0.9.0 derivation, which 0.10.0 does not change, over seeds 0
to 199 (`evidence/availability/`: a scratch crate outside the engine workspace that calls the
crate's `derive_with`; `availability.txt` is its output):

| (`n_steps`, `n_lemmas`) | **Bare**: seeds with ≥ 1, ≥ 2, ≥ 4 atoms no step adds; mean | **Step**: instances, minimum and mean | chain steps with a hypothesis-free atom: seeds with none; minimum |
|---|---|---|---|
| (1, 0) | 200, 200, 200; 9.11 | 7; 7.8 | 22; 0 |
| (2, 0) | 200, 200, 200; 8.37 | 14; 15.8 | 7; 0 |
| (4, 0) | 200, 200, 200; 6.99 | 28; 32.1 | 0; 1 |
| (8, 0) | 200, 200, 185; 4.87 | 56; 65.2 | 0; 4 |
| (16, 0) | 196, 163, 26; 2.39 | 118; 134.0 | 0; 8 |
| (24, 2) | 147, 67, 0; 1.14 | 174; 202.0 | 0; 14 |
| (32, 4) | 93, 16, 1; 0.56 | 238; 271.1 | 0; 20 |
| (64, 8) | 7, 0, 0; 0.04 | 521; 546.6 | 0; 47 |
| (128, 16) | 0, 0, 0; 0.00 | 1,059; 1,098.0 | 0; 98 |
| (256, 32) | 0, 0, 0; 0.00 | 2,170; 2,205.2 | 0; 201 |

- **Bare**: a hypothesis-free atom of the table that no chain step adds. A chain draws its
  atoms from the same table, so the material runs out with length: at 64 steps 7 seeds of 200
  have one such atom, and from 128 steps none has.
- **Step**: a hypothesis-free atom added to the left side of a chain step that adds another
  increment, where that left side carries the atom's absolute-value source. The column counts
  instances; two of them at one step may state one inequality, and the producer counts
  inequalities (at least five per chain step; tested).
- The last column is the material of a `re-derivation` under the step reading.

The step reading was built (reading 209).

## What was built

- **The atom instance** (`engine/generate/src/ineq.rs`, `AtomInstance`; ADR-0011 D5, D6): a
  hypothesis-free atom of `ATOMS` added to the left side of chain step `c`, the inequality
  `e_{c-1} ≤ e_{c-1} + increment`. It holds for all real `x` and `y`, whatever the instance
  assumes. Its `source` is the module (`SOURCE_0_10_0`).
  - `unused_instances`: at each step, every atom whose increment is not the one the chain adds
    there and whose absolute-value source the step's left side carries. Such an inequality is
    no step of the chain: `e_0..e_n` are pairwise distinct.
  - `used_instances`: each chain step whose own atom is hypothesis-free.
  - A square of a difference and the AM–GM atom of the same pair have one increment. At one
    step they state one inequality, so drawing either removes both, and the material is counted
    in inequalities (`inequalities`).
- **FLAW-0007 `unused`** (`insert_unused`; readings 209–214): `count` (1 to 32) lemma steps,
  each stating an instance the chain does not use, drawn without replacement on
  `injector/FLAW-0007/1`. They follow the cited lemmas and are numbered after them; the
  derivation steps and the chain follow unchanged. A lemma has a cited lemma's text and proof
  (`stated_lemma`, which `lemma_step` now shares). Each is its own instance, cosmetic and
  `YES-TOOLING`, confirmed by check T. The dials carry `count`, `length_steps`, `site`, `atom`,
  `chain_step`, `base_step`, `inserted`, `replaced` (null), empty `original_steps` /
  `original_fragments` and, in the formal file, `declaration`.
- **FLAW-0013** (`pad`; readings 215–218): `count` (1 to 32) paragraphs with their unused
  declarations `…_pad_<i>`, drawn on `padding`. Per paragraph: a kind among the spec's kinds
  that still have material; an instance of that kind, without replacement; then, under `drawn`,
  a position before a step of the plan as it then stands. `re-derivation` states a chain step
  again ("We check once more that for all real numbers $x$ and $y$, …"); `unused-lemma` states
  an instance the chain does not use ("Note the inequality: for all real numbers $x$ and $y$,
  …"). The informal record is `NO` over the whole step, the formal one `YES-TOOLING` at the
  declaration's first line. The dials carry the spec's dials, `ratio`, `site`, `kind`, `atom`,
  `chain_step`, `base_step`, `inserted`, `replaced` (null) and, in the formal file,
  `declaration`.
- **`src/grammar.rs`:** `GrammarVersion::V0_10_0` (`generate` emits 0.10.0); `realizes_on`
  (`ineq_chain`: FLAW-0007 and FLAW-0013 from 0.10.0). No draw of the derivation changes, so a
  0.10.0 instance is its 0.9.0 instance. `ring_chain`'s bytes and draws are its 0.7.0 ones.
- **`src/template.rs` is untouched.** `assemble` measures the new records by the paths
  `ring_chain` 0.2.0 already uses.
- **Refusals:** FLAW-0007 `vacuous` (`s2_template`-only, D6), a severity other than cosmetic,
  an explicit site, `count` outside 1 to 32, `length_steps` other than 1, any other dial;
  FLAW-0013's kinds without material, an empty or repeated kinds list, `count` outside 1 to 32,
  a placement other than `before` or `drawn`, a `sub_variant`, an explicit site, any other
  dial, a positive ratio without the spec or the spec with ratio 0; for either class a `count`
  beyond the inequalities the instance has, with that number in the message; two specs; both
  classes on `ineq_chain` under 0.8.0 and 0.9.0.

## The goldens (STATE's NEXT, step 5; reading 221)

At (8, 0) and seed 7: the control, informal and formal; FLAW-0007 `unused` with `count` 2,
informal, formal and pair; FLAW-0013 with both kinds, `count` 5 and `drawn`, informal, formal
and pair. They were produced by `generate --dry-run` at `5774fed7…`
(`evidence/goldens-run17.py`), on the clean committed tree, under the external root
`C:\Users\LEET\Codex\Temp\syndeom-s2-grammar-0100-20261130T0529Z\`:

| Run | Directory | When (UTC) | Result |
|---|---|---|---|
| ratio probe | `ratio-probe` | 05:29:01Z–05:29:37Z | the FLAW-0013 config at ratio 1, informal and formal: FAIL verdicts by design; achieved 0.3978 (255 of 641 tokens) and 0.4757 (323 of 679) (`evidence/ratio-probe-summary.txt`, `evidence/ratios.json`) |
| A | `goldens-17a` | 05:29:44Z–05:32:23Z | 8 cases, exit 0, fidelity PASS (`evidence/goldens-run17a-summary.txt`) |
| B | `goldens-17b` | 05:32:23Z–05:35:03Z | 8 cases, exit 0, fidelity PASS (`evidence/goldens-run17b-summary.txt`) |

No producer input was edited, and no other cargo command ran, while a run was in flight (Al's
standing rule on PR 40). `evidence/goldens-copy17.py` compared A and B byte for byte: every file
and observation is identical, there is one engine commit, and every verdict is PASS. It checked
each case's shape and placed A's outputs under `engine/generate/tests/goldens/ineq_chain/`. Its
report is `evidence/goldens-production-report.json` (SHA-256
`4491525b99aab9319065b43e83c11107e6046f349e92c48c3600412ceaa04c27`, 36,930 bytes). The SHA-256
of the sorted list of the eight `receipt.json` digests is `96a7255f…8ce9` (A) and
`39c70bb1…be0a` (B); the receipts differ in their timings.

| Case | Artifact id | What it holds |
|---|---|---|
| control, informal / formal | `…-4ea5a77decdd-s7` / `…-215acd8877e6-s7` | the 0.9.0 short control's `proof.md` and `Proof.lean`, byte for byte: ten plan steps, 386 informal tokens, 356 formal; builds with the standard three |
| FLAW-0007 `unused`, informal / formal / pair | `…-49b673ed1d59-s7` / `…-8b7f4db22e08-s7` / `…-7591d9464721-s7` | Lemma 1 adds the triangle inequality to the left side of chain step 1 (`base_step` 5; line 4); Lemma 2 adds AM–GM for `x` and `1` to that of chain step 5 (`base_step` 9; line 8); plan steps 1 and 2; twelve steps, `n_lemmas` 2; 485 and 486 tokens; `flaws_confirmed` 2 |
| FLAW-0013, informal / formal / pair | `…-4c761c74ac8a-s7` / `…-8c64b43e457f-s7` / `…-6bbe044dd042-s7` | four `re-derivation`s (chain steps 2, 5, 1, 3 at plan steps 3, 2, 13, 5) and one `unused-lemma` (AM–GM for `x` and `1` at chain step 7; plan step 4); declarations `…_pad_2`, `_1`, `_5`, `_4`, `_3` at lines 4, 8, 12, 16, 20; fifteen steps; ratio 0.3978 against a commanded 0.4 (informal, pair) and 0.4757 against 0.48 (formal); `flaws_confirmed` 5 |

The ids are `s2_grammar-v0.10.0-<config_hash[0:12]>-s7`. The control's config hashes are
0.9.0's. Every flawed case names the formal control as its truth's reference. Every formal and
pair file builds with `[propext, Classical.choice, Quot.sound]`, and the main declaration's
used-constants closure holds the main declaration alone.

## Evidence that the material does what the records say

- **A Lean pre-check before the producer was committed** (the orientation root's `precheck/`):
  seven files the working tree prepared, each compiled once with the audit tail, one process at
  a time. FLAW-0007 at (8, 0) with 2 lemmas, at (24, 2) with 13, at (1, 0) and seed 5 with all
  7, and at (256, 32) with 32 (42 s); FLAW-0013 at (8, 0) with 3 drawn paragraphs, at (24, 2)
  with 32 before, and at (256, 32) with 32 drawn (43 s). All seven build with the standard
  three and no warning; every added declaration is listed and outside the closure, which holds
  the main declaration and the cited lemmas. The first run's three padding files were empty
  because the reading aid mis-parsed its own arguments; the aid was corrected and they were
  rerun (`precheck-1.log`, `precheck-2.log`). The crate was not involved.
- **Tests** (`tests/ineq_pad.rs`, 8, new; one unit test in `src/ineq.rs`; `tests/ineq_hyp.rs`,
  11, now naming 0.9.0; `tests/grammar.rs`, 18, its version facts at 0.10.0; the crate's 85 in
  all, the workspace's 183):
  - the material over 40 seeds and seven lengths: the crate's enumeration equals one written
    from the definition; every instance is hypothesis-free, true at every grid point whatever
    the instance assumes (an evaluator written apart from the crate's), and no step of the
    chain; no faithful expression and no right side has a negative absolute-value term; five to
    seven inequalities per step; `inequalities` against a count of distinct rendered claims;
  - FLAW-0007 `unused` over six configurations and five seeds each: the plan is the control's
    with the lemmas after the cited ones; every lemma written out apart from the crate, in a
    cited lemma's words; the draws reproduced on the label; no two lemmas with one claim, none
    with a cited lemma's or a chain step's; nothing citing them; the dials, key for key;
    `base_step` naming the control's chain step; the records and their locations; the formal
    file the control's head, the added declarations, and the control's main declaration byte
    for byte; check T refusing confirmation when the main declaration uses a lemma, directly or
    through an auxiliary constant, and without a listing; the informal-only and formal-only
    targets;
  - FLAW-0013 over seven configurations and four seeds each, up to 32 paragraphs: the padded
    plan without its paragraphs is the control's; the draws reproduced apart from the crate
    (kind, instance, position); the material by kind; the texts and declarations; the dials;
    the records, informal `NO` and formal `YES-TOOLING`; the ratio and the FAIL verdict of an
    unreachable one; a paragraph between two derivation steps; both kinds drawn;
  - the refusals of both classes, with their messages; a count at and beyond the instance's
    material on forty one-step chains, some of which have no closed step to re-derive;
  - determinism, the dispatch and the version; a 256-step chain with 32 unused lemmas, and
    with 32 paragraphs, whose lines the test bounds at 400 characters;
  - for 180 configurations, the bytes and the injected instance under 0.10.0 are 0.9.0's, or
    both versions refuse in the same words; `ring_chain` under 0.10.0 is its 0.7.0 self,
    FLAW-0007 and FLAW-0013 included.
- **Mutations** (`evidence/mutations/`, `mutate17.py`). Each mutation was applied to one source
  file, the tests run, and the source restored byte for byte.
  - **First run** (`run-1/`; `ineq.rs` SHA-256 `daa00edb…ef2f`): eighteen mutations, seventeen
    of which fail a test. **One passed every test:** `ineq::prepare`'s own version gate for
    FLAW-0007 opened one version early. `grammar::prepare_with` asks `realizes_on` first, so no
    config reaches that gate from outside the crate, and the refusal test was satisfied by the
    outer check. The same is true of 0.9.0's gate for FLAW-0005.
  - **The fix:** one unit test in `src/ineq.rs`, the crate's first in-source test, calls
    `prepare` directly and requires each gate's refusal under every earlier version.
  - **Second run** (the logs beside the script; `ineq.rs` `9a4f1e82…c42a`, `grammar.rs`
    `710aa236…fdcc`): nineteen mutations, one added for FLAW-0013's gate, on the final sources
    with the unit tests included. Every one fails a test.
  - What the nineteen break: the chain's own step offered as unused; a negative absolute-value
    term admitted; two lemmas with one inequality; the lemmas before the cited ones; another
    label, for either class; `base_step` ignoring the unused lemmas; either count check
    dropped; the material counted in instances; a re-derivation drawn from the unused
    instances; a hypothesis atom's step re-derived; a kind without material drawn; `before`
    reversed; a position after the last step; the two lead-ins swapped; `realizes_on` one
    version early; either module gate one version early.
- **The 130 earlier goldens** regenerate byte for byte under the versions they name, with
  `lemma_step` now built by the shared `stated_lemma`.

## `cargo audit` and `cargo deny check` (D10)

- `cargo audit` (0.22.2; 2026-11-30T05:36:38Z; advisory-db
  `05e4504a7e156a2c313ce29dd5b4c15cd76ce1dc`, 1,590 advisories; 35 crate dependencies) found no
  vulnerability (`evidence/cargo-audit.txt`).
- `cargo deny check` (0.20.2; 05:36:40Z): advisories, bans, licenses and sources ok
  (`evidence/cargo-deny-check.txt`).
- Both ran after the production runs had ended. `engine/Cargo.lock` is unchanged since `main`,
  so `engine/deny.toml` is unchanged.

## Security review of the new code (`rust-security-audit`, D10)

**Scope:** the diff of `5774fed7…` against `a7480ba2…` under `engine/generate/src/`: `ineq.rs`
(the atom instances, `insert_unused`, `pad`, the shared `stated_lemma`, the unit test),
`grammar.rs` (the version, `realizes_on`, `GENERATOR_VERSION`) and `lib.rs` (docs). The threat
model is packet 1's. The crate is an offline research CLI, and its assets are the integrity of
generated ground truth and the operator's machine. New in this revision are an enumeration of
material over the instance's own chain, two injectors that insert steps, and two integer dials
that size the insertion.

**Pre-scan (Phase 1):**
- `cargo audit` and `cargo deny check` are clean, with no dependency added.
- `#![forbid(unsafe_code)]` stands in `lib.rs`, and `ineq.rs` has no `unsafe` token.
- clippy at `-D warnings` is clean. `clippy::pedantic`, read as information, puts 72 warnings on
  `ineq.rs` (62 in packet 16), all of style. None concerns behavior.
- `cargo-geiger` is not adopted (Al's ruling on PR 37). Miri is not available for the pinned
  toolchain.

**Panic and index sweep (2C).** The one added `expect` and the one `expect_err` are in the
`#[cfg(test)]` module; no producer line holds `unwrap`, `expect`, `panic!`, `todo!`,
`unimplemented!` or `unreachable!`. The new indexes:
- `instance_sides` reads the table and the derivation with `get` and refuses an instance that
  names no chain step or no atom;
- `unused_instances` pairs each step's atom with its left side by `zip`, with no index;
- `pool.remove(stream.below(pool.len()))` follows a check that the pool is not empty, and
  `pool[..k]` takes `k` from `enumerate`;
- `spec.dials["count"]`, `["length_steps"]`, `["kinds"]` and `["placement"]` (a
  `serde_json::Map` index, which panics on a missing key) sit behind `exact_keys`;
- `plan.steps.insert(site - 1, …)` inserts at `m + i - 1`, at most the plan's length;
  `steps.insert(position, …)` at `instance - 1`, at most the current length, or at a draw below
  it;
- `live[stream.below(live.len())]` follows a check that `live` is not empty, and
  `pools[which]` takes `which` from `live`;
- `faithful_at.get(…)` and `checked_sub` refuse where an index or a difference could not exist.

**Integer arithmetic (2I).** Both counts are bounded at 32 before any use. Plan indexes are
bounded by the plan's length (at most 256 + 32 + 2 + 32). A pool holds at most ten instances per
chain step, and `inequalities` compares each instance with the earlier ones of its own step.

**Serde and the config (2F).** No new config key. FLAW-0007's dials are exact (`count`,
`length_steps`) and FLAW-0013's are exact (`kinds`, `count`, `placement`). The kind names are
parsed by `serde_json::from_value::<PaddingKind>`, the counts by `as_u64` with a range filter,
the placement by comparison with two constants. `atom`, `chain_step` and `base_step` are written
by the injectors and refused as config dials by the exact-keys check, as 0.9.0's recorded dials
are; the reserved names in `template.rs` are unchanged. The config's `padding_ratio` enters no
generation decision: it is copied into the records and compared in `measure`.

**Subprocesses and `verify`:** unchanged. No config text reaches a proof file: every byte comes
from the atom table, the renderers and four fixed templates, and a declaration's name is built
from an integer.

**Ground truth (logic, SD1).** An unused lemma and a padding paragraph are true for all reals:
every atom of `ATOMS` is, and the test checks each instance on the grid apart from the crate;
the kernel checks it when a formal file builds. The proof stays valid and `correct` stays true:
both classes are cosmetic. "Unused" is confirmed only by check T on the observed build. "The
chain does not use it" is by construction: the injector adds no citation, and the inequality is
no chain step.

**Determinism.** `Vec` only; the pools are listed by step and then in table order; no map is
iterated for output. The labels are `ring_chain`'s (`injector/FLAW-0007/1`, `padding`); an
artifact has one grammar, so no stream is shared.

No new finding. **FINDING-018** (informational, backlog: functions that trust their callers'
preconditions) stands, and its scope does not grow: the new public functions refuse or cannot
index out of range. FINDING-015 does not extend to the grammar (packet 8). FINDING-016 and
FINDING-017 (informational, backlog) stand. FINDING-006 (accepted risk), FINDING-007 (backlog),
FINDING-009, FINDING-010, FINDING-012 and FINDING-013 (accepted) stand as packets 1–16 record
them.

## Implementation readings, flagged for Al

None of these changes ADR-0011's text. Each is how this implementation reads it. They continue
packet 16's numbering.

209. **The material is an atom added where the chain adds another: a step the chain does not
     take.** STATE's NEXT says "an atom instance the chain does not use". It can be read two
     ways. *Bare:* an atom of the table that no chain step adds, stated from its own source
     (`2x ≤ x^2 + 1`), the nearest analogue of `ring_chain`'s "a seed form the instance does not
     use". *Step:* a hypothesis-free atom added to the left side of a chain step at which the
     chain adds another increment. The step reading was built, for two measured reasons. Under
     the bare reading the material runs out with length, because a chain draws from the same
     ten atoms: 7 of 200 seeds have one at 64 steps, and none has from 128 steps on, so the
     class would have no cell there. And a bare one-variable atom under `∀ x y : ℝ` draws a
     linter warning that no cited lemma of the same file draws. The bare reading is listed, not
     taken. **This is the reading most likely to be ruled otherwise.**
210. **What the 0.10.0 material is**, recorded as Al's ruling 3 on PR 43 asks of a class's
     material:
     - an unused lemma has a cited lemma's words and proof. It differs in that no step says
       "By Lemma N" of it; it is numbered after the cited lemmas (reading 214); and its right
       side is stated by no other step, while its left side is a chain expression;
     - a count of lemma steps separates a FLAW-0007 artifact from its own control, and not from
       a control commanded with more lemmas;
     - a padding paragraph opens with one of two fixed lead-ins;
     - in the formal file the declaration's name says what it is (`…_unused_<i>`,
       `…_pad_<i>`), as on `ring_chain` since 0.2.0 and in the template since 0.3.0. A detector
       that reads names needs no usage analysis. Whether names are normalized before a detector
       sees a formal file is S3's cell design to settle; nothing here decides it.
     - Not built: a lemma used only by another unused lemma (`length_steps` above 1), which
       would make "cited" and "used" differ.
211. **Hypothesis-free atoms only, and only where the left side carries the atom's
     absolute-value source.** A hypothesis atom's step is false outside the assumptions, so it
     is no closed statement. The triangle inequality is added only where the left side has an
     `|x + y|` to consume: elsewhere the right side would end `- |x + y|`, and no faithful chain
     expression has a negative absolute-value term. Lean accepts either; the rule keeps an
     unused lemma's expressions in the chain's own shape.
212. **One inequality is stated once.** A square of a difference and its AM–GM atom add one
     increment, so at one step they state one inequality with two notes. Drawing either removes
     both. The material is counted in inequalities, and a refusal names that count.
213. **`count` is 1 to 32 on `ineq_chain`**, the lemma range's bound; on `ring_chain` the
     thirteen other forms bound it. An instance with less material refuses: a one-step chain
     leaves five to seven inequalities.
214. **The unused lemmas follow the cited lemmas and precede the derivation steps**, numbered
     after the cited ones (reading 100, carried). No faithful step changes and no cited lemma is
     renumbered. In the formal file every lemma precedes the main declaration, away from its
     `have` lines. A plan index of a derivation or chain step grows by `count`.
215. **Which of D5's four kinds `ineq_chain` has material for.** A `re-derivation` is a chain
     step whose own atom is hypothesis-free, stated again; an `unused-lemma` is an instance the
     chain does not use. `restated-definition` is refused: the plan states no definition. The
     probes show that the absolute value's definition can be restated as an unused declaration;
     it would be hand-authored text, usable only where the statement carries an absolute value,
     and it was not built. Under Al's ruling on reading 105 it is a later version if he wants
     it. `verbose-rewrite` is refused: a verbose rewrite of a chain step would be the step
     again, which is what a `re-derivation` is here.
216. **The padding draws are without replacement.** `ring_chain` draws with replacement,
     because a repeated form meets a fresh presentation. Here an instance has one rendering, so
     a repeated draw would repeat a paragraph byte for byte. Per paragraph the draws are: a kind
     among the spec's kinds that still have material, in the spec's order; an instance of that
     kind; then, under `drawn`, the position. A named kind without material in the instance is
     passed over, not refused: `kinds` names what is eligible (D5: `kinds ⊆`). A `count` beyond
     the material of the named kinds together is refused.
217. **A re-derivation may repeat a cited lemma's claim.** When the step it states is
     lemma-cited, the paragraph's declaration has the lemma's claim under another name, and the
     informal file states the inequality three times. Lemma-cited steps were not excluded.
218. **The records carry `atom`, `chain_step` and `base_step`** where `ring_chain`'s carry
     `seed_form`: the atom's id; the chain step whose left side the statement starts from,
     numbered in the chain; and that step's plan index in this artifact. The draw is reversible
     from the first two. The reserved dial names are unchanged: the exact-keys check refuses
     the three as config dials.
219. **Commanded `n_lemmas` counts the unused lemmas, and `n_steps` counts them and the
     paragraphs**, with the derivation steps (D8; readings 109 and 195, carried).
220. **A 0.10.0 instance is its 0.9.0 instance.** No draw of the derivation changes, so for a
     0.9.0 config only the version, the id and the manifest differ. The control is among the
     goldens all the same, so that the flawed cases' truth reference names a golden (reading
     108).
221. **The goldens.** One length, (8, 0), where seed 7 has both derivation steps. FLAW-0013 has
     `count` 5: at seed 7 the kind draw gives `re-derivation` four times, so a smaller count
     would hold one kind. Eight cases, and no long one.
222. **`lemma_step` shares its words and proof with the unused lemma** (`stated_lemma`,
     `closed_text`, `closed_claim`, `closed_proof`), so the two cannot drift apart. The 130
     earlier goldens regenerate byte for byte.
223. **`GENERATOR_VERSION` was stale.** `grammar.rs` held `"0.8.0"`, which 0.9.0 had not moved.
     No code reads the constant, so no byte depended on it. It is `"0.10.0"`, and a test pins
     it to the current version.
224. **The crate has its first in-source unit test**, for the module's own version gates, which
     no integration test can reach (*Mutations*). The gate runs it with every other test.
225. **The labels are `ring_chain`'s**, `injector/FLAW-0007/1` and `padding`: a label names the
     injector, not the grammar (D4).
226. **NEXT is proposed, not ruled:** `s2_grammar` 0.11.0, FLAW-0009 `axiom` on `ineq_chain`, in
     the order `ring_chain` took its classes (its 0.3.0), probes first. For the widening of the
     hypothesis material that Al's ruling 3 on PR 43 orders before FLAW-0011, the executor
     proposes a version of its own after `ineq_chain`'s FLAW-0009, FLAW-0010, FLAW-0003 and
     FLAW-0004. Al may prefer another class, another grammar or an earlier widening.
