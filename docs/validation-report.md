# Validation report

Prism Power 0.1.0. Written by `cargo run --release --example validate`, which stops if any answer differs.

**All 9,155 answers agree with R.** The 3,988 sample sizes are identical, and every power, effect, alpha and width agrees to six decimal places.

R's answers come from R version 4.3.3 (2024-02-29), pwr 1.3.0; R version 4.3.3 (2024-02-29). They were made by the scripts in `tools/r`, which use R only for its output.

- **Chosen cases** (5,030): small and large samples, one and two tails, equal and unequal groups, and the ends of each scale.
- **Random cases** (4,125): settings drawn at random, so that agreement doesn't rest on round numbers.

| Test | Sample size | Power | Sensitivity | Criterion | Precision | Largest difference |
|---|---:|---:|---:|---:|---:|---:|
| Independent-samples t test | 192 + 50 | 320 + 50 | 61 + 50 | 136 + 50 | 40 + 50 | 6e-11 |
| Welch's t test | 144 + 50 | 216 + 50 | 72 + 50 | 108 + 50 | 24 + 50 | 7e-11 |
| Paired-samples t test | 16 + 50 | 32 + 50 | 16 + 50 | 16 + 50 | 4 + 50 | 1e-10 |
| One-sample t test | 32 + 50 | 160 + 50 | 35 + 50 | 68 + 50 | 4 + 50 | 1e-10 |
| Pearson correlation | 32 + 50 | 240 + 50 | 43 + 50 | 108 + 50 | 12 + 50 | 1e-11 |
| Point-biserial correlation | 24 + 50 | 72 + 50 | 23 + 50 | 36 + 50 | 8 + 50 | 9e-12 |
| Two independent correlations | 96 + 50 | 144 + 50 | 48 + 50 | 72 + 50 | 16 + 50 | 1e-11 |
| One proportion, exact | 48 + 25 | 128 + 25 | 58 + 25 | 56 + 25 | 16 + 25 | 7e-12 |
| Two proportions, large samples | 96 + 50 | 144 + 50 | 45 + 50 | 60 + 50 | 32 + 50 | 9e-12 |
| Two proportions, Fisher's exact | 8 + 25 | 72 + 25 | 8 + 25 | 48 + 25 | 32 + 25 | 7e-12 |
| Paired proportions, McNemar's exact | 16 + 25 | 64 + 25 | 24 + 25 | 32 + 25 | 8 + 25 | 6e-12 |
| Chi-square goodness of fit | 24 + 50 | 72 + 50 | 24 + 50 | 32 + 50 | 16 + 50 | 2e-11 |
| Chi-square test of independence | 16 + 50 | 32 + 50 | 16 + 50 | 16 + 50 | 8 + 50 | 2e-11 |
| One-way ANOVA | 48 + 50 | 192 + 50 | 48 + 50 | 78 + 50 | 24 + 50 | 3e-8 |
| Factorial ANOVA | 32 + 50 | 96 + 50 | 48 + 50 | 44 + 50 | 16 + 50 | 4e-9 |
| Regression: whole model | 36 + 50 | 96 + 50 | 29 + 50 | 42 + 50 | 24 + 50 | 4e-9 |
| Regression: increase in R² | 16 + 50 | 32 + 50 | 16 + 50 | 16 + 50 | 8 + 50 | 3e-9 |
| Regression: one predictor | 32 + 50 | 64 + 50 | 32 + 50 | 32 + 50 | 8 + 50 | 6e-12 |

Each cell is chosen + random cases.

## Also checked

- **Effect size tools**: 106 cases, to six decimal places.
- **R code**: 164 plans, covering every test and question. The code the app writes was run in R, and gave the app's answers.
- **Soundness**: over a dense grid of designs, power and beta add to 1, power never falls and intervals never widen as the sample grows, except for the steps in the exact tests' power.

[methods.md](methods.md) says how each answer is calculated.
