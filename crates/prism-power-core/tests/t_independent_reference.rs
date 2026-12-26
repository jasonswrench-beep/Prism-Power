//! Every answer for the independent-samples t test against R (tools/r/t_independent.R): power, effect, α and width to six
//! decimal places, and exactly the same sample sizes.

use std::collections::BTreeMap;

use serde_json::{json, Value};

const FIXTURE: &str = include_str!("fixtures/t_independent.json");

#[test]
fn agrees_with_r() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let mut seen: BTreeMap<String, (usize, f64)> = BTreeMap::new();
    let mut wrong = Vec::new();
    for case in fixture["cases"].as_array().unwrap() {
        let mode = case["mode"].as_str().unwrap();
        let mut input = case["input"].clone();
        input["mode"] = json!(mode);
        let answer = prism_power_core::call("t_independent", input.clone()).unwrap_or_else(|e| panic!("{input}: {e}"));
        let entry = seen.entry(mode.into()).or_default();
        entry.0 += 1;
        for (name, want) in case["expect"].as_object().unwrap() {
            let (got, want) = (answer[name].as_f64().unwrap(), want.as_f64().unwrap());
            let off = (got - want).abs();
            let ok = if name.starts_with('n') { off == 0.0 } else { off < 5e-7 };
            entry.1 = entry.1.max(off);
            if !ok {
                wrong.push(format!("{input} {name}: {got}, R gives {want}"));
            }
        }
    }
    println!("cases and largest difference: {seen:?}");
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!(seen.len(), 5);
    assert!(seen.values().all(|(n, _)| *n >= 10));
}

fn fields(args: Value) -> Vec<String> {
    let e = prism_power_core::call("t_independent", args).unwrap_err();
    e["errors"].as_array().unwrap().iter().map(|e| e["field"].as_str().unwrap().to_string()).collect()
}

#[test]
fn names_every_bad_input() {
    assert_eq!(fields(json!({ "mode": "a_priori", "tails": 2, "alpha": 0, "power": 1.2, "d": 0, "ratio": -1 })), ["alpha", "d", "ratio", "power"]);
    assert_eq!(fields(json!({ "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.04, "d": 0.5, "ratio": 1 })), ["power"]);
    assert_eq!(fields(json!({ "mode": "achieved", "tails": 3, "alpha": 0.05, "d": 0.5, "n1": 1, "n2": 10.5 })), ["tails", "n1", "n2"]);
    assert_eq!(fields(json!({ "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "d": 0.0001, "ratio": 1 })), ["d"]);
    assert_eq!(fields(json!({ "mode": "precision" })), ["ratio", "confidence", "width"]);
    assert_eq!(fields(json!({ "mode": "nonsense" })), [""]);
}

#[test]
fn one_person_fewer_is_not_enough() {
    let ask = |args: Value| prism_power_core::call("t_independent", args).unwrap();
    let plan = ask(json!({ "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "d": 0.5, "ratio": 1 }));
    assert_eq!((plan["n1"].as_u64(), plan["total"].as_u64()), (Some(64), Some(128)));
    let short = ask(json!({ "mode": "achieved", "tails": 2, "alpha": 0.05, "d": 0.5, "n1": 63, "n2": 63 }));
    assert!(short["power"].as_f64().unwrap() < 0.8);
}

#[test]
fn a_negative_effect_is_the_same_plan() {
    let ask = |d: f64| prism_power_core::call("t_independent", json!({ "mode": "achieved", "tails": 1, "alpha": 0.05, "d": d, "n1": 20, "n2": 30 })).unwrap()["power"].clone();
    assert_eq!(ask(0.6), ask(-0.6));
}

#[test]
fn the_marked_answer_is_on_the_curve() {
    for input in [
        json!({ "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "d": 0.5, "ratio": 1.5 }),
        json!({ "mode": "achieved", "tails": 2, "alpha": 0.05, "d": 0.5, "n1": 30, "n2": 41 }),
        json!({ "mode": "precision", "ratio": 1, "confidence": 0.95, "width": 0.5 }),
    ] {
        let curve = &prism_power_core::call("t_independent", input).unwrap()["curve"];
        assert!(curve["points"].as_array().unwrap().contains(&curve["answer"]));
    }
}
