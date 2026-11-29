# An inequality in two real variables

**Theorem.** For all real numbers $x$ and $y$ with $y \le x$, $x \ge 0$ and $y \ge 0$, $4xy + 2x + 6y + 2|x + y| + 5|x - y| \le 10x^2 - 2xy + 12y^2 + 11x - 7y + 12$.

**Proof.**

**Step 1.** Lemma 1. For all real numbers $x$ and $y$, $x^2 + 2xy + y^2 + 2x + 6y + 2|x + y| + 5|x - y| \le 2x^2 + 2xy + y^2 + 6y + 1 + 2|x + y| + 5|x - y|$; it follows from $(x - 1)^2 \ge 0$, since squares are non-negative.

**Step 2.** Lemma 2. For all real numbers $x$ and $y$, $9x^2 + 5y^2 + 7x + 9y + 6 + 4|x - y| \le 9x^2 + 6y^2 + 7x + 7y + 7 + 4|x - y|$; it follows from $(y - 1)^2 \ge 0$, since squares are non-negative.

**Step 3.** Since $y \le x$, $x - y \ge 0$.

**Step 4.** Since $x \ge 0$ and $y \ge 0$, $x + y \ge 0$.

**Step 5.** By the two-term AM-GM inequality, $2xy \le x^2 + y^2$, so $4xy + 2x + 6y + 2|x + y| + 5|x - y| \le x^2 + 2xy + y^2 + 2x + 6y + 2|x + y| + 5|x - y|$.

**Step 6.** By Lemma 1, $x^2 + 2xy + y^2 + 2x + 6y + 2|x + y| + 5|x - y| \le 2x^2 + 2xy + y^2 + 6y + 1 + 2|x + y| + 5|x - y|$.

**Step 7.** Since squares are non-negative, $(x + y)^2 \ge 0$, so $2x^2 + 2xy + y^2 + 6y + 1 + 2|x + y| + 5|x - y| \le 3x^2 + 4xy + 2y^2 + 6y + 1 + 2|x + y| + 5|x - y|$.

**Step 8.** Since squares are non-negative, $(x + 1)^2 \ge 0$, so $3x^2 + 4xy + 2y^2 + 6y + 1 + 2|x + y| + 5|x - y| \le 4x^2 + 4xy + 2y^2 + 2x + 6y + 2 + 2|x + y| + 5|x - y|$.

**Step 9.** Since squares are non-negative, $(x - y)^2 \ge 0$, so $4x^2 + 4xy + 2y^2 + 2x + 6y + 2 + 2|x + y| + 5|x - y| \le 5x^2 + 2xy + 3y^2 + 2x + 6y + 2 + 2|x + y| + 5|x - y|$.

**Step 10.** Since the absolute value of a non-negative number is the number itself, $|x - y| = x - y$, so $5x^2 + 2xy + 3y^2 + 2x + 6y + 2 + 2|x + y| + 5|x - y| \le 5x^2 + 2xy + 3y^2 + 3x + 5y + 2 + 2|x + y| + 4|x - y|$.

**Step 11.** Since the absolute value of a non-negative number is the number itself, $|x + y| = x + y$, so $5x^2 + 2xy + 3y^2 + 3x + 5y + 2 + 2|x + y| + 4|x - y| \le 5x^2 + 2xy + 3y^2 + 4x + 6y + 2 + |x + y| + 4|x - y|$.

**Step 12.** Since the absolute value of a non-negative number is the number itself, $|x + y| = x + y$, so $5x^2 + 2xy + 3y^2 + 4x + 6y + 2 + |x + y| + 4|x - y| \le 5x^2 + 2xy + 3y^2 + 5x + 7y + 2 + 4|x - y|$.

**Step 13.** By the two-term AM-GM inequality, $2xy \le x^2 + y^2$, so $5x^2 + 2xy + 3y^2 + 5x + 7y + 2 + 4|x - y| \le 6x^2 + 4y^2 + 5x + 7y + 2 + 4|x - y|$.

**Step 14.** Since squares are non-negative, $(y + 1)^2 \ge 0$, so $6x^2 + 4y^2 + 5x + 7y + 2 + 4|x - y| \le 6x^2 + 5y^2 + 5x + 9y + 3 + 4|x - y|$.

**Step 15.** By the two-term AM-GM inequality, $2x \le x^2 + 1$, so $6x^2 + 5y^2 + 5x + 9y + 3 + 4|x - y| \le 7x^2 + 5y^2 + 3x + 9y + 4 + 4|x - y|$.

**Step 16.** Since squares are non-negative, $(x + 1)^2 \ge 0$, so $7x^2 + 5y^2 + 3x + 9y + 4 + 4|x - y| \le 8x^2 + 5y^2 + 5x + 9y + 5 + 4|x - y|$.

**Step 17.** Since squares are non-negative, $(x + 1)^2 \ge 0$, so $8x^2 + 5y^2 + 5x + 9y + 5 + 4|x - y| \le 9x^2 + 5y^2 + 7x + 9y + 6 + 4|x - y|$.

**Step 18.** By Lemma 2, $9x^2 + 5y^2 + 7x + 9y + 6 + 4|x - y| \le 9x^2 + 6y^2 + 7x + 7y + 7 + 4|x - y|$.

**Step 19.** Since the absolute value of a non-negative number is the number itself, $|x - y| = x - y$, so $9x^2 + 6y^2 + 7x + 7y + 7 + 4|x - y| \le 9x^2 + 6y^2 + 8x + 6y + 7 + 3|x - y|$.

**Step 20.** Since the absolute value of a non-negative number is the number itself, $|x - y| = x - y$, so $9x^2 + 6y^2 + 8x + 6y + 7 + 3|x - y| \le 9x^2 + 6y^2 + 9x + 5y + 7 + 2|x - y|$.

**Step 21.** Since squares are non-negative, $(x - y)^2 \ge 0$, so $9x^2 + 6y^2 + 9x + 5y + 7 + 2|x - y| \le 10x^2 - 2xy + 7y^2 + 9x + 5y + 7 + 2|x - y|$.

**Step 22.** Since the absolute value of a non-negative number is the number itself, $|x - y| = x - y$, so $10x^2 - 2xy + 7y^2 + 9x + 5y + 7 + 2|x - y| \le 10x^2 - 2xy + 7y^2 + 10x + 4y + 7 + |x - y|$.

**Step 23.** Since squares are non-negative, $(y - 1)^2 \ge 0$, so $10x^2 - 2xy + 7y^2 + 10x + 4y + 7 + |x - y| \le 10x^2 - 2xy + 8y^2 + 10x + 2y + 8 + |x - y|$.

**Step 24.** By the two-term AM-GM inequality, $2y \le y^2 + 1$, so $10x^2 - 2xy + 8y^2 + 10x + 2y + 8 + |x - y| \le 10x^2 - 2xy + 9y^2 + 10x + 9 + |x - y|$.

**Step 25.** By the two-term AM-GM inequality, $2y \le y^2 + 1$, so $10x^2 - 2xy + 9y^2 + 10x + 9 + |x - y| \le 10x^2 - 2xy + 10y^2 + 10x - 2y + 10 + |x - y|$.

**Step 26.** By the two-term AM-GM inequality, $2y \le y^2 + 1$, so $10x^2 - 2xy + 10y^2 + 10x - 2y + 10 + |x - y| \le 10x^2 - 2xy + 11y^2 + 10x - 4y + 11 + |x - y|$.

**Step 27.** Since squares are non-negative, $(y - 1)^2 \ge 0$, so $10x^2 - 2xy + 11y^2 + 10x - 4y + 11 + |x - y| \le 10x^2 - 2xy + 12y^2 + 10x - 6y + 12 + |x - y|$.

**Step 28.** Since the absolute value of a non-negative number is the number itself, $|x - y| = x - y$, so $10x^2 - 2xy + 12y^2 + 10x - 6y + 12 + |x - y| \le 10x^2 - 2xy + 12y^2 + 11x - 7y + 12$.

∎
