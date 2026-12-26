# Methods

## Independent-samples t test

Student's test, which assumes equal variances. For group sizes n₁ and n₂ and a standardized mean difference d, the test statistic follows a noncentral t distribution with n₁ + n₂ − 2 degrees of freedom and noncentrality d √(n₁n₂ / (n₁ + n₂)).

| Mode | How the answer is found |
|---|---|
| Sample size | The smallest group 1 whose power reaches the power asked for. Group 2 is group 1 times the ratio, rounded up, and at least 2. |
| Power | The chance that the statistic falls beyond the critical value. A two-sided test counts both tails. |
| Sensitivity | The d at which power equals the power asked for. |
| Criterion | The alpha at which beta is the chosen multiple of alpha. |
| Precision | The smallest group 1 for which the confidence interval for the mean difference, 2 t √(1/n₁ + 1/n₂) standard deviations wide, is no wider than asked. This is the width when the sample's standard deviation equals the one planned for; an actual interval will be somewhat wider or narrower. |

A one-sided test puts all of alpha in the predicted direction, so the sign of d makes no difference.

## The noncentral t distribution

`crates/prism-power-core/src/noncentral_t.rs` integrates the distribution's definition numerically. It was written for Prism Power and contains no code from R or any other package. The central t and normal distributions come from the statistics crate shared by the Prism tools (`prismqda-stats` in openstage-core).

## Checks against R

`tools/r/t_independent.R` makes the reference answers with R's `pwr` package and base R. The test suite requires power, effect sizes, alphas and widths to agree to six decimal places, and sample sizes to be identical. The 619 cases cover all five modes, groups from 2 to 50,000, unequal groups, one- and two-sided tests, and very small and very large effects.

A second test checks a dense grid of designs for soundness: power and beta add to 1, and power never falls as the groups grow.
