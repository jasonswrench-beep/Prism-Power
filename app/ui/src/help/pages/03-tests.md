# Choosing a test

Plan with the test you will use to analyze the data. Start from what you are measuring.

## A score or scale

| Your study | Test |
|---|---|
| Two separate groups | [Independent-samples *t* test](page:t_independent), or [Welch’s](page:t_welch) if one group varies more |
| The same people twice, or matched pairs | [Paired-samples *t* test](page:t_paired) |
| One group against a known value | [One-sample *t* test](page:t_one_sample) |
| Three or more separate groups | [One-way ANOVA](page:anova_oneway) |
| Two or three factors at once | [Factorial ANOVA](page:anova_factorial) |

## How measures go together

| Your study | Test |
|---|---|
| Two measures | [Pearson correlation](page:pearson) |
| A measure and membership in one of two groups | [Point-biserial correlation](page:point_biserial) |
| A correlation in one group against the same one in another | [Two independent correlations](page:two_correlations) |
| Several predictors of one outcome, together | [Regression: whole model](page:regression_r2) |
| What some predictors add to others | [Regression: increase in *R*²](page:regression_increase) |
| One predictor, holding the others constant | [Regression: one predictor](page:regression_coefficient) |

## Yes-or-no answers and categories

| Your study | Test |
|---|---|
| One proportion against a known value | [One proportion](page:one_proportion) |
| Two separate groups, large | [Two proportions](page:two_proportions) |
| Two separate groups of any size | [Fisher’s exact test](page:fisher) |
| The same people twice, or matched pairs | [McNemar’s exact test](page:mcnemar) |
| Counts across several categories | [Chi-square goodness of fit](page:chisq_fit) |
| Two sets of categories | [Chi-square test of independence](page:chisq_independence) |

## What isn’t here

This version doesn’t plan repeated-measures ANOVA with three or more occasions, multilevel models, mediation, structural equation models, or equivalence tests. A near match isn’t safe for these: ignoring repeated measures, or groups such as classrooms, can give an answer that is far too high or far too low.
