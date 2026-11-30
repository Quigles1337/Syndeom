# An inequality in two real variables

**Theorem.** For all real numbers $x$ and $y$ with $y \le x$, $x \ge 0$ and $y \ge 0$, $2xy + 2|x + y| + |x - y| \le 5x^2 + 3y^2 + 3x + y + 2$.

**Proof.**

**Step 1.** Since $y \le x$, $x - y \ge 0$.

**Step 2.** We check once more that for all real numbers $x$ and $y$, $4x^2 + 2xy + 2y^2 + 2 + 2|x + y| + |x - y| \le 5x^2 + 3y^2 + 2 + 2|x + y| + |x - y|$; it follows from $(x - y)^2 \ge 0$, since squares are non-negative.

**Step 3.** We check once more that for all real numbers $x$ and $y$, $x^2 + y^2 + 2|x + y| + |x - y| \le 2x^2 + y^2 - 2x + 1 + 2|x + y| + |x - y|$; it follows from $(x - 1)^2 \ge 0$, since squares are non-negative.

**Step 4.** Note the inequality: for all real numbers $x$ and $y$, $5x^2 + 3y^2 + x - y + 2 + 2|x + y| \le 6x^2 + 3y^2 - x - y + 3 + 2|x + y|$; it follows from the two-term AM-GM inequality $2x \le x^2 + 1$.

**Step 5.** We check once more that for all real numbers $x$ and $y$, $2x^2 + y^2 - 2x + 1 + 2|x + y| + |x - y| \le 3x^2 + 2xy + 2y^2 - 2x + 1 + 2|x + y| + |x - y|$; it follows from $(x + y)^2 \ge 0$, since squares are non-negative.

**Step 6.** Since $x \ge 0$ and $y \ge 0$, $x + y \ge 0$.

**Step 7.** By the two-term AM-GM inequality, $2xy \le x^2 + y^2$, so $2xy + 2|x + y| + |x - y| \le x^2 + y^2 + 2|x + y| + |x - y|$.

**Step 8.** Since squares are non-negative, $(x - 1)^2 \ge 0$, so $x^2 + y^2 + 2|x + y| + |x - y| \le 2x^2 + y^2 - 2x + 1 + 2|x + y| + |x - y|$.

**Step 9.** Since squares are non-negative, $(x + y)^2 \ge 0$, so $2x^2 + y^2 - 2x + 1 + 2|x + y| + |x - y| \le 3x^2 + 2xy + 2y^2 - 2x + 1 + 2|x + y| + |x - y|$.

**Step 10.** Since squares are non-negative, $(x + 1)^2 \ge 0$, so $3x^2 + 2xy + 2y^2 - 2x + 1 + 2|x + y| + |x - y| \le 4x^2 + 2xy + 2y^2 + 2 + 2|x + y| + |x - y|$.

**Step 11.** Since squares are non-negative, $(x - y)^2 \ge 0$, so $4x^2 + 2xy + 2y^2 + 2 + 2|x + y| + |x - y| \le 5x^2 + 3y^2 + 2 + 2|x + y| + |x - y|$.

**Step 12.** Since the absolute value of a non-negative number is the number itself, $|x - y| = x - y$, so $5x^2 + 3y^2 + 2 + 2|x + y| + |x - y| \le 5x^2 + 3y^2 + x - y + 2 + 2|x + y|$.

**Step 13.** We check once more that for all real numbers $x$ and $y$, $2xy + 2|x + y| + |x - y| \le x^2 + y^2 + 2|x + y| + |x - y|$; it follows from the two-term AM-GM inequality $2xy \le x^2 + y^2$.

**Step 14.** Since the absolute value of a non-negative number is the number itself, $|x + y| = x + y$, so $5x^2 + 3y^2 + x - y + 2 + 2|x + y| \le 5x^2 + 3y^2 + 2x + 2 + |x + y|$.

**Step 15.** Since the absolute value of a non-negative number is the number itself, $|x + y| = x + y$, so $5x^2 + 3y^2 + 2x + 2 + |x + y| \le 5x^2 + 3y^2 + 3x + y + 2$.

∎
