import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.Linarith

theorem syndeom_s2_grammar_ineq_chain (x y : ℝ) (hy0 : y ≠ 0) : 2 * x + 2 * (x * y ^ 2 / y ^ 2) ≤ 2 * x ^ 2 - 2 * x * y + y ^ 2 + 2 * x + 1 := by
  have h_y_sq : y ^ 2 ≠ 0 := pow_ne_zero 2 hy0
  calc 2 * x + 2 * (x * y ^ 2 / y ^ 2) ≤ x ^ 2 - 2 * x * y + y ^ 2 + 2 * x + 2 * (x * y ^ 2 / y ^ 2) := by linarith [sq_nonneg (x - y)]
    _ ≤ x ^ 2 - 2 * x * y + y ^ 2 + 3 * x + x * y ^ 2 / y ^ 2 := by linarith [mul_div_cancel_right₀ x h_y_sq]
    _ ≤ 2 * x ^ 2 - 2 * x * y + y ^ 2 + x + 1 + x * y ^ 2 / y ^ 2 := by linarith [two_mul_le_add_sq x 1]
    _ ≤ 2 * x ^ 2 - 2 * x * y + y ^ 2 + 2 * x + 1 := by linarith [mul_div_cancel_right₀ x h_y_sq]

#print axioms syndeom_s2_grammar_ineq_chain
