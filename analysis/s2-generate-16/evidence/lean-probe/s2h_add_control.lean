import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.Linarith

theorem syndeom_s2_grammar_ineq_chain (x y : ℝ) (hx : 0 ≤ x) (hy : 0 ≤ y) : 2 * y + 2 * |x + y| ≤ x ^ 2 + 2 * x * y + 2 * y ^ 2 + x + y + 1 + |x| + |y| := by
  have h_x_add_y : 0 ≤ x + y := add_nonneg hx hy
  calc 2 * y + 2 * |x + y| ≤ x + 3 * y + |x + y| := by linarith [abs_of_nonneg h_x_add_y]
    _ ≤ x ^ 2 + 2 * x * y + y ^ 2 + x + 3 * y + |x + y| := by linarith [sq_nonneg (x + y)]
    _ ≤ x ^ 2 + 2 * x * y + 2 * y ^ 2 + x + y + 1 + |x + y| := by linarith [two_mul_le_add_sq y 1]
    _ ≤ x ^ 2 + 2 * x * y + 2 * y ^ 2 + x + y + 1 + |x| + |y| := by linarith [abs_add_le x y]

#print axioms syndeom_s2_grammar_ineq_chain
