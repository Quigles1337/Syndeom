import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.Linarith

theorem syndeom_s2_grammar_ineq_chain_pad_1 : ∀ x y : ℝ, 3 * x ^ 2 + 2 * x * y + 2 * y ^ 2 - 2 * x + 1 + 2 * |x + y| + |x - y| ≤ 4 * x ^ 2 + 2 * x * y + 2 * y ^ 2 + 2 + 2 * |x + y| + |x - y| := by
  intro x y
  linarith [sq_nonneg (x + 1)]

theorem syndeom_s2_grammar_ineq_chain_lemma_1 : ∀ x y : ℝ, x ^ 2 + y ^ 2 + 2 * |x + y| + |x - y| ≤ 2 * x ^ 2 + y ^ 2 - 2 * x + 1 + 2 * |x + y| + |x - y| := by
  intro x y
  linarith [sq_nonneg (x - 1)]

theorem syndeom_s2_grammar_ineq_chain_pad_2 : ∀ x y : ℝ, x ^ 2 + y ^ 2 + 2 * |x + y| + |x - y| ≤ x ^ 2 + 2 * y ^ 2 - 2 * y + 1 + 2 * |x + y| + |x - y| := by
  intro x y
  linarith [two_mul_le_add_sq y 1]

theorem syndeom_s2_grammar_ineq_chain_pad_3 : ∀ x y : ℝ, x ^ 2 + y ^ 2 + 2 * |x + y| + |x - y| ≤ 2 * x ^ 2 + y ^ 2 - 2 * x + 1 + 2 * |x + y| + |x - y| := by
  intro x y
  linarith [sq_nonneg (x - 1)]

theorem syndeom_s2_grammar_ineq_chain_pad_4 : ∀ x y : ℝ, 2 * x * y ≤ x ^ 2 + y ^ 2 := by
  intro x y
  linarith [two_mul_le_add_sq x y]

theorem syndeom_s2_grammar_ineq_chain_pad_5 : ∀ x y : ℝ, 0 ≤ y ^ 2 + 2 * y + 1 := by
  intro x y
  linarith [sq_nonneg (y + 1)]

theorem syndeom_s2_grammar_ineq_chain (x y : ℝ) (hxy : y ≤ x) (hx : 0 ≤ x) (hy : 0 ≤ y) : 2 * x * y + 2 * |x + y| + |x - y| ≤ 5 * x ^ 2 + 3 * y ^ 2 + 3 * x + y + 2 := by
  have h_x_sub_y : 0 ≤ x - y := sub_nonneg.mpr hxy
  have h_x_add_y : 0 ≤ x + y := add_nonneg hx hy
  calc 2 * x * y + 2 * |x + y| + |x - y| ≤ x ^ 2 + y ^ 2 + 2 * |x + y| + |x - y| := by linarith [two_mul_le_add_sq x y]
    _ ≤ 2 * x ^ 2 + y ^ 2 - 2 * x + 1 + 2 * |x + y| + |x - y| := syndeom_s2_grammar_ineq_chain_lemma_1 x y
    _ ≤ 3 * x ^ 2 + 2 * x * y + 2 * y ^ 2 - 2 * x + 1 + 2 * |x + y| + |x - y| := by linarith [sq_nonneg (x + y)]
    _ ≤ 4 * x ^ 2 + 2 * x * y + 2 * y ^ 2 + 2 + 2 * |x + y| + |x - y| := by linarith [sq_nonneg (x + 1)]
    _ ≤ 5 * x ^ 2 + 3 * y ^ 2 + 2 + 2 * |x + y| + |x - y| := by linarith [sq_nonneg (x - y)]
    _ ≤ 5 * x ^ 2 + 3 * y ^ 2 + x - y + 2 + 2 * |x + y| := by linarith [abs_of_nonneg h_x_sub_y]
    _ ≤ 5 * x ^ 2 + 3 * y ^ 2 + 2 * x + 2 + |x + y| := by linarith [abs_of_nonneg h_x_add_y]
    _ ≤ 5 * x ^ 2 + 3 * y ^ 2 + 3 * x + y + 2 := by linarith [abs_of_nonneg h_x_add_y]

#print axioms syndeom_s2_grammar_ineq_chain
open Lean in
#eval show Lean.Meta.MetaM Unit from do
  let env ← Lean.getEnv
  for (n, ci) in env.constants.map₂.toList do
    IO.println s!"used-constants {n}: {ci.getUsedConstantsAsSet.toList}"
