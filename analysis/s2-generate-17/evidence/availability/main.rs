//! A measurement aid for packet 17 (no result authority, SD10): how much material two readings
//! of "an atom instance the chain does not use" leave an `ineq_chain` instance, by length.
//! It reads the crate's 0.9.0 derivation at the commit under test and writes nothing.
//!
//! - BARE: a hypothesis-free atom of the table that no chain step adds.
//! - STEP: a hypothesis-free atom added to the left side of a chain step that adds another
//!   increment, where that left side carries the atom's absolute-value source.
//! - RE-DERIVATION (step form): a chain step whose own atom is hypothesis-free.

use syndeom_generate::grammar::GrammarVersion;
use syndeom_generate::ineq::{ATOMS, Base, ITerm, derive_with, hypothesis_atom};

fn carries(base: &[ITerm], source: &[ITerm]) -> bool {
    source.iter().all(|s| match s.base {
        Base::Abs(_) => base.iter().any(|t| t.base == s.base && t.c >= s.c),
        Base::Mono(..) => true,
    })
}

fn main() {
    let v = GrammarVersion::V0_9_0;
    let seeds = 200u64;
    println!(
        "n_steps n_lemmas | BARE: seeds with >=1, >=2, >=4 unused atoms; mean | STEP: min, mean candidates | RE-DERIVATION: seeds with none; min, mean | seeds with assumptions"
    );
    for (n, m) in [
        (1usize, 0usize),
        (2, 0),
        (4, 0),
        (8, 0),
        (16, 0),
        (24, 2),
        (32, 4),
        (64, 8),
        (128, 16),
        (256, 32),
    ] {
        let (mut ge1, mut ge2, mut ge4, mut bare_sum) = (0u64, 0u64, 0u64, 0u64);
        let (mut step_min, mut step_sum) = (usize::MAX, 0usize);
        let (mut rd_none, mut rd_min, mut rd_sum) = (0u64, usize::MAX, 0usize);
        let mut assuming = 0u64;
        for seed in 0..seeds {
            let d = derive_with(v, n, m, seed);
            let bare = (0..ATOMS.len()).filter(|a| !d.atoms.contains(a)).count() as u64;
            ge1 += u64::from(bare >= 1);
            ge2 += u64::from(bare >= 2);
            ge4 += u64::from(bare >= 4);
            bare_sum += bare;
            let mut step = 0usize;
            let mut rd = 0usize;
            for c in 1..=n {
                let own = d.atoms[c - 1];
                if hypothesis_atom(own).is_none() {
                    rd += 1;
                }
                let own_inc = syndeom_generate::ineq::atom(own).increment;
                for a in ATOMS {
                    if a.increment != own_inc && carries(&d.e[c - 1], a.source) {
                        step += 1;
                    }
                }
            }
            step_min = step_min.min(step);
            step_sum += step;
            rd_none += u64::from(rd == 0);
            rd_min = rd_min.min(rd);
            rd_sum += rd;
            assuming += u64::from(!d.assumptions().is_empty());
        }
        println!(
            "{n:>7} {m:>8} | {ge1:>3} {ge2:>3} {ge4:>3} of {seeds}; {:.2} | {step_min:>4} {:.1} | {rd_none:>3} of {seeds}; {rd_min:>3} {:.1} | {assuming:>3} of {seeds}",
            bare_sum as f64 / seeds as f64,
            step_sum as f64 / seeds as f64,
            rd_sum as f64 / seeds as f64,
        );
    }
}
