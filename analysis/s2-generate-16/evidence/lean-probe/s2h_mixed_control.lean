import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.Linarith

theorem syndeom_s2_grammar_ineq_chain_lemma_1 : ∀ x y : ℝ, x ^ 2 + 4 * x * y + y ^ 2 + 3 * x - y + 2 * |x + y| + |x - y| + x * y ^ 2 / y ^ 2 + 2 * (y * x ^ 2 / x ^ 2) ≤ 2 * x ^ 2 + 4 * x * y + y ^ 2 + x - y + 1 + 2 * |x + y| + |x - y| + x * y ^ 2 / y ^ 2 + 2 * (y * x ^ 2 / x ^ 2) := by
  intro x y
  linarith [two_mul_le_add_sq x 1]

theorem syndeom_s2_grammar_ineq_chain_lemma_2 : ∀ x y : ℝ, 2 * x ^ 2 + 4 * x * y + 2 * y ^ 2 + 3 * x - y + 2 + |x| + |y| + |x - y| + y * x ^ 2 / x ^ 2 ≤ 3 * x ^ 2 + 2 * x * y + 3 * y ^ 2 + 3 * x - y + 2 + |x| + |y| + |x - y| + y * x ^ 2 / x ^ 2 := by
  intro x y
  linarith [two_mul_le_add_sq x y]

theorem syndeom_s2_grammar_ineq_chain (x y : ℝ) (hxy : y ≤ x) (hx : 0 ≤ x) (hy : 0 ≤ y) (hy0 : y ≠ 0) (hx0 : x ≠ 0) : 2 * x * y + 2 * x + 2 * |x + y| + 2 * |x - y| + x * y ^ 2 / y ^ 2 + 2 * (y * x ^ 2 / x ^ 2) ≤ 4 * x ^ 2 + 2 * x * y + 3 * y ^ 2 + 6 * x - y + 3 + |x| + |y| := by
  have h_x_sub_y : 0 ≤ x - y := sub_nonneg.mpr hxy
  have h_x_sq : x ^ 2 ≠ 0 := pow_ne_zero 2 hx0
  have h_x_add_y : 0 ≤ x + y := add_nonneg hx hy
  have h_y_sq : y ^ 2 ≠ 0 := pow_ne_zero 2 hy0
  calc 2 * x * y + 2 * x + 2 * |x + y| + 2 * |x - y| + x * y ^ 2 / y ^ 2 + 2 * (y * x ^ 2 / x ^ 2) ≤ x ^ 2 + 4 * x * y + y ^ 2 + 2 * x + 2 * |x + y| + 2 * |x - y| + x * y ^ 2 / y ^ 2 + 2 * (y * x ^ 2 / x ^ 2) := by linarith [sq_nonneg (x + y)]
    _ ≤ x ^ 2 + 4 * x * y + y ^ 2 + 3 * x - y + 2 * |x + y| + |x - y| + x * y ^ 2 / y ^ 2 + 2 * (y * x ^ 2 / x ^ 2) := by linarith [abs_of_nonneg h_x_sub_y]
    _ ≤ 2 * x ^ 2 + 4 * x * y + y ^ 2 + x - y + 1 + 2 * |x + y| + |x - y| + x * y ^ 2 / y ^ 2 + 2 * (y * x ^ 2 / x ^ 2) := syndeom_s2_grammar_ineq_chain_lemma_1 x y
    _ ≤ 2 * x ^ 2 + 4 * x * y + y ^ 2 + x + 1 + 2 * |x + y| + |x - y| + x * y ^ 2 / y ^ 2 + y * x ^ 2 / x ^ 2 := by linarith [mul_div_cancel_right₀ y h_x_sq]
    _ ≤ 2 * x ^ 2 + 4 * x * y + y ^ 2 + x + 1 + |x| + |y| + |x + y| + |x - y| + x * y ^ 2 / y ^ 2 + y * x ^ 2 / x ^ 2 := by linarith [abs_add_le x y]
    _ ≤ 2 * x ^ 2 + 4 * x * y + y ^ 2 + 2 * x + y + 1 + |x| + |y| + |x - y| + x * y ^ 2 / y ^ 2 + y * x ^ 2 / x ^ 2 := by linarith [abs_of_nonneg h_x_add_y]
    _ ≤ 2 * x ^ 2 + 4 * x * y + 2 * y ^ 2 + 2 * x - y + 2 + |x| + |y| + |x - y| + x * y ^ 2 / y ^ 2 + y * x ^ 2 / x ^ 2 := by linarith [sq_nonneg (y - 1)]
    _ ≤ 2 * x ^ 2 + 4 * x * y + 2 * y ^ 2 + 3 * x - y + 2 + |x| + |y| + |x - y| + y * x ^ 2 / x ^ 2 := by linarith [mul_div_cancel_right₀ x h_y_sq]
    _ ≤ 3 * x ^ 2 + 2 * x * y + 3 * y ^ 2 + 3 * x - y + 2 + |x| + |y| + |x - y| + y * x ^ 2 / x ^ 2 := syndeom_s2_grammar_ineq_chain_lemma_2 x y
    _ ≤ 3 * x ^ 2 + 2 * x * y + 3 * y ^ 2 + 4 * x - 2 * y + 2 + |x| + |y| + y * x ^ 2 / x ^ 2 := by linarith [abs_of_nonneg h_x_sub_y]
    _ ≤ 4 * x ^ 2 + 2 * x * y + 3 * y ^ 2 + 6 * x - 2 * y + 3 + |x| + |y| + y * x ^ 2 / x ^ 2 := by linarith [sq_nonneg (x + 1)]
    _ ≤ 4 * x ^ 2 + 2 * x * y + 3 * y ^ 2 + 6 * x - y + 3 + |x| + |y| := by linarith [mul_div_cancel_right₀ y h_x_sq]

#print axioms syndeom_s2_grammar_ineq_chain
