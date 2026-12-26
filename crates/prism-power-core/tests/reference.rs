//! Every test and mode against R (tools/r): power, effect, α and width to six decimal places, and exactly the same
//! sample sizes. Then the checks on what is entered.

use std::collections::BTreeMap;

use prism_power_core::call;
use serde_json::{json, Value};

fn against_r(fixture: &str, tests: usize) {
    let fixture: Value = serde_json::from_str(fixture).unwrap();
    let mut seen: BTreeMap<(String, String), (usize, f64)> = BTreeMap::new();
    let mut wrong = Vec::new();
    for case in fixture["cases"].as_array().unwrap() {
        let mut input = case["input"].clone();
        (input["test"], input["mode"]) = (case["test"].clone(), case["mode"].clone());
        let answer = match call("analyze", input.clone()) {
            Ok(a) => a,
            Err(e) => {
                wrong.push(format!("{input}: {e}"));
                continue;
            }
        };
        let name = |k: &str| case[k].as_str().unwrap().to_string();
        let entry = seen.entry((name("test"), name("mode"))).or_default();
        entry.0 += 1;
        for (name, want) in case["expect"].as_object().unwrap() {
            let (got, want) = (answer[name].as_f64().unwrap_or(f64::NAN), want.as_f64().unwrap());
            let off = (got - want).abs();
            entry.1 = entry.1.max(off);
            if !(if name.starts_with('n') { off == 0.0 } else { off < 5e-7 }) {
                wrong.push(format!("{input} {name}: {got}, R gives {want}"));
            }
        }
    }
    println!("cases and largest difference: {seen:#?}");
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong[..wrong.len().min(40)].join("\n"));
    let mut by_test: BTreeMap<&str, usize> = BTreeMap::new();
    for ((test, _), (n, _)) in &seen {
        *by_test.entry(test).or_default() += n;
    }
    assert_eq!(by_test.len(), tests);
    assert!(by_test.values().all(|n| *n >= 10));
}

#[test]
fn means_agree_with_r() {
    against_r(include_str!("fixtures/means.json"), 4);
}

#[test]
fn correlation_agrees_with_r() {
    against_r(include_str!("fixtures/correlation.json"), 3);
}

#[test]
fn proportions_agree_with_r() {
    against_r(include_str!("fixtures/proportions.json"), 6);
}

#[test]
fn linear_models_agree_with_r() {
    against_r(include_str!("fixtures/linear.json"), 5);
}

/// The release check: the same comparison at settings drawn at random (tools/r/sweep.R).
#[test]
fn random_settings_agree_with_r() {
    std::thread::scope(|s| {
        s.spawn(|| against_r(include_str!("fixtures/sweep_means.json"), 4));
        s.spawn(|| against_r(include_str!("fixtures/sweep_correlation.json"), 3));
        s.spawn(|| against_r(include_str!("fixtures/sweep_proportions.json"), 6));
        s.spawn(|| against_r(include_str!("fixtures/sweep_linear.json"), 5));
    });
}

fn ask(args: Value) -> Value {
    call("analyze", args.clone()).unwrap_or_else(|e| panic!("{args}: {e}"))
}

fn fields(args: Value) -> Vec<String> {
    let e = call("analyze", args).unwrap_err();
    e["errors"].as_array().unwrap().iter().map(|e| e["field"].as_str().unwrap().to_string()).collect()
}

#[test]
fn names_every_bad_input() {
    let t = |rest: Value| {
        let mut args = json!({ "test": "t_independent", "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "effect": 0.5, "ratio": 1 });
        args.as_object_mut().unwrap().extend(rest.as_object().unwrap().clone());
        fields(args)
    };
    assert_eq!(t(json!({ "alpha": 0, "power": 1.2, "effect": 0, "ratio": -1 })), ["alpha", "effect", "ratio", "power"]);
    assert_eq!(t(json!({ "power": 0.04 })), ["power"]);
    assert_eq!(t(json!({ "effect": 0.0001 })), ["effect"]);
    assert_eq!(t(json!({ "mode": "achieved", "tails": 3, "n1": 1, "n2": 10.5 })), ["tails", "n1", "n2"]);
    assert_eq!(t(json!({ "mode": "precision" })), ["confidence", "width"]);
    assert_eq!(t(json!({ "mode": "nonsense" })), [""]);
    assert_eq!(t(json!({ "test": "t_welch" })), ["sd_ratio"]);
    assert_eq!(t(json!({ "test": "one_proportion", "baseline": 0.5 })), ["effect"]);
    assert_eq!(t(json!({ "test": "one_proportion", "baseline": 1 })), ["baseline"]);
    assert_eq!(t(json!({ "test": "anova_oneway", "effect": -0.2 })), ["groups", "effect"]);
    assert_eq!(t(json!({ "test": "anova_factorial", "levels_a": 2, "levels_b": 2, "levels_c": 1, "term": "ac" })), ["term"]);
    assert_eq!(t(json!({ "test": "regression_increase", "predictors": 3, "tested": 4, "baseline": 0.1 })), ["tested"]);
    assert_eq!(t(json!({ "test": "regression_increase", "predictors": 3, "tested": 1, "baseline": 0.6 })), ["effect"]);
    assert_eq!(t(json!({ "test": "regression_coefficient", "predictors": 1, "baseline": 0.1 })), ["baseline"]);
    // An exact test says where its limit is.
    let e = call("analyze", json!({ "test": "fisher", "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "baseline": 0.5, "effect": 0.51, "ratio": 1 })).unwrap_err();
    assert!(e.to_string().contains("groups larger than 2,000"), "{e}");
}

#[test]
fn known_plans() {
    // The usual textbook answers.
    let n = |args: Value| ask(args)["total"].as_u64().unwrap();
    assert_eq!(n(json!({ "test": "t_independent", "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "effect": 0.5, "ratio": 1 })), 128);
    assert_eq!(n(json!({ "test": "pearson", "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "effect": 0.3 })), 84);
    assert_eq!(n(json!({ "test": "anova_oneway", "mode": "a_priori", "alpha": 0.05, "power": 0.8, "effect": 0.25, "groups": 3 })), 159);
    assert_eq!(n(json!({ "test": "chisq_independence", "mode": "a_priori", "alpha": 0.05, "power": 0.8, "effect": 0.3, "rows": 2, "columns": 2 })), 88);
}

#[test]
fn the_sign_of_a_difference_does_not_change_the_plan() {
    for test in ["t_one_sample", "pearson", "point_biserial"] {
        let power = |e: f64| ask(json!({ "test": test, "mode": "achieved", "tails": 1, "alpha": 0.05, "effect": e, "n": 30 }))["power"].clone();
        assert_eq!(power(0.4), power(-0.4));
    }
}

#[test]
fn a_dipping_power_is_reported() {
    // From steady_total on, no sample in a long run falls below the target; the one before it does.
    let args = |mode: &str| json!({ "test": "one_proportion", "mode": mode, "tails": 2, "alpha": 0.05, "power": 0.8, "baseline": 0.5, "effect": 0.65 });
    let plan = ask(args("a_priori"));
    let steady = plan["steady_total"].as_u64().unwrap();
    assert!(steady > plan["total"].as_u64().unwrap());
    let power = |n: u64| {
        let mut a = args("achieved");
        a["n"] = json!(n);
        ask(a)["power"].as_f64().unwrap()
    };
    assert!(power(steady - 1) < 0.8);
    assert!((steady..steady + 300).all(|n| power(n) >= 0.8));
}

#[test]
fn the_marked_answer_is_on_the_curve() {
    for input in [
        json!({ "test": "t_independent", "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "effect": 0.5, "ratio": 1.5 }),
        json!({ "test": "t_independent", "mode": "achieved", "tails": 2, "alpha": 0.05, "effect": 0.5, "n1": 30, "n2": 41 }),
        json!({ "test": "anova_oneway", "mode": "precision", "groups": 3, "effect": 0.3, "confidence": 0.95, "width": 0.3 }),
    ] {
        let curve = &ask(input)["curve"];
        assert!(curve["points"].as_array().unwrap().contains(&curve["answer"]));
    }
}

/// The app answers as the person types, so even an extreme plan has to come back quickly. (Run with --release.)
#[test]
#[ignore]
fn timing() {
    for input in [
        json!({ "test": "t_independent", "mode": "precision", "ratio": 1, "confidence": 0.95, "width": 0.002 }),
        json!({ "test": "t_welch", "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "effect": 0.003, "ratio": 1, "sd_ratio": 2 }),
        json!({ "test": "pearson", "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "effect": 0.002 }),
        json!({ "test": "point_biserial", "mode": "precision", "effect": 0.2, "confidence": 0.95, "width": 0.01 }),
        json!({ "test": "one_proportion", "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "baseline": 0.5, "effect": 0.501 }),
        json!({ "test": "mcnemar", "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "discordant": 0.2, "effect": 0.54 }),
        json!({ "test": "mcnemar", "mode": "sensitivity", "tails": 2, "alpha": 0.05, "power": 0.8, "discordant": 0.2, "n": 10000 }),
        json!({ "test": "fisher", "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "baseline": 0.5, "effect": 0.55, "ratio": 1 }),
        json!({ "test": "fisher", "mode": "achieved", "tails": 2, "alpha": 0.05, "baseline": 0.5, "effect": 0.55, "n1": 2000, "n2": 2000 }),
        json!({ "test": "fisher", "mode": "sensitivity", "tails": 2, "alpha": 0.05, "power": 0.8, "baseline": 0.5, "n1": 2000, "n2": 2000 }),
        json!({ "test": "anova_factorial", "mode": "a_priori", "alpha": 0.05, "power": 0.8, "effect": 0.002, "levels_a": 2, "levels_b": 2, "levels_c": 1, "term": "ab" }),
        json!({ "test": "anova_oneway", "mode": "achieved", "alpha": 0.05, "effect": 5, "groups": 3, "n": 10000000 }),
        json!({ "test": "regression_r2", "mode": "precision", "predictors": 5, "effect": 0.2, "confidence": 0.95, "width": 0.002 }),
    ] {
        let start = std::time::Instant::now();
        let outcome = call("analyze", input.clone()).map(|a| a["total"].clone());
        println!("{:>8.0?}  {input} -> {outcome:?}", start.elapsed());
    }
}
