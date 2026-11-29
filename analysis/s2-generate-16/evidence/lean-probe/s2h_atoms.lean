import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.Linarith

-- the named theorems, each applied to a hypothesis a `have` derives from the binders
example (x y : ℝ) (hxy : y ≤ x) : |x - y| = x - y := by
  have h_x_sub_y : 0 ≤ x - y := sub_nonneg.mpr hxy
  exact abs_of_nonneg h_x_sub_y
example (x y : ℝ) (hx : 0 ≤ x) (hy : 0 ≤ y) : |x + y| = x + y := by
  have h_x_add_y : 0 ≤ x + y := add_nonneg hx hy
  exact abs_of_nonneg h_x_add_y
example (x y : ℝ) (hy0 : y ≠ 0) : x * y ^ 2 / y ^ 2 = x := by
  have h_y_sq : y ^ 2 ≠ 0 := pow_ne_zero 2 hy0
  exact mul_div_cancel_right₀ x h_y_sq
example (x y : ℝ) (hx0 : x ≠ 0) : y * x ^ 2 / x ^ 2 = y := by
  have h_x_sq : x ^ 2 ≠ 0 := pow_ne_zero 2 hx0
  exact mul_div_cancel_right₀ y h_x_sq
-- each closing a merged chain step by linarith with the application as the one hint
example (x y : ℝ) (hxy : y ≤ x) : x ^ 2 + 2 * |x - y| ≤ x ^ 2 + x - y + |x - y| := by
  have h_x_sub_y : 0 ≤ x - y := sub_nonneg.mpr hxy
  linarith [abs_of_nonneg h_x_sub_y]
example (x y : ℝ) (hy0 : y ≠ 0) : x ^ 2 + 2 * (x * y ^ 2 / y ^ 2) ≤ x ^ 2 + x + x * y ^ 2 / y ^ 2 := by
  have h_y_sq : y ^ 2 ≠ 0 := pow_ne_zero 2 hy0
  linarith [mul_div_cancel_right₀ x h_y_sq]
-- other derivations of the same hypotheses
example (x y : ℝ) (hxy : y ≤ x) : 0 ≤ x - y := by linarith
example (x y : ℝ) (hx : 0 ≤ x) (hy : 0 ≤ y) : 0 ≤ x + y := by positivity
example (y : ℝ) (hy0 : y ≠ 0) : y ^ 2 ≠ 0 := by positivity
example (y : ℝ) (hy0 : y ≠ 0) : 0 < y ^ 2 := by positivity
-- EXPECTED TO FAIL: positivity does not read an order assumption between two variables
example (x y : ℝ) (hxy : y ≤ x) : 0 ≤ x - y := by positivity
-- EXPECTED TO FAIL: the step without its application (linarith alone)
example (x y : ℝ) (hxy : y ≤ x) : x ^ 2 + 2 * |x - y| ≤ x ^ 2 + x - y + |x - y| := by
  linarith
-- EXPECTED TO FAIL: the cancellation step without its application
example (x y : ℝ) (hy0 : y ≠ 0) : x ^ 2 + 2 * (x * y ^ 2 / y ^ 2) ≤ x ^ 2 + x + x * y ^ 2 / y ^ 2 := by
  linarith
-- EXPECTED TO FAIL: the assumption itself is not the theorem's hypothesis
example (x y : ℝ) (hxy : y ≤ x) : |x - y| = x - y := abs_of_nonneg hxy
-- EXPECTED TO FAIL: the divisor's hypothesis is y ^ 2 ≠ 0, not y ≠ 0
example (x y : ℝ) (hy0 : y ≠ 0) : x * y ^ 2 / y ^ 2 = x := mul_div_cancel_right₀ x hy0
