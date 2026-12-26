# Methods

Every test answers the same five questions, and the search for each answer is the same code (`solve.rs`). A test supplies only its power and the width of its confidence interval.

| Mode | How the answer is found |
|---|---|
| Sample size | The smallest sample whose power reaches the power asked for. Group 2 is group 1 times the ratio, rounded up. ANOVA groups and cells are equal. |
| Power | The chance of a significant result, given the effect. A two-sided test counts both tails. |
| Sensitivity | The effect at which power equals the power asked for. Where effects lie on both sides of a comparison value, such as proportions, both are given. |
| Criterion | The alpha at which beta is the chosen multiple of alpha. |
| Precision | The smallest sample whose confidence interval is no wider than asked, when the sample comes out as expected for the planned effect. An actual interval will be somewhat wider or narrower. |

A one-sided test puts all of alpha in the predicted direction, so the sign of an effect makes no difference.

## Means

The statistic follows a noncentral t distribution. For group sizes n₁ and n₂ and a standardized difference d:

| Test | Degrees of freedom | Noncentrality |
|---|---|---|
| Independent | n₁ + n₂ − 2 | d √(n₁n₂ / (n₁ + n₂)) |
| Welch | Satterthwaite's formula, at the population variances | d ÷ the standard error |
| Paired, one-sample | n − 1 | d √n |

Welch's d is the mean difference divided by the square root of the average of the two variances. For pairs, d is in standard deviations of the differences. The interval is the usual t interval for the mean difference, in the same units as d, so its width doesn't depend on the effect.

## Correlation

- **Pearson**: the exact distribution of r for bivariate normal data (Hotelling, 1953). The interval is Fisher's z.
- **Point-biserial**: noncentral t with n − 2 degrees of freedom and noncentrality r √(n / (1 − r²)). The interval comes from the noncentral t.
- **Two independent correlations**: the normal test of the difference between the two Fisher's z values. The interval is for that difference, Cohen's q.

## Proportions

- **One proportion**: the exact binomial test, with up to half of alpha in each tail when two-sided. The interval is Wilson's.
- **Two proportions**: the normal approximation with Cohen's h. The interval for the difference is Newcombe's, made from two Wilson intervals.
- **Fisher's exact test**: adds up the chance of every pair of counts the test would reject. Up to 2,000 in a group. The interval is Newcombe's.
- **McNemar's test**: the exact test, averaged over how many pairs might change. The effect is the proportion of changing pairs that change one way. Up to 10,000 pairs. The interval is the large-sample one for the difference between paired proportions.
- **Chi-square**: noncentral chi-square with noncentrality N w². The interval for w comes from the same distribution.

The exact tests count whole people, so their power moves up and down slightly as the sample grows. The answer is the first sample that reaches the target. When power dips below the target again at some larger sizes, the app also gives the total from which it no longer does.

## ANOVA and regression

- **ANOVA**: noncentral F with noncentrality N f², where N is the whole sample. In a factorial design the numerator degrees of freedom are those of the chosen effect, and the error degrees of freedom are N minus the number of cells.
- **Regression**: noncentral F with noncentrality N f², treating the predictors as fixed. f² is the R² being tested divided by the variance the full model leaves unexplained. One predictor is tested by t, so it can be one-sided.

Intervals for f, R² and partial R² come from the noncentral F, and the interval for one predictor's partial correlation from the noncentral t. The F planned for is its approximate expected value, (df₁ + noncentrality) / df₁, and for chi-square it is the expected value, df + noncentrality.

## Effect size tools

The tools (`effects.rs`) turn what a study reports into the effect a test asks for, with the standard formulas. Those that go between families, such as from an odds ratio to *d* (*d* = ln(OR) √3 / π) or from *r* to *d*, assume two groups of equal size.

Two tools make a published effect more cautious:

- **Shrink it by a chosen amount** moves the effect that share of the way to no effect. For a proportion or a correlation compared with another value, no effect is that other value.
- **Cautious limit** gives the lower end of a two-sided confidence interval around the published effect. For *d* it comes from the noncentral *t*, for *r* from Fisher's *z*, for *f* and *R*² from the noncentral *F*, for *w* from the noncentral chi-square, and for one proportion from Wilson's interval. A 60% interval is the usual choice (Perugini, Gallucci and Costantini, 2014).

## Several tests, and dropout

Bonferroni gives each of *m* tests an alpha of α / *m*. Šidák gives each 1 − (1 − α)^(1/*m*), which is exact when the tests are independent. The rest of the calculation uses that smaller alpha.

The number to recruit is the number needed divided by the share expected to stay, rounded up in each group.

## Where the distributions come from

The noncentral t, F and chi-square and the exact distribution of r were written for Prism Power from published definitions (`noncentral_t.rs`, `distributions.rs`) and contain no code from R or any other package. The central distributions come from the statistics crate shared by the Prism tools (`prismqda-stats` in openstage-core).

## Checks against R

The scripts in `tools/r` make the reference answers with R's `pwr` package and base R. The test suite requires power, effect sizes, alphas and widths to agree to six decimal places, and sample sizes to be identical. The 5,030 chosen cases cover every test in all five modes, one- and two-sided, from the smallest samples to very large ones. Another 4,125 have settings drawn at random. [validation-report.md](validation-report.md) counts them by test.

A second test checks a dense grid of designs for soundness: power and beta add to 1, power never falls and intervals never widen as the sample grows (except for the steps in the exact tests' power).

The effect size tools are compared with R in another 106 cases, to the same six places. The R code the app writes is checked by running it: 164 plans, covering every test and question, must give the app's own answer in R.
