# Methods

Every test answers the same five questions, and the search for each answer is the same code (`solve.rs`). A test supplies only its power and the width of its confidence interval.

| Mode | How the answer is found |
|---|---|
| Sample size | The smallest sample whose power reaches the power asked for. Group 2 is group 1 times the ratio, rounded up. ANOVA groups and cells are equal. |
| Power | The chance of a significant result, given the effect. A two-sided test counts both tails. |
| Sensitivity | The effect at which power equals the power asked for. Where effects lie on both sides of a comparison value, such as proportions, both are given. |
| Criterion | The alpha at which beta is the chosen multiple of alpha. In an exact test beta moves in jumps as alpha changes, so an exact balance may not exist; the answer is then the alpha just below the jump, where beta is the larger. |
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

## Sources

| Formula | Source |
|---|---|
| Noncentral *t*, and power of the *t* tests | Johnson and Welch (1940) |
| Welch's test and its degrees of freedom | Welch (1938); Satterthwaite (1946) |
| Noncentral *F* and chi-square | Patnaik (1949) |
| Effect sizes *d*, *h*, *q*, *w*, *f* and *f*², and noncentrality as a function of them | Cohen (1988) |
| Exact distribution of *r* | Hotelling (1953) |
| Fisher's *z* and its interval | Fisher (1921) |
| Interval for one proportion | Wilson (1927) |
| Interval for the difference between two proportions | Newcombe (1998) |
| Power of Fisher's exact test | Bennett and Hsu (1960) |
| McNemar's test | McNemar (1947) |
| Intervals from noncentral distributions | Steiger (2004) |
| Hedges' *g* | Hedges (1981) |
| *d* from an odds ratio | Hasselblad and Hedges (1995) |
| Bonferroni's and Šidák's adjustments | Dunn (1961); Šidák (1967) |
| Cautious limit | Perugini et al. (2014) |

- Bennett, B. M., & Hsu, P. (1960). On the power function of the exact test for the 2 × 2 contingency table. *Biometrika*, *47*(3–4), 393–398. https://doi.org/10.1093/biomet/47.3-4.393
- Cohen, J. (1988). *Statistical power analysis for the behavioral sciences* (2nd ed.). Lawrence Erlbaum Associates.
- Dunn, O. J. (1961). Multiple comparisons among means. *Journal of the American Statistical Association*, *56*(293), 52–64. https://doi.org/10.1080/01621459.1961.10482090
- Fisher, R. A. (1921). On the probable error of a coefficient of correlation deduced from a small sample. *Metron*, *1*, 3–32.
- Hasselblad, V., & Hedges, L. V. (1995). Meta-analysis of screening and diagnostic tests. *Psychological Bulletin*, *117*(1), 167–178. https://doi.org/10.1037/0033-2909.117.1.167
- Hedges, L. V. (1981). Distribution theory for Glass's estimator of effect size and related estimators. *Journal of Educational Statistics*, *6*(2), 107–128. https://doi.org/10.3102/10769986006002107
- Hotelling, H. (1953). New light on the correlation coefficient and its transforms. *Journal of the Royal Statistical Society: Series B*, *15*(2), 193–232. https://doi.org/10.1111/j.2517-6161.1953.tb00135.x
- Johnson, N. L., & Welch, B. L. (1940). Applications of the non-central *t*-distribution. *Biometrika*, *31*(3–4), 362–389. https://doi.org/10.1093/biomet/31.3-4.362
- McNemar, Q. (1947). Note on the sampling error of the difference between correlated proportions or percentages. *Psychometrika*, *12*(2), 153–157. https://doi.org/10.1007/BF02295996
- Newcombe, R. G. (1998). Interval estimation for the difference between independent proportions: Comparison of eleven methods. *Statistics in Medicine*, *17*(8), 873–890.
- Patnaik, P. B. (1949). The non-central χ²- and *F*-distributions and their applications. *Biometrika*, *36*(1–2), 202–232. https://doi.org/10.1093/biomet/36.1-2.202
- Perugini, M., Gallucci, M., & Costantini, G. (2014). Safeguard power as a protection against imprecise power estimates. *Perspectives on Psychological Science*, *9*(3), 319–332. https://doi.org/10.1177/1745691614528519
- Satterthwaite, F. E. (1946). An approximate distribution of estimates of variance components. *Biometrics Bulletin*, *2*(6), 110–114. https://doi.org/10.2307/3002019
- Šidák, Z. (1967). Rectangular confidence regions for the means of multivariate normal distributions. *Journal of the American Statistical Association*, *62*(318), 626–633. https://doi.org/10.1080/01621459.1967.10482935
- Steiger, J. H. (2004). Beyond the *F* test: Effect size confidence intervals and tests of close fit in the analysis of variance and contrast analysis. *Psychological Methods*, *9*(2), 164–182. https://doi.org/10.1037/1082-989X.9.2.164
- Welch, B. L. (1938). The significance of the difference between two means when the population variances are unequal. *Biometrika*, *29*(3–4), 350–362. https://doi.org/10.1093/biomet/29.3-4.350
- Wilson, E. B. (1927). Probable inference, the law of succession, and statistical inference. *Journal of the American Statistical Association*, *22*(158), 209–212. https://doi.org/10.1080/01621459.1927.10502953

## Checks against R

The scripts in `tools/r` make the reference answers with R's `pwr` package and base R. The test suite requires power, effect sizes, alphas and widths to agree to six decimal places, and sample sizes to be identical. The 5,030 chosen cases cover every test in all five modes, one- and two-sided, from the smallest samples to very large ones. Another 4,125 have settings drawn at random. [validation-report.md](validation-report.md) counts them by test.

A second test checks a dense grid of designs for soundness: power and beta add to 1, power never falls and intervals never widen as the sample grows (except for the steps in the exact tests' power).

The effect size tools are compared with R in another 106 cases, to the same six places. The R code the app writes is checked by running it: 164 plans, covering every test and question, must give the app's own answer in R.
