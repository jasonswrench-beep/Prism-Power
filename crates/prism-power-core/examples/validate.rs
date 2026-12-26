//! Writes docs/validation-report.md: every stored R answer compared with this version's, test by test. Run it from the
//! top folder before a release: `cargo run --release --example validate`. It stops if anything differs.

use std::collections::BTreeMap;
use std::fmt::Write;

use prism_power_core::call;
use serde_json::{json, Value};

const MODES: [(&str, &str); 5] = [("a_priori", "Sample size"), ("achieved", "Power"), ("sensitivity", "Sensitivity"), ("criterion", "Criterion"), ("precision", "Precision")];
const TESTS: [(&str, &str); 18] = [
    ("t_independent", "Independent-samples t test"),
    ("t_welch", "Welch's t test"),
    ("t_paired", "Paired-samples t test"),
    ("t_one_sample", "One-sample t test"),
    ("pearson", "Pearson correlation"),
    ("point_biserial", "Point-biserial correlation"),
    ("two_correlations", "Two independent correlations"),
    ("one_proportion", "One proportion, exact"),
    ("two_proportions", "Two proportions, large samples"),
    ("fisher", "Two proportions, Fisher's exact"),
    ("mcnemar", "Paired proportions, McNemar's exact"),
    ("chisq_fit", "Chi-square goodness of fit"),
    ("chisq_independence", "Chi-square test of independence"),
    ("anova_oneway", "One-way ANOVA"),
    ("anova_factorial", "Factorial ANOVA"),
    ("regression_r2", "Regression: whole model"),
    ("regression_increase", "Regression: increase in R²"),
    ("regression_coefficient", "Regression: one predictor"),
];

fn read(name: &str) -> Value {
    let path = format!("crates/prism-power-core/tests/fixtures/{name}.json");
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))).unwrap()
}

/// How far an answer is from R's, after checking it is within the limits: exact for sample sizes, six decimals otherwise.
fn off(what: &str, name: &str, got: &Value, want: &Value) -> f64 {
    let off = (got.as_f64().unwrap_or(f64::NAN) - want.as_f64().unwrap()).abs();
    assert!(if name.starts_with('n') { off == 0.0 } else { off < 5e-7 }, "{what} {name}: {got}, R gives {want}");
    off
}

fn main() {
    let mut seen: BTreeMap<(String, String), [usize; 2]> = BTreeMap::new();
    let (mut worst, mut sizes, mut total) = (BTreeMap::<String, f64>::new(), 0, [0, 0]);
    let mut made = Vec::new();
    for (kind, prefix) in ["", "sweep_"].iter().enumerate() {
        for name in ["means", "correlation", "proportions", "linear"] {
            let fixture = read(&format!("{prefix}{name}"));
            let with = fixture["made_with"].as_str().unwrap().to_string();
            if !made.contains(&with) {
                made.push(with);
            }
            for case in fixture["cases"].as_array().unwrap() {
                let (test, mode) = (case["test"].as_str().unwrap().to_string(), case["mode"].as_str().unwrap().to_string());
                let mut input = case["input"].clone();
                (input["test"], input["mode"]) = (json!(test), json!(mode));
                let answer = call("analyze", input.clone()).unwrap_or_else(|e| panic!("{input}: {e}"));
                for (name, want) in case["expect"].as_object().unwrap() {
                    let d = off(&input.to_string(), name, &answer[name], want);
                    sizes += usize::from(name.starts_with('n'));
                    let w = worst.entry(test.clone()).or_default();
                    *w = w.max(d);
                }
                seen.entry((test, mode)).or_default()[kind] += 1;
                total[kind] += 1;
            }
        }
    }
    let effects = read("effects");
    for case in effects["cases"].as_array().unwrap() {
        let found = call("effect", case["ask"].clone()).unwrap_or_else(|e| panic!("{}: {e}", case["ask"]));
        for part in ["fill", "also"] {
            let got: BTreeMap<String, f64> = serde_json::from_value(found[part].clone()).map(|v: Vec<(String, f64)>| v.into_iter().collect()).unwrap();
            for (name, want) in case[part].as_object().into_iter().flatten() {
                off(&case["ask"].to_string(), &format!("={name}"), &json!(got[name]), want);
            }
        }
    }
    let count = |v: &Value| v["cases"].as_array().unwrap().len();
    let comma = |n: usize| if n < 1000 { n.to_string() } else { format!("{},{:03}", n / 1000, n % 1000) };

    let mut out = String::new();
    let version = env!("CARGO_PKG_VERSION");
    writeln!(out, "# Validation report\n\nPrism Power {version}. Written by `cargo run --release --example validate`, which stops if any answer differs.\n").unwrap();
    writeln!(out, "**All {} answers agree with R.** The {} sample sizes are identical, and every power, effect, alpha and width agrees to six decimal places.\n", comma(total[0] + total[1]), comma(sizes)).unwrap();
    writeln!(out, "R's answers come from {}. They were made by the scripts in `tools/r`, which use R only for its output.\n", made.join("; ")).unwrap();
    writeln!(out, "- **Chosen cases** ({}): small and large samples, one and two tails, equal and unequal groups, and the ends of each scale.", comma(total[0])).unwrap();
    writeln!(out, "- **Random cases** ({}): settings drawn at random, so that agreement doesn't rest on round numbers.\n", comma(total[1])).unwrap();
    writeln!(out, "| Test | {} | Largest difference |\n|---|{}---:|", MODES.map(|m| m.1).join(" | "), "---:|".repeat(5)).unwrap();
    for (id, name) in TESTS {
        let cells = MODES.map(|(mode, _)| seen.get(&(id.into(), mode.into())).map_or("none".into(), |n| format!("{} + {}", n[0], n[1])));
        writeln!(out, "| {name} | {} | {:.0e} |", cells.join(" | "), worst[id]).unwrap();
    }
    writeln!(out, "\nEach cell is chosen + random cases.\n\n## Also checked\n").unwrap();
    writeln!(out, "- **Effect size tools**: {} cases, to six decimal places.", count(&effects)).unwrap();
    writeln!(out, "- **R code**: {} plans, covering every test and question. The code the app writes was run in R, and gave the app's answers.", count(&read("rcode"))).unwrap();
    writeln!(out, "- **Soundness**: over a dense grid of designs, power and beta add to 1, power never falls and intervals never widen as the sample grows, except for the steps in the exact tests' power.\n").unwrap();
    writeln!(out, "[methods.md](methods.md) says how each answer is calculated.").unwrap();
    std::fs::write("docs/validation-report.md", &out).unwrap();
    println!("{out}");
}
