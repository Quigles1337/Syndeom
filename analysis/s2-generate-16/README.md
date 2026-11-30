# S2 implementation packet 16 — `s2_grammar` 0.9.0 (ADR-0011, Session 56, 2026-11-29)

This packet records the sixteenth implementation session of ADR-0011 (D11): `s2_grammar` 0.9.0,
hypothesis atoms on the grammar `ineq_chain` and FLAW-0005 `unshown` on them (D5, D6), built
probes first, as STATE's NEXT and Al's rulings on PR 39 ordered. It also holds the probes, the
goldens' production and the mutation checks. Nothing here is a result: no CLAIM, no fidelity
sweep, no artifact under `corpora/`.

Branch `claude/s2-grammar-0.9.0`, from `main` `d30456576497e565263e19d89110f82407c226b9` (PR 42's
merge):

| Commit | What |
|---|---|
| `e3c4fa6ed9fd021246f191c889bb8f3cb24a54e6` | the 0.9.0 producer: `src/ineq.rs` (the hypothesis atoms, the derivation steps, FLAW-0001 under assumptions, FLAW-0005 `unshown`), `src/grammar.rs` (the version, `realizes_on`), `src/template.rs` (`assemble`'s branch for the `unshown` record), `src/lib.rs`, `tests/ineq_hyp.rs` (new), `tests/ineq.rs`, `tests/grammar.rs`, the crate README |
| `85e08a94344b2115788ec9ceddfc1d42403d7efd` | the 10 goldens of `s2_grammar` 0.9.0, produced at `e3c4fa6e…`, the goldens README and the count (130 cases) |
| `d2e3a8be6b495af804550759993d1cbf0909b520` | `tests/ineq_hyp.rs`: the "stated nowhere" check can now fail (a mutation finding, below) |
| the record commit | this packet, ADR-0011 *Amendments*, STATE and HANDOFF Session 56 |

## The probes (STATE's NEXT, step 3)

`evidence/lean-probe/`. The shapes were written by hand before any design in the crate. A small
authoring aid, `make_probes.py` (no result authority, SD10), computes the merged normal forms of a
few hand-chosen chains and writes each probe. `run.sh` (byte-identical to packet 15's) compiles
every probe one Lean process at a time from `lean/`, and each output lands beside its probe.
There was one run, 2026-11-29T19:53:13Z–19:54:59Z (`probes-1.log`), after the ORIENT gate had
ended.

| Probe | What it shows | Result |
|---|---|---|
| `s2h_atoms` | each named theorem applied to a hypothesis a `have` derives from the binders; each closing a merged chain step by `linarith` with the application as the one hint; other derivations; five shapes marked as expected to fail | the applications and the steps build; four of the five marked shapes fail as marked (lines 33, 36, 38, 40); **the fifth builds**: `positivity` proves `0 ≤ x - y` from `hxy : y ≤ x` (line 30), so the marker at line 29 is wrong |
| `s2h_sub_control` | a 4-step control, `\|x - y\| = x - y` under `y ≤ x` at step 2 | builds; `[propext, Classical.choice, Quot.sound]` |
| `s2h_sub_unshown` | the same without the `have` line | one error, line 6 (the application): `Unknown identifier` |
| `s2h_add_control` | `\|x + y\| = x + y` under `0 ≤ x` and `0 ≤ y`, at step 1 | builds; the same three axioms |
| `s2h_add_unshown_first` | the same without the `have` line: the application is the `calc` opening line | one error, line 5 |
| `s2h_cancel_control` | a non-zero divisor: `x * y ^ 2 / y ^ 2 = x` under `y ≠ 0`, by `mul_div_cancel_right₀ x h` with `h : y ^ 2 ≠ 0` from `pow_ne_zero 2 hy0`, applied twice, the last step an application | builds; the same three axioms |
| `s2h_cancel_unshown_shared` | the same without the `have` line | two errors, lines 6 and 8, one per application, in order |
| `s2h_mixed_control` | 12 steps, two cited lemmas, all four hypotheses | builds; the same three axioms |
| `s2h_mixed_unshown_one_of_four` | one of the four `have` lines removed | one error, line 21, the application of that hypothesis; the other three unaffected |
| `s2h_mixed_unshown_shared` | a hypothesis applied at steps 2 and 10 removed | two errors, lines 17 and 25 |
| `s2h_sub_have_inside_calc` | the `have` line after chain step 2 | fails: `Unknown identifier` at line 6, then the `have` is read as part of the `calc` term (line 7), then the theorem-level goal |
| `s2h_sub_inline` | the hypothesis proved inside the hint, `abs_of_nonneg (sub_nonneg.mpr hxy)` | builds: there is no `have` line to remove |

What the probes decided:
- **Which tactic closes which new atom:** `linarith` with the named theorem applied to the derived
  hypothesis as the one hint — `abs_of_nonneg h` for an absolute value, `mul_div_cancel_right₀ x
  h` for a cancelled quotient. `linarith` alone fails on both.
- **The imports:** none new. `abs_of_nonneg`, `sub_nonneg`, `add_nonneg`, `pow_ne_zero` and
  `mul_div_cancel_right₀` resolve under `Mathlib.Basic.Real.Basic` and `Mathlib.Tactic.Linarith`.
- **The hypothesis's form:** the statement carries the assumption as a binder (`(hxy : y ≤ x)`),
  and the theorem's hypothesis is another proposition (`0 ≤ x - y`), derived by a term. The
  binder is not accepted in its place (type mismatch, lines 38 and 40 of `s2h_atoms`).
- **Where the `have` stands:** before the `calc` block. After a `calc` step it breaks the block.
- **Check K:** with the `have` line removed, the first error in output order is `Unknown
  identifier` at the first application's `calc` line, with no cascade: no other step fails and
  no theorem-level error follows. Every further application of the same hypothesis reports its
  own error, in order. Lean prints the message as `error(lean.unknownIdentifier):`; the
  harness's parser reads `: error` and takes it.
- **Proved inline, there is nothing to remove:** D5's shape needs the `have`.

## What was built

- **The hypothesis atoms** (`engine/generate/src/ineq.rs`; ADR-0011 D6: "hypotheses (for example
  a non-zero divisor) give FLAW-0005 its sites"; readings 189–191): two atoms after the ten of
  0.8.0, each applying `abs_of_nonneg` to a hypothesis that a step of its own derives from
  assumptions the statement carries:
  - `|x - y| = x - y`, from `0 ≤ x - y`, derived from `y ≤ x` by `sub_nonneg.mpr hxy`;
  - `|x + y| = x + y`, from `0 ≤ x + y`, derived from `0 ≤ x` and `0 ≤ y` by `add_nonneg hx hy`.

  Each consumes its absolute value, which `e_0` carries, and is an equality where its hypothesis
  holds. The new absolute value `|x - y|` is ordered after `|x + y|`. Neither atom carries a
  constant.
- **The statement and the plan** (readings 191, 192): an instance that uses a hypothesis atom
  states its assumptions ("For all real numbers $x$ and $y$ with $y \le x$, …") and carries
  them as binders after `(x y : ℝ)`. The plan is the lemma steps, then one derivation step per
  hypothesis in order of first application (`Since $y \le x$, $x - y \ge 0$.` and `have
  h_x_sub_y : 0 ≤ x - y := sub_nonneg.mpr hxy`), then the chain. An instance that uses none is
  stated as in 0.8.0.
- **The derivation** (`derive_with`; readings 193, 194): the lemma sites as 0.8.0 draws them;
  step k's atom on the same label, below the twelve atoms, or below the ten when a lemma states
  the step. Under 0.8.0 the derivation is 0.8.0's.
- **FLAW-0001 under assumptions** (reading 201): `witness_where` searches the grid points at
  which the instance's assumptions hold. A site's plan index counts the derivation steps.
- **FLAW-0005 `unshown`** (`inject_unshown`; D5; readings 196–200, 202, 203): one derived
  hypothesis, drawn on `injector/FLAW-0005/1` among those the chain applies, loses its derivation
  step. The record sits at the first application: an omission point `[0, 0]` in the informal
  file, its `calc` line in the formal one, gap, `YES-KERNEL`. The dials carry `mode`, `site`,
  `theorem`, `hypothesis`, `control_site`, `applications`, `removed_step`, `inserted` (null),
  `replaced`, `original_steps` / `original_fragments`, `application` and, informally,
  `hypothesis_text`.
- **`assemble`** (`src/template.rs`; reading 204): one branch for FLAW-0005 with `mode`
  `unshown`. The informal record is confirmed when the site is the recorded application, the
  removed step stated the hypothesis, and no step of the file is that step or states the
  hypothesis. The formal record is check K with the `have` line in no line of the file. No other
  class's path changes: the 120 earlier goldens regenerate byte for byte.
- **`src/grammar.rs`:** `GrammarVersion::V0_9_0` (`generate` emits 0.9.0); `realizes_on`
  (`ineq_chain`: FLAW-0001 from 0.8.0, FLAW-0005 from 0.9.0). `ring_chain`'s bytes and draws
  under 0.9.0 are its 0.7.0 ones.
- **Refusals:** FLAW-0005 `violated` (`s2_template`-only, D6), a `sub_variant`, a severity other
  than gap, any dial but `mode`, an instance that applies no derived hypothesis, an explicit site
  that is not a first application; every class but FLAW-0001 and FLAW-0005, padding and two
  specs, as before; FLAW-0005 under 0.8.0.

## The goldens (STATE's NEXT, step 5; reading 205)

The controls at (8, 0) and (24, 2), informal and formal; FLAW-0005 `unshown` at (8, 0), informal,
formal and pair; FLAW-0001 `propagated` with the `sign` perturbation at (8, 0), informal, formal
and pair; all at seed 7. They were produced by `generate --dry-run` at `e3c4fa6e…`
(`evidence/goldens-run16.py`), on the clean committed tree:

| Run | Directory under the external root | When (UTC) | Result |
|---|---|---|---|
| A | `goldens-16a` | 20:08:12Z–20:10:57Z | 10 cases, exit 0, fidelity PASS (`evidence/goldens-run16a-summary.txt`) |
| B | `goldens-16b` | 20:10:57Z–20:13:37Z | 10 cases, exit 0, fidelity PASS (`evidence/goldens-run16b-summary.txt`) |

No producer input was edited while either run was in flight (Al's standing rule on PR 40).
`cargo audit` and `cargo deny check` ran during run A; they read `engine/Cargo.lock` and
`engine/deny.toml` and write nothing under the input set. `evidence/goldens-copy16.py` compared A
and B byte for byte: every file and observation is identical, there is one engine commit, and
every verdict is PASS. It checked each case's shape and placed A's outputs under
`engine/generate/tests/goldens/ineq_chain/`. Its report is
`evidence/goldens-production-report.json` (SHA-256
`9e85e4d638d33ec1b9069a8ea1bc4d63afb3a089c29e91e046938e35b948c283`, 48,950 bytes).

| Case | Artifact id | What it holds |
|---|---|---|
| control short, informal / formal | `…-4ea5a77decdd-s7` / `…-215acd8877e6-s7` | "For all real numbers $x$ and $y$ with $y \le x$, $x \ge 0$ and $y \ge 0$, $2xy + 2\|x + y\| + \|x - y\| \le 5x^2 + 3y^2 + 3x + y + 2$"; ten plan steps: two derivations, then eight chain steps, the last three applications; 386 informal tokens; the formal one builds with the standard three |
| control long, informal / formal | `…-a54a1ff89bfd-s7` / `…-5863c0b40ac8-s7` | 24 chain steps, 2 lemmas, 2 derivations (28 plan steps); 1,217 informal tokens; builds with the standard three |
| FLAW-0005 `unshown`, informal / formal / pair | `…-c34b64fef3a9-s7` / `…-7e8964c5d89c-s7` / `…-6d2bdb83c100-s7` | the derivation of `0 ≤ x + y` removed (the control's step 2 and its `have` line); the site plan step 8, the control's 9; `applications` `[9, 10]`; the informal record `[0, 0]` at step 8, the formal record at line 12; builds fail at line 12, then line 13, both `Unknown identifier`; 373 tokens, nine steps |
| FLAW-0001 `propagated`, informal / formal / pair | `…-3ee0111e88c9-s7` / `…-38845761b337-s7` / `…-43c016828aa7-s7` | the site plan step 3, the first chain step: `\|x - y\|`'s sign flipped (span `[88, 118)`, line 7), witness `(1/2, 0)` with left `3/2` and right `3/4`, where the three assumptions hold; builds fail at line 7, then at the theorem-level goal; 406 tokens |

The ids are `s2_grammar-v0.9.0-<config_hash[0:12]>-s7`. Every flawed case names the short formal
control as its truth's reference.

## Evidence that the material does what the records say

- **A Lean pre-check before the producer was committed** (the external root's `precheck/`):
  seven generated files compiled one at a time. The controls at (8, 0), (24, 2) and (256, 32)
  build, the last in 29 s. The `unshown` files at (8, 0) and (24, 2) fail first at the predicted
  application lines (12 and 20), and the FLAW-0001 files at line 7.
- **Tests** (`tests/ineq_hyp.rs`, 11, new; `tests/ineq.rs`, 12, now naming 0.8.0;
  `tests/grammar.rs`, 18, its version facts at 0.9.0; the crate's 76 in all, the workspace's 174):
  - the hypothesis atoms: the hint applies the theorem to the hypothesis by its `have` name; at
    every grid point where the assumptions hold, the hypothesis holds and the atom's increment
    is zero; the increment is negative exactly where the hypothesis fails, by an evaluator
    written apart from the crate's;
  - the derivation over 60 seeds and six lengths: the lemma sites are 0.8.0's; each step's draw
    is on its own label with the bound its status gives; no lemma states a hypothesis atom's
    step; every faithful step is true wherever the assumptions hold; `derive_with` under 0.8.0
    is `derive`;
  - both files of a control written out from the derivation and compared byte for byte, over
    six seeds and four lengths; each hypothesis stated exactly once, in its own step, before the
    chain; the `have` lines between the header and the `calc` line; the commanded step count;
  - the control's ground truth and its truth reference, the 0.9.0 formal control;
  - FLAW-0005 `unshown` over five lengths and up to six seeds each (at least 24 artifacts): the
    flawed plan is the control's without the derivation step; the formal file is the control's
    without exactly the `have` line; the informal steps are the control's without the step; the
    dials, key for key; the records and their locations; one step fewer than the control;
    check K under the predicted observation, and FAIL when the build passes or fails first
    elsewhere; a file that states the hypothesis anywhere leaves the record unconfirmed; the
    informal-only and formal-only targets; a hypothesis applied by two steps;
  - explicit sites: every first application is accepted and every other plan step refused, a
    second application among them;
  - the refusals;
  - FLAW-0001 under assumptions over ten seeds: every admitted target is false at a point where
    the assumptions hold, its witness is such a point, and a perturbation false only outside
    the assumptions is not admitted;
  - determinism, the dispatch and the version; a 256-step chain with 32 lemmas, whose lines the
    test bounds at 400 characters; `ineq_chain` under 0.8.0 and `ring_chain` under 0.9.0
    unchanged.
- **Mutations** (`evidence/mutations/`, `mutate16.py`). Each mutation was applied to one source
  file, the 0.9.0 tests run, and the source restored byte for byte (`ineq.rs` SHA-256
  `cff12e37…e68d`, `template.rs` `1e4a8ce3…dbc6`, each time):
  - the assumption filter removed from the witness search: the FLAW-0001 test fails;
  - a lemma's step allowed a hypothesis atom: four tests fail;
  - `unshown` keeping the derivation step: five tests fail;
  - the site taken at the last application: two tests fail;
  - **`assemble`'s "stated nowhere" condition removed: every test passed** in the first run
    (`evidence/mutations/run-1/`). The one case meant to exercise it replaced the informal file
    with the control's, which also moves the application away from the site, so another
    condition refused it first. `d2e3a8be…` replaces that case with two files that keep the
    application at the site and the step count as commanded: the removed step restated after
    the chain, and another sentence that states the hypothesis. In the second run the mutation
    fails the FLAW-0005 test.
- **The 120 earlier goldens** regenerate byte for byte under the versions they name.

## `cargo audit` and `cargo deny check` (D10)

- `cargo audit` (0.22.2; 2026-11-29T20:09:29Z; advisory-db
  `ea5dfbd1213db9152043a034f2838f9cbf7a2585`, 1,589 advisories; 35 crate dependencies) found no
  vulnerability (`evidence/cargo-audit.txt`).
- `cargo deny check` (0.20.2; 20:09:32Z): advisories, bans, licenses and sources ok
  (`evidence/cargo-deny-check.txt`).
- `engine/Cargo.lock` is unchanged since `main`, so `engine/deny.toml` is unchanged.

## Security review of the new code (`rust-security-audit`, D10)

**Scope:** the diff of `d2e3a8be…` against `d3045657…` under `engine/generate/src/`: `ineq.rs`,
`grammar.rs`, `template.rs` (`assemble`'s branch) and `lib.rs`. The threat model is packet 1's.
The crate is an offline research CLI, and its assets are the integrity of generated ground truth
and the operator's machine. New in this revision are two atoms with a table of hypotheses and
assumptions, a derivation whose draw bound depends on the lemma sites, a domain filter in the
witness search, an injector that removes a plan step, and a class-specific confirmation in
`assemble`.

**Pre-scan (Phase 1):**
- `cargo audit` and `cargo deny check` are clean, with no dependency added.
- `#![forbid(unsafe_code)]` stands in `lib.rs`, and `ineq.rs` has no `unsafe` token.
- clippy at `-D warnings` is clean. `clippy::pedantic`, read as information, puts 62 warnings on
  `ineq.rs` (43 in packet 15), all of style: `must_use` candidates, 32-bit truncation notes on
  bounded casts, single-character names, missing backticks in docs, a long function. None
  concerns behavior.
- `cargo-geiger` is not adopted (Al's ruling on PR 37). Miri is not available for the pinned
  toolchain.

**Panic and index sweep (2C).** No added line holds `unwrap`, `expect`, `panic!`, `todo!`,
`unimplemented!` or `unreachable!`, and `ineq.rs` holds none. The new indexes:
- `ATOMS[at]` in `atom`, reached only when `at` is below the ten, or is no hypothesis atom's
  index. Every producer path passes a draw below `atom_count`;
- `d.atoms[c - 1]` takes `c` from `applications`, which lists positions of `d.atoms`;
- `hyps[pos]` and `sites[pos]`: `pos` is a draw below `hyps.len()`, found non-zero just before,
  or a position in `sites`, whose length the same check has found equal to `hyps.len()`;
- `spec.dials["mode"]` (a `serde_json::Map` index, which panics on a missing key) sits behind
  `exact_keys`;
- `plan.steps.remove(removed - 1)` follows a `get(removed - 1)` that returned the step, and the
  site step is read with `get`.

In `assemble`, a record whose dials are missing or of another type reads as empty strings and is
left unconfirmed: the branch fails closed.

**Integer arithmetic (2I).** Nothing new of size. `|x - y|` is evaluated as `|X - Y|` with
`|X|, |Y| ≤ 4`. An assumption is a comparison of two grid coordinates. Step and site indexes are
bounded by the plan's length (at most 256 + 32 + 2).

**Serde and the config (2F).** No new config key. FLAW-0005's dials are exact (`mode` only), and
its `sub_variant` is null. Everything else in its records is written by the injector and refused
as a config dial by the exact-keys check. No floating-point value enters a generation decision.

**Ground truth (logic, SD1).** A control with hypothesis atoms is true under its assumptions:
each hypothesis follows from the assumptions it names, and each atom is an equality where its
hypothesis holds. Both are tested exactly on the grid and checked by the kernel when a control
builds. An `unshown` instance leaves the statement true and every remaining step true; what it
removes is exactly the hypothesis's derivation step (the injector compares the removed step
with the one it would render, and refuses if any remaining step states the hypothesis). The
proof is invalid because the application's hypothesis is established nowhere. `YES-KERNEL` is
confirmed only by check K on the observed build. A FLAW-0001 instance under assumptions is false
at its recorded witness, which satisfies them.

**Determinism.** `Vec` only; the assumptions are sorted on a total order and deduplicated; no
map is iterated for output. One new label, `injector/FLAW-0005/1`. A step's draw bound is a
function of the lemma sites, which are drawn on their own labels.

No new finding. **FINDING-018** (informational, backlog: functions that trust their callers'
preconditions) stands, and its scope gains `ineq::atom` (an index at or beyond the twelve
panics), `Derivation::applications` and `Derivation::plan_index`. FINDING-015 does not extend
to the grammar (packet 8). FINDING-016 and FINDING-017 (informational, backlog) stand.
FINDING-006 (accepted risk), FINDING-007 (backlog), FINDING-009, FINDING-010, FINDING-012 and
FINDING-013 (accepted) stand as packets 1–15 record them.

## Implementation readings, flagged for Al

None of these changes ADR-0011's text. Each is how this implementation reads it. They continue
packet 15's numbering.

189. **The hypothesis atoms are sign conditions, not a non-zero divisor.** D6 gives a non-zero
     divisor as its example, and FLAWS.md's gap example is a cancellation. The probes show the
     shape builds (`x * y ^ 2 / y ^ 2 = x` by `mul_div_cancel_right₀`, with `y ^ 2 ≠ 0` derived
     from `y ≠ 0`). It was not built, for an informal reason: a quotient is undefined where its
     divisor vanishes, and a chain expression carries its source terms through every step before
     the one that consumes them. Every earlier step, and every lemma, which is stated "for all
     real numbers $x$ and $y$", would then mention a quotient that its own quantifier leaves
     undefined. Lean hides this, because `x / 0 = 0` there. A quotient family needs lemmas that
     carry the assumption, and a new term kind in FLAW-0001's perturbations. It is a later
     version if Al wants it.
190. **The theorem's hypothesis is derived, never assumed.** Both atoms apply `abs_of_nonneg` to
     a proposition that differs from every binder: `0 ≤ x - y` from `y ≤ x`, `0 ≤ x + y` from
     `0 ≤ x` and `0 ≤ y`. An atom whose hypothesis is itself a binder (`|x| = x` under `0 ≤ x`)
     has no derivation step to remove and was not built.
191. **The assumptions are stated only when used.** An instance carries the assumptions its
     hypotheses derive from, and no other. The three are jointly satisfiable (`0 ≤ y ≤ x`). Two
     instances of one config may therefore differ in their binders.
192. **The derivation steps stand before the chain**, in both files, because the `have` lines
     must precede the `calc` block and the two renderers follow one plan. In the informal file a
     hypothesis may thus be derived several steps before it is applied.
193. **A hypothesis atom's step is never a lemma.** A lemma step is a closed statement over all
     reals. The alternative, a lemma that takes the assumption as an antecedent and derives the
     hypothesis inside its own proof, was not built. Every `(n_steps, n_lemmas)` stays
     realizable, because a lemma's step draws below the ten atoms of 0.8.0.
194. **A 0.9.0 instance is not its 0.8.0 instance.** The draw's bound grows from ten to twelve,
     so for one config and seed the chain, the statement and the control differ between the two
     versions. `ineq_chain` under 0.8.0 is unchanged. No label is new for the derivation: a
     changed bound on an existing label is a version bump (D4), which this is.
195. **Commanded `n_steps` counts the derivation steps:** `n_steps + n_lemmas` plus the number of
     derived hypotheses, which the seed decides. An `unshown` artifact has one step fewer than
     its control. D8 commands the plan's step count, and S3 bins by achieved tokens.
196. **One instance is one hypothesis.** When two steps apply the removed hypothesis, both fail
     in Lean, and the artifact still carries one instance, at the first application; the
     `applications` dial lists them all. As with reading 181, S3 reads a count of errors as a
     count of lines.
197. **The informal record is an omission point at the application**, `[0, 0]` of that step.
     ADR-0001 D3 names "FLAW-0005 gap" among the omission points, "the place where the missing
     material would attach". The removed step stood earlier, before the chain; its index and its
     text are in the dials. The alternative, a record at the place the step stood, would put a
     pair's two records at different steps.
198. **An explicit `site` is the control's index** of the first application, which is what a
     config's author can read. The record's `site` is one less, because the artifact has lost a
     step before it. `control_site` records the first.
199. **The application states the theorem and its conclusion, never the hypothesis.** "Since the
     absolute value of a non-negative number is the number itself, $|x - y| = x - y$" names the
     rule; it does not say that $x - y$ is non-negative. The confirmation is textual: the
     hypothesis's formula occurs in no step. The assumptions stay in the statement, so the
     hypothesis is derivable and not derived, which is FLAWS.md's gap.
200. **`auto` refuses an instance that applies no derived hypothesis.** A step that no lemma
     states draws a hypothesis atom with probability 1/6, so short instances often have no site:
     of seeds 0 to 199 at (4, 0), 102 have one. A FLAW-0005 cell at a short length therefore
     selects seeds, and its matched controls are those seeds' controls. The alternative, a
     hypothesis atom forced into every instance, would make every statement conditional and was
     not built.
201. **FLAW-0001 under assumptions.** A perturbed step is false only if it fails at a point
     where the assumptions hold, so the witness search is restricted to those points. The test
     found perturbations that fail only outside them; they are not admitted. `linarith` may
     still be unable to prove such a step, so a build could fail on a step that is true: that is
     why they are excluded rather than labeled.
202. **`YES-KERNEL` in an informal-only artifact**, as FLAW-0001's records on both grammars and
     FLAWS.md's value for the class. Al's ruling on FLAW-0004 (`N/A` for an informal-only
     artifact) is not extended here.
203. **`mode` is a dial and `sub_variant` is null**, as D5's table has it and as the template's
     `violated` record is written. `violated` is refused on the grammar by name.
204. **`assemble` gains a class-specific branch.** It is shared by both producers. The branch is
     taken only for FLAW-0005 with `mode` `unshown`, and the goldens show no other path changed.
205. **The goldens.** Seed 7 at (4, 0) draws no hypothesis atom under 0.9.0, so the short length
     is (8, 0), where it applies both hypotheses and one of them twice. A FLAW-0001 `propagated`
     golden is added for the restricted witness; there is no `local` golden.
206. **The derivations are terms, not tactics:** `sub_nonneg.mpr hxy` and `add_nonneg hx hy`
     name the lemma used. The probes show `positivity` proves both, `0 ≤ x - y` from `y ≤ x`
     among them, which the probe file's marker at line 29 wrongly expected to fail. The marker
     is left as written, with this note.
207. **The version after this one is 0.10.0.** `GrammarVersion::parse` reads the string, and
     the enum's order, not the string's, orders the versions.
208. **NEXT is proposed, not ruled:** FLAW-0007 `unused` and FLAW-0013 on `ineq_chain`, in the
     order `ring_chain` took its classes (its 0.2.0). Al may prefer another class or another
     grammar.
