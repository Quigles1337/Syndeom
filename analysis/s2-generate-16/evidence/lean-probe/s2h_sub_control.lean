import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.Linarith

theorem syndeom_s2_grammar_ineq_chain (x y : ℝ) (hxy : y ≤ x) : 2 * x * y + |x + y| + |x - y| ≤ 2 * x ^ 2 + y ^ 2 - x - y + 1 + |x| + |y| := by
  have h_x_sub_y : 0 ≤ x - y := sub_nonneg.mpr hxy
  calc 2 * x * y + |x + y| + |x - y| ≤ x ^ 2 + y ^ 2 + |x + y| + |x - y| := by linarith [two_mul_le_add_sq x y]
    _ ≤ x ^ 2 + y ^ 2 + x - y + |x + y| := by linarith [abs_of_nonneg h_x_sub_y]
    _ ≤ 2 * x ^ 2 + y ^ 2 - x - y + 1 + |x + y| := by linarith [sq_nonneg (x - 1)]
    _ ≤ 2 * x ^ 2 + y ^ 2 - x - y + 1 + |x| + |y| := by linarith [abs_add_le x y]

#print axioms syndeom_s2_grammar_ineq_chain
