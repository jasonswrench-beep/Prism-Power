<p align="center"><img src="assets/prism-power-banner.webp" alt="Prism Power: plan sample size and estimate statistical power." width="720"></p>

# Prism Power

A free desktop app that plans sample size and statistical power. It runs on your computer, with no account and no internet connection, and every result is checked against R. Prism Power is part of the PrismOpenResearch suite.

> **Status: early development.** All the calculations planned for the first release work. Still to come: effect size tools, exports, saved files and the installer.

| Family | Tests |
|---|---|
| Means | Independent, Welch, paired and one-sample t tests |
| Correlation | Pearson, point-biserial, and two independent correlations |
| Proportions | One proportion, two proportions, Fisher's exact, McNemar's, and chi-square for goodness of fit and independence |
| ANOVA | One-way, and factorial with two or three factors |
| Regression | The whole model, an increase in R², and one predictor |

Each test answers five questions:

| Mode | Question it answers |
|---|---|
| Sample size | How many participants do I need? |
| Power | How much power does my planned study have? |
| Sensitivity | How small an effect can my sample detect? |
| Criterion | Which alpha balances the two kinds of error? |
| Precision | How many participants for a confidence interval of a chosen width? |

[docs/methods.md](docs/methods.md) says how each answer is calculated and how it is checked.

## How it is built

- `crates/prism-power-core`: the calculations, in Rust.
- `app/ui`: the interface, in React and TypeScript.
- `app/src-tauri`: the desktop window, with Tauri 2.
- `tools/r`: the R scripts that make the reference answers.

## Working on it

You need Rust, Node.js 22 and, on Windows, the Visual Studio C++ build tools.

```bash
cargo test                              # the core, against the R reference answers
npm --prefix app/ui ci                  # once
npm --prefix app/ui test                # the interface's own tests

cd app/src-tauri
../ui/node_modules/.bin/tauri dev       # run the app
../ui/node_modules/.bin/tauri build     # make the installer
```

To run the screens in a browser instead, start `cargo run --example serve` and then `npm --prefix app/ui run dev`.

To remake the reference answers, install R with the `pwr` package and run `means.R`, `correlation.R`, `proportions.R` and `linear.R` in `tools/r` from the top folder, such as `Rscript tools/r/means.R`.

## License

Apache 2.0. The Inter font is under the SIL Open Font License (`app/ui/src/assets/fonts/Inter-OFL.txt`).
