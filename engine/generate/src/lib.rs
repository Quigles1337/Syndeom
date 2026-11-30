//! SYNDEOM S2 first generator family — deterministic seeded templates and grammars (ADR-0011).
//!
//! - D2: the plan and its two renderers ([`plan`]); lemma steps from `s2_template` 0.3.0 and
//!   padding steps from 0.4.0.
//! - D4: `syndeom-rng/1` ([`rng`]).
//! - D5–D7: the `s2_template` producer, its injector, its padding module (0.4.0) and ground
//!   truth ([`template`]); the structure every producer prepares ([`template::Prepared`]) and
//!   the one `assemble` that measures it ([`template::assemble`]).
//! - D6: the `s2_grammar` producer ([`grammar`]) — 0.1.0: the grammar `ring_chain` with its
//!   control and FLAW-0001; 0.2.0: FLAW-0007 `unused` and FLAW-0013 on it, with material
//!   generated from the atom library; 0.3.0: FLAW-0009 `axiom` on it (a cited lemma's
//!   declaration replaced by an axiom of the same identity, or of a false one used ex falso);
//!   0.4.0: FLAW-0010 `a` on it (a ring-closed step's justification replaced by a fictional
//!   reference from the template's lexicon, the formal file unchanged); 0.5.0: FLAW-0003
//!   `cycle` on it (a cited lemma's closing note replaced by a citation of the theorem, the
//!   chain step citing the lemma unchanged, so the plan's premise graph holds the cycle; the
//!   formal file unchanged); 0.6.0: FLAW-0004 on it (a ring-closed step's justification
//!   replaced by a drawn hedge before the bare claim, the `calc` line's tactic omitted so that
//!   the kernel reports an unsolved goal at that line); 0.7.0: FLAW-0011, the composite, on it
//!   (one embedded gap-or-fatal instance applied by its class's own injector, the composite's
//!   records at the statement); 0.8.0: the second grammar, `ineq_chain` ([`ineq`]), with its
//!   control and FLAW-0001 (inequalities over ℝ chained from a fixed library of true atoms, each
//!   step closed by `linarith` with its atom's lemma; a perturbation admitted only when a recorded
//!   grid point shows the perturbed step false); 0.9.0: hypothesis atoms on `ineq_chain` (a named
//!   theorem applied to a hypothesis that a step of its own derives from the statement's
//!   assumptions) and FLAW-0005 `unshown` on them (the deriving step and its `have` line removed,
//!   so that the application names an unknown identifier); 0.10.0: FLAW-0007 `unused` and
//!   FLAW-0013 on `ineq_chain` (an atom instance — a hypothesis-free atom added to the left side
//!   of a chain step — that the chain does not use, as an unused lemma or an `unused-lemma`
//!   paragraph; one it uses, stated again, as a `re-derivation` paragraph).
//! - D8: the Lean harness ([`harness`]).
//! - D9, as amended by Al's ruling 5 on PR 26: the running binary's provenance ([`provenance`]).
//!
//! The remaining grammars, the remaining template sub-variants and the fidelity sweep arrive in
//! later sessions (ADR-0011 D11).

#![forbid(unsafe_code)]

pub mod grammar;
pub mod harness;
pub mod ineq;
pub mod plan;
pub mod provenance;
pub mod rng;
pub mod template;

use serde_json::Value;

use template::{Prepared, Producer};

/// `generate`'s dispatch (ADR-0011 D3): a config that names a `theorem` is an `s2_template`
/// config and one that names a `grammar` is an `s2_grammar` config; each producer emits its
/// current version. A config with both keys, or neither, is refused.
pub fn prepare_any(config: &Value, seed: u64) -> Result<Prepared, String> {
    let has = |k: &str| config.get(k).is_some();
    match (has("theorem"), has("grammar")) {
        (true, false) => template::prepare(config, seed),
        (false, true) => grammar::prepare(config, seed),
        _ => Err(
            "a config names either a theorem (an s2_template config) or a grammar (an s2_grammar config)"
                .into(),
        ),
    }
}

/// `regenerate` and `verify`'s dispatch: the producer and version a manifest names.
pub fn prepare_for(producer: Producer, config: &Value, seed: u64) -> Result<Prepared, String> {
    match producer {
        Producer::Template(v) => template::prepare_with(v, config, seed),
        Producer::Grammar(v) => grammar::prepare_with(v, config, seed),
    }
}
