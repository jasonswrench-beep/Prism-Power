<p align="center"><img src="assets/prism-power-banner.webp" alt="Prism Power: plan sample size and estimate statistical power." width="720"></p>

# Prism Power

A free desktop app that plans sample size and statistical power. It runs on your computer, with no account and no internet connection, and every result is checked against R. Prism Power is part of the PrismOpenResearch suite.

> **Status: early development.** Working now: the independent-samples t test, in all five modes.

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

To remake the reference answers, install R with the `pwr` package and run `Rscript tools/r/t_independent.R`.

## License

Apache 2.0. The Inter font is under the SIL Open Font License (`app/ui/src/assets/fonts/Inter-OFL.txt`).
