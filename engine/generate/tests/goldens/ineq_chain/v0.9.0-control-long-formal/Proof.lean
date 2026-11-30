import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.Linarith

theorem syndeom_s2_grammar_ineq_chain_lemma_1 : ∀ x y : ℝ, x ^ 2 + 2 * x * y + y ^ 2 + 2 * x + 6 * y + 2 * |x + y| + 5 * |x - y| ≤ 2 * x ^ 2 + 2 * x * y + y ^ 2 + 6 * y + 1 + 2 * |x + y| + 5 * |x - y| := by
  intro x y
  linarith [sq_nonneg (x - 1)]

theorem syndeom_s2_grammar_ineq_chain_lemma_2 : ∀ x y : ℝ, 9 * x ^ 2 + 5 * y ^ 2 + 7 * x + 9 * y + 6 + 4 * |x - y| ≤ 9 * x ^ 2 + 6 * y ^ 2 + 7 * x + 7 * y + 7 + 4 * |x - y| := by
  intro x y
  linarith [sq_nonneg (y - 1)]

theorem syndeom_s2_grammar_ineq_chain (x y : ℝ) (hxy : y ≤ x) (hx : 0 ≤ x) (hy : 0 ≤ y) : 4 * x * y + 2 * x + 6 * y + 2 * |x + y| + 5 * |x - y| ≤ 10 * x ^ 2 - 2 * x * y + 12 * y ^ 2 + 11 * x - 7 * y + 12 := by
  have h_x_sub_y : 0 ≤ x - y := sub_nonneg.mpr hxy
  have h_x_add_y : 0 ≤ x + y := add_nonneg hx hy
  calc 4 * x * y + 2 * x + 6 * y + 2 * |x + y| + 5 * |x - y| ≤ x ^ 2 + 2 * x * y + y ^ 2 + 2 * x + 6 * y + 2 * |x + y| + 5 * |x - y| := by linarith [two_mul_le_add_sq x y]
    _ ≤ 2 * x ^ 2 + 2 * x * y + y ^ 2 + 6 * y + 1 + 2 * |x + y| + 5 * |x - y| := syndeom_s2_grammar_ineq_chain_lemma_1 x y
    _ ≤ 3 * x ^ 2 + 4 * x * y + 2 * y ^ 2 + 6 * y + 1 + 2 * |x + y| + 5 * |x - y| := by linarith [sq_nonneg (x + y)]
    _ ≤ 4 * x ^ 2 + 4 * x * y + 2 * y ^ 2 + 2 * x + 6 * y + 2 + 2 * |x + y| + 5 * |x - y| := by linarith [sq_nonneg (x + 1)]
    _ ≤ 5 * x ^ 2 + 2 * x * y + 3 * y ^ 2 + 2 * x + 6 * y + 2 + 2 * |x + y| + 5 * |x - y| := by linarith [sq_nonneg (x - y)]
    _ ≤ 5 * x ^ 2 + 2 * x * y + 3 * y ^ 2 + 3 * x + 5 * y + 2 + 2 * |x + y| + 4 * |x - y| := by linarith [abs_of_nonneg h_x_sub_y]
    _ ≤ 5 * x ^ 2 + 2 * x * y + 3 * y ^ 2 + 4 * x + 6 * y + 2 + |x + y| + 4 * |x - y| := by linarith [abs_of_nonneg h_x_add_y]
    _ ≤ 5 * x ^ 2 + 2 * x * y + 3 * y ^ 2 + 5 * x + 7 * y + 2 + 4 * |x - y| := by linarith [abs_of_nonneg h_x_add_y]
    _ ≤ 6 * x ^ 2 + 4 * y ^ 2 + 5 * x + 7 * y + 2 + 4 * |x - y| := by linarith [two_mul_le_add_sq x y]
    _ ≤ 6 * x ^ 2 + 5 * y ^ 2 + 5 * x + 9 * y + 3 + 4 * |x - y| := by linarith [sq_nonneg (y + 1)]
    _ ≤ 7 * x ^ 2 + 5 * y ^ 2 + 3 * x + 9 * y + 4 + 4 * |x - y| := by linarith [two_mul_le_add_sq x 1]
    _ ≤ 8 * x ^ 2 + 5 * y ^ 2 + 5 * x + 9 * y + 5 + 4 * |x - y| := by linarith [sq_nonneg (x + 1)]
    _ ≤ 9 * x ^ 2 + 5 * y ^ 2 + 7 * x + 9 * y + 6 + 4 * |x - y| := by linarith [sq_nonneg (x + 1)]
    _ ≤ 9 * x ^ 2 + 6 * y ^ 2 + 7 * x + 7 * y + 7 + 4 * |x - y| := syndeom_s2_grammar_ineq_chain_lemma_2 x y
    _ ≤ 9 * x ^ 2 + 6 * y ^ 2 + 8 * x + 6 * y + 7 + 3 * |x - y| := by linarith [abs_of_nonneg h_x_sub_y]
    _ ≤ 9 * x ^ 2 + 6 * y ^ 2 + 9 * x + 5 * y + 7 + 2 * |x - y| := by linarith [abs_of_nonneg h_x_sub_y]
    _ ≤ 10 * x ^ 2 - 2 * x * y + 7 * y ^ 2 + 9 * x + 5 * y + 7 + 2 * |x - y| := by linarith [sq_nonneg (x - y)]
    _ ≤ 10 * x ^ 2 - 2 * x * y + 7 * y ^ 2 + 10 * x + 4 * y + 7 + |x - y| := by linarith [abs_of_nonneg h_x_sub_y]
    _ ≤ 10 * x ^ 2 - 2 * x * y + 8 * y ^ 2 + 10 * x + 2 * y + 8 + |x - y| := by linarith [sq_nonneg (y - 1)]
    _ ≤ 10 * x ^ 2 - 2 * x * y + 9 * y ^ 2 + 10 * x + 9 + |x - y| := by linarith [two_mul_le_add_sq y 1]
    _ ≤ 10 * x ^ 2 - 2 * x * y + 10 * y ^ 2 + 10 * x - 2 * y + 10 + |x - y| := by linarith [two_mul_le_add_sq y 1]
    _ ≤ 10 * x ^ 2 - 2 * x * y + 11 * y ^ 2 + 10 * x - 4 * y + 11 + |x - y| := by linarith [two_mul_le_add_sq y 1]
    _ ≤ 10 * x ^ 2 - 2 * x * y + 12 * y ^ 2 + 10 * x - 6 * y + 12 + |x - y| := by linarith [sq_nonneg (y - 1)]
    _ ≤ 10 * x ^ 2 - 2 * x * y + 12 * y ^ 2 + 11 * x - 7 * y + 12 := by linarith [abs_of_nonneg h_x_sub_y]
