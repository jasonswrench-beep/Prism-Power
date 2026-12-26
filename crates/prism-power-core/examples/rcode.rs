//! Development only: writes the R code for a set of plans as numbered files, for tools/r/rcode.R to run. Each file's
//! first line is its plan.

use serde_json::{json, Value};

fn main() {
    let dir = std::env::args().nth(1).expect("give a folder to write to");
    let tests = [
        json!({ "test": "t_one_sample", "effect": -0.4 }),
        json!({ "test": "t_paired", "effect": 0.35 }),
        json!({ "test": "t_independent", "effect": 0.5 }),
        json!({ "test": "t_welch", "effect": 0.6, "sd_ratio": 1.8 }),
        json!({ "test": "pearson", "effect": 0.3 }),
        json!({ "test": "point_biserial", "effect": 0.25 }),
        json!({ "test": "two_correlations", "baseline": 0.1, "effect": 0.45 }),
        json!({ "test": "two_correlations", "baseline": 0.5, "effect": 0.1 }),
        json!({ "test": "one_proportion", "baseline": 0.5, "effect": 0.65 }),
        json!({ "test": "one_proportion", "baseline": 0.3, "effect": 0.12 }),
        json!({ "test": "two_proportions", "baseline": 0.3, "effect": 0.5 }),
        json!({ "test": "fisher", "baseline": 0.2, "effect": 0.55 }),
        json!({ "test": "fisher", "baseline": 0.7, "effect": 0.3 }),
        json!({ "test": "mcnemar", "discordant": 0.4, "effect": 0.8 }),
        json!({ "test": "chisq_fit", "groups": 4, "effect": 0.3 }),
        json!({ "test": "chisq_independence", "rows": 2, "columns": 3, "effect": 0.25 }),
        json!({ "test": "anova_oneway", "groups": 3, "effect": 0.3 }),
        json!({ "test": "anova_factorial", "levels_a": 2, "levels_b": 3, "levels_c": 2, "term": "ab", "effect": 0.2 }),
        json!({ "test": "regression_r2", "predictors": 4, "effect": 0.12 }),
        json!({ "test": "regression_increase", "predictors": 5, "tested": 2, "baseline": 0.2, "effect": 0.06 }),
        json!({ "test": "regression_coefficient", "predictors": 3, "baseline": 0.1, "effect": 0.05 }),
    ];
    let modes = [
        json!({ "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "ratio": 1, "dropout": 0.15 }),
        json!({ "mode": "a_priori", "tails": 1, "alpha": 0.05, "power": 0.9, "ratio": 1.5, "adjustment": "bonferroni", "comparisons": 3 }),
        json!({ "mode": "achieved", "tails": 2, "alpha": 0.05, "n": 45, "n1": 30, "n2": 41, "adjustment": "sidak", "comparisons": 2 }),
        json!({ "mode": "sensitivity", "tails": 2, "alpha": 0.05, "power": 0.8, "n": 45, "n1": 30, "n2": 41 }),
        json!({ "mode": "sensitivity", "tails": 1, "alpha": 0.01, "power": 0.9, "n": 80, "n1": 60, "n2": 50 }),
        json!({ "mode": "criterion", "tails": 2, "beta_alpha": 4, "n": 45, "n1": 30, "n2": 41 }),
        json!({ "mode": "precision", "width": 0.3, "confidence": 0.95, "ratio": 2, "dropout": 0.1 }),
    ];
    // Far ends of the scale, where a search in R could run out of room.
    let far = [
        json!({ "test": "t_independent", "effect": 3, "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "ratio": 1 }),
        json!({ "test": "t_independent", "mode": "sensitivity", "tails": 2, "alpha": 0.001, "power": 0.95, "n1": 3, "n2": 3 }),
        json!({ "test": "t_independent", "effect": 0.02, "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "ratio": 1 }),
        json!({ "test": "t_one_sample", "mode": "sensitivity", "tails": 2, "alpha": 0.05, "power": 0.8, "n": 20000 }),
        json!({ "test": "pearson", "effect": 0.03, "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8 }),
        json!({ "test": "pearson", "mode": "sensitivity", "tails": 2, "alpha": 0.05, "power": 0.8, "n": 5 }),
        json!({ "test": "pearson", "effect": 0.8, "mode": "criterion", "beta_alpha": 1, "tails": 2, "n": 40 }),
        json!({ "test": "point_biserial", "effect": 0, "mode": "precision", "width": 0.05, "confidence": 0.99 }),
        json!({ "test": "one_proportion", "baseline": 0.95, "mode": "sensitivity", "tails": 2, "alpha": 0.05, "power": 0.8, "n": 40 }),
        json!({ "test": "two_proportions", "baseline": 0.02, "mode": "sensitivity", "tails": 2, "alpha": 0.05, "power": 0.8, "n1": 300, "n2": 300 }),
        json!({ "test": "fisher", "baseline": 0.5, "effect": 0.6, "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "ratio": 1 }),
        // A tail's chance equals alpha exactly: 1/20, 2/20, 1/16 and 1/125.
        json!({ "test": "fisher", "baseline": 0.1, "effect": 0.9, "mode": "achieved", "tails": 1, "alpha": 0.05, "n1": 3, "n2": 3 }),
        json!({ "test": "fisher", "baseline": 0.1, "effect": 0.9, "mode": "achieved", "tails": 2, "alpha": 0.1, "n1": 3, "n2": 3 }),
        json!({ "test": "one_proportion", "baseline": 0.5, "effect": 0.9, "mode": "achieved", "tails": 1, "alpha": 0.0625, "n": 4 }),
        json!({ "test": "one_proportion", "baseline": 0.2, "effect": 0.9, "mode": "achieved", "tails": 1, "alpha": 0.008, "n": 3 }),
        json!({ "test": "mcnemar", "discordant": 0.1, "effect": 0.6, "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8 }),
        json!({ "test": "chisq_fit", "groups": 2, "mode": "sensitivity", "alpha": 0.05, "power": 0.8, "n": 2 }),
        json!({ "test": "anova_oneway", "groups": 2, "mode": "sensitivity", "alpha": 0.01, "power": 0.95, "n": 2 }),
        json!({ "test": "anova_oneway", "groups": 4, "effect": 0.02, "mode": "precision", "width": 0.05, "confidence": 0.95 }),
        json!({ "test": "regression_r2", "predictors": 3, "effect": 0.9, "mode": "precision", "width": 0.05, "confidence": 0.95 }),
        json!({ "test": "regression_r2", "predictors": 3, "mode": "sensitivity", "alpha": 0.05, "power": 0.95, "n": 6 }),
    ];
    let mut n = 0;
    let all = tests.iter().flat_map(|test| {
        modes.iter().map(|mode| {
            let mut plan: Value = test.clone();
            plan.as_object_mut().unwrap().extend(mode.as_object().unwrap().clone());
            plan
        })
    });
    for plan in all.chain(far) {
        let code = prism_power_core::call("r_code", plan.clone()).unwrap_or_else(|e| panic!("{plan}: {e}"));
        n += 1;
        std::fs::write(format!("{dir}/{n:03}.R"), format!("{plan}\n{}", code.as_str().unwrap())).unwrap();
    }
}
