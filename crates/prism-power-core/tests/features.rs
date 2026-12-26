//! What is built around the calculations: the effect size tools (against R), shared α, dropout, tables and batches.

use std::collections::{BTreeMap, BTreeSet};

use prism_power_core::call;
use serde_json::{json, Value};

fn ask(cmd: &str, args: Value) -> Value {
    call(cmd, args.clone()).unwrap_or_else(|e| panic!("{args}: {e}"))
}

fn fields(cmd: &str, args: Value) -> Vec<String> {
    let e = call(cmd, args).unwrap_err();
    e["errors"].as_array().unwrap().iter().map(|e| e["field"].as_str().unwrap().to_string()).collect()
}

#[test]
fn effect_sizes_agree_with_r() {
    let fixture: Value = serde_json::from_str(include_str!("fixtures/effects.json")).unwrap();
    let mut tools = BTreeSet::new();
    for case in fixture["cases"].as_array().unwrap() {
        tools.insert(case["ask"]["tool"].as_str().unwrap());
        let got = ask("effect", case["ask"].clone());
        for part in ["fill", "also"] {
            for (name, want) in case[part].as_object().unwrap() {
                let found = got[part].as_array().unwrap().iter().find(|p| p[0] == name.as_str()).and_then(|p| p[1].as_f64());
                let off = (found.unwrap_or(f64::NAN) - want.as_f64().unwrap()).abs();
                assert!(off < 5e-7, "{} {part} {name}: {found:?}, R gives {want}", case["ask"]);
            }
        }
        assert_eq!(got["fill"].as_array().unwrap().len(), case["fill"].as_object().unwrap().len(), "{case}");
    }
    assert_eq!(tools.len(), 41, "{tools:?}");
}

#[test]
fn effect_tools_name_bad_inputs() {
    let t = |tool: &str, values: Value| fields("effect", json!({ "tool": tool, "values": values }));
    assert_eq!(t("d_from_means", json!({ "m1": 1, "sd1": 0, "n1": 1.5, "m2": "abc", "sd2": 1 })), ["sd1", "n1", "m2", "n2"]);
    assert_eq!(t("p_from_rr", json!({ "baseline": 0.6, "risk_ratio": 2 })), ["risk_ratio"]);
    assert_eq!(t("increase_from_r2s", json!({ "full": 0.2, "others": 0.3 })), ["full"]);
    assert_eq!(t("nothing", json!({})), [""]);
    // A study whose interval reaches zero can't give a cautious value.
    assert_eq!(t("lower_d", json!({ "published": 0.1, "n1": 10, "n2": 10, "confidence": 0.6 })), [""]);
    let lists = |planned: Value| fields("effect", json!({ "tool": "w_from_proportions", "lists": { "expected": [1, 1, 1], "planned": planned } }));
    assert_eq!(lists(json!([1, 2])), ["planned"]);
    assert_eq!(lists(json!([1, 2, "x"])), ["planned"]);
}

fn plan(rest: Value) -> Value {
    let mut args = json!({ "test": "t_independent", "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "effect": 0.5, "ratio": 1 });
    args.as_object_mut().unwrap().extend(rest.as_object().unwrap().clone());
    args
}

#[test]
fn several_tests_share_alpha() {
    let shared = ask("analyze", plan(json!({ "adjustment": "bonferroni", "comparisons": 5 })));
    let alone = ask("analyze", plan(json!({ "alpha": 0.01 })));
    assert_eq!(shared["total"], alone["total"]);
    assert_eq!((shared["alpha"].as_f64().unwrap() * 5.0, shared["alpha_overall"].as_f64().unwrap()), (0.05, 0.05));
    let sidak = ask("analyze", plan(json!({ "adjustment": "sidak", "comparisons": 5 })))["alpha"].as_f64().unwrap();
    assert!((1.0 - (1.0 - sidak).powi(5) - 0.05).abs() < 1e-15);
    assert!(ask("analyze", plan(json!({ "adjustment": "none" }))).get("alpha_overall").is_none());
    assert_eq!(fields("analyze", plan(json!({ "adjustment": "bonferroni" }))), ["comparisons"]);
}

#[test]
fn dropout_raises_recruitment() {
    let r = |rest: Value| ask("analyze", plan(rest))["recruit"].clone();
    assert_eq!(r(json!({ "dropout": 0.2 })), json!({ "n1": 80, "n2": 80, "total": 160 }));
    assert_eq!(r(json!({ "dropout": 0.15 })), json!({ "n1": 76, "n2": 76, "total": 152 }));
    assert_eq!(r(json!({ "dropout": 0 })), Value::Null);
    assert_eq!(r(json!({ "test": "anova_oneway", "groups": 3, "effect": 0.25, "dropout": 0.1 })), json!({ "n1": 59, "total": 177 }));
    // What can't be read as a number is a mistake to point out, not a missing answer.
    assert_eq!(fields("analyze", plan(json!({ "dropout": "15%" }))), ["dropout"]);
}

#[test]
fn tables_hold_the_same_answers_as_single_plans() {
    for (args, row, column) in [
        (plan(json!({})), "effect", "power"),
        (plan(json!({ "mode": "achieved", "n1": 40, "n2": 60 })), "", "effect"),
        (plan(json!({ "mode": "sensitivity", "n1": 40, "n2": 60 })), "", "power"),
        (plan(json!({ "mode": "criterion", "n1": 40, "n2": 60, "beta_alpha": 1 })), "", "effect"),
        (plan(json!({ "mode": "precision", "width": 0.5, "confidence": 0.95 })), "width", "confidence"),
        (json!({ "test": "one_proportion", "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.75, "baseline": 0.5, "effect": 0.8 }), "effect", "power"),
    ] {
        let t = ask("table", args.clone());
        let single = ask("analyze", args.clone());
        let read = |a: &Value| match t["cells_are"].as_str().unwrap() { "total_n" => a["total"].clone(), name => a[name].clone() };
        let (at_row, at_column) = (t["row"].as_u64().unwrap() as usize, t["column"].as_u64().unwrap() as usize);
        assert_eq!(t["cells"][at_row][at_column].as_f64(), read(&single).as_f64(), "{args}");
        assert_eq!(t["columns"][at_column], args[column]);
        if row.is_empty() {
            assert_eq!(t["rows"][at_row], single["total"].as_f64().unwrap());
        } else {
            assert_eq!(t["rows"][at_row], args[row]);
            // Another cell, asked for on its own.
            let mut other = args.clone();
            (other[row], other[column]) = (t["rows"][3].clone(), t["columns"][0].clone());
            assert_eq!(t["cells"][3][0].as_f64(), read(&ask("analyze", other)).as_f64());
        }
    }
}

#[test]
fn a_batch_answers_each_plan() {
    let got = ask("batch", json!([plan(json!({})), plan(json!({ "effect": 0 })), plan(json!({ "effect": 0.8 }))]));
    assert_eq!(got[0]["ok"]["total"], 128);
    assert_eq!(got[1]["errors"][0]["field"], "effect");
    assert_eq!(got[2]["ok"]["total"], 52);
    assert!(got[0]["ok"].get("curve").is_none());
}

#[test]
fn sample_size_by_effect() {
    for args in [plan(json!({ "curve": "effect" })), json!({ "test": "fisher", "mode": "a_priori", "tails": 2, "alpha": 0.05, "power": 0.8, "baseline": 0.5, "effect": 0.3, "ratio": 1, "curve": "effect" })] {
        let a = ask("analyze", args.clone());
        let curve = &a["curve"];
        assert_eq!((&curve["x"], &curve["y"]), (&json!("effect"), &json!("total_n")));
        let points = curve["points"].as_array().unwrap();
        assert!(points.len() > 10 && points.contains(&curve["answer"]), "{args}");
        let mut other = args.clone();
        other["effect"] = points[2][0].clone();
        assert_eq!(points[2][1], ask("analyze", other)["total"].as_f64().unwrap());
    }
}

/// The R code offered for a plan gives the app's own answer when R runs it (tools/r/rcode.R runs it and keeps R's
/// answers). If the code changes, that script has to be run again.
#[test]
fn r_code_gives_the_same_answers() {
    let fixture: Value = serde_json::from_str(include_str!("fixtures/rcode.json")).unwrap();
    let mut wrong = Vec::new();
    for case in fixture["cases"].as_array().unwrap() {
        // The second line names the version, which may move on.
        let body = |code: &str| code.lines().enumerate().filter(|(i, _)| *i != 1).map(|(_, l)| format!("{l}\n")).collect::<String>();
        let now = ask("r_code", case["plan"].clone());
        assert_eq!(body(now.as_str().unwrap()), body(case["code"].as_str().unwrap()), "run tools/r/rcode.R again");
        let app = ask("analyze", case["plan"].clone());
        for (name, r) in case["answer"].as_object().unwrap() {
            let mine = if name == "recruit" { app["recruit"]["total"].as_f64() } else { app[name].as_f64() };
            let off = (mine.unwrap_or(f64::NAN) - r.as_f64().unwrap()).abs();
            if !(if name.starts_with('n') || name == "recruit" { off == 0.0 } else { off < 5e-7 }) {
                wrong.push(format!("{} {name}: {mine:?}, R gives {r}", case["plan"]));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The worked examples in the help pages give the answers they claim.
#[test]
fn help_examples_are_right() {
    let help: BTreeMap<String, Value> = serde_json::from_str(include_str!("../../../app/ui/src/help/tests.json")).unwrap();
    assert_eq!(help.len(), 18);
    let mut wrong = Vec::new();
    for (test, page) in help {
        let example = &page["example"];
        let mut plan = json!({ "test": test, "mode": example["mode"], "tails": 2, "alpha": 0.05, "power": 0.8, "ratio": 1, "levels_c": 1 });
        for (field, typed) in example["typed"].as_object().unwrap() {
            let typed = typed.as_str().unwrap();
            plan[field] = typed.parse::<f64>().map_or(json!(typed), |v| json!(v));
        }
        let answer = ask("analyze", plan);
        for (name, want) in example["expect"].as_object().unwrap() {
            let (got, want) = (answer[name].as_f64().unwrap(), want.as_f64().unwrap());
            if (got - want).abs() > if name == "effect" { 5e-5 } else { 0.0 } {
                wrong.push(format!("{test} {name}: {got}, the help says {want}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
