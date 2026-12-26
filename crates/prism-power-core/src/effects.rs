//! Effect size tools: working an effect out from what a study reports, converting between measures, and shrinking a
//! published effect to a more cautious one.

use std::collections::BTreeMap;

use prismqda_stats::dist::{ln_gamma, norm_quantile};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::correlation::delta_interval;
use crate::distributions::{noncentral_chisq, noncentral_f};
use crate::error::FieldError;
use crate::proportions::{lambda_interval, wilson};
use crate::request::{number, Reader, Request};

/// One use of a tool. The plan is there for the shrinking tools, which need to know what no effect means in its test.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    tool: String,
    #[serde(default)]
    values: BTreeMap<String, Number>,
    #[serde(default)]
    lists: BTreeMap<String, Vec<Number>>,
    plan: Option<Request>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(transparent)]
struct Number(#[serde(deserialize_with = "number")] Option<f64>);

/// What a tool found: values for the plan's boxes, and the same effect in other measures.
#[derive(Debug, Default)]
struct Found {
    fill: Vec<(&'static str, f64)>,
    also: Vec<(&'static str, f64)>,
}

struct Inputs<'a> {
    ask: &'a Ask,
    read: Reader,
}

impl Inputs<'_> {
    fn get(&mut self, name: &'static str, ok: impl Fn(f64) -> bool, message: &str) -> f64 {
        let value = self.ask.values.get(name).and_then(|n| n.0);
        self.read.number(name, value, ok, message)
    }
    fn any(&mut self, name: &'static str) -> f64 {
        self.get(name, |v| v.abs() < 1e9, "Enter a number.")
    }
    fn positive(&mut self, name: &'static str) -> f64 {
        self.get(name, |v| v > 0.0 && v < 1e9, "Enter a number above 0.")
    }
    fn whole(&mut self, name: &'static str, least: u64) -> f64 {
        self.get(name, |v| v.fract() == 0.0 && v >= least as f64 && v <= 1e7, &format!("Enter a whole number, {least} or more."))
    }
    fn correlation(&mut self, name: &'static str) -> f64 {
        self.get(name, |v| v.abs() < 1.0, "Enter a correlation between -1 and 1.")
    }
    /// A share of variance.
    fn share(&mut self, name: &'static str) -> f64 {
        self.get(name, |v| (0.0..1.0).contains(&v), "Enter a value from 0 to below 1.")
    }
    fn proportion(&mut self, name: &'static str) -> f64 {
        self.get(name, |v| v > 0.0 && v < 1.0, "Enter a proportion between 0 and 1.")
    }
    fn confidence(&mut self) -> f64 {
        self.get("confidence", |v| (0.5..=0.9999).contains(&v), "Enter a confidence level from .50 to .9999, such as .60.")
    }
    fn list(&mut self, name: &'static str, ok: impl Fn(f64) -> bool, message: &str) -> Vec<f64> {
        let all: Vec<f64> = self.ask.lists.get(name).map(|l| l.iter().map(|n| n.0.unwrap_or(f64::NAN)).collect()).unwrap_or_default();
        if !(2..=100).contains(&all.len()) || !all.iter().all(|v| ok(*v) && v.is_finite()) {
            self.read.0.push(FieldError::new(name, message));
        }
        all
    }
    fn wrong(&mut self, name: &'static str, message: &str) {
        self.read.0.push(FieldError::new(name, message));
    }
}

/// Hedges's correction, which takes the small-sample excess out of d.
fn hedges(df: f64) -> f64 {
    (ln_gamma(df / 2.0) - ln_gamma((df - 1.0) / 2.0) - 0.5 * (df / 2.0).ln()).exp()
}

/// The other names for a difference between two groups; `n` is both group sizes, where they are known.
fn same_as_d(d: f64, n: Option<(f64, f64)>) -> Vec<(&'static str, f64)> {
    let mut out = Vec::new();
    // The groups' shares, for the correlation with group membership: a = (n₁ + n₂)² / (n₁n₂), or 4 for equal groups.
    let a = n.map_or(4.0, |(n1, n2)| (n1 + n2) * (n1 + n2) / (n1 * n2));
    if let Some((n1, n2)) = n.filter(|(a, b)| a + b > 3.0) {
        out.push(("g", d * hedges(n1 + n2 - 2.0)));
    }
    let r = d / (d * d + a).sqrt();
    out.extend([("r", r), ("eta2", r * r), ("f", d.abs() / a.sqrt()), ("odds_ratio", (d * std::f64::consts::PI / 3f64.sqrt()).exp())]);
    out
}

fn same_as_r(r: f64) -> Vec<(&'static str, f64)> {
    vec![("r2", r * r), ("z", r.atanh()), ("d", 2.0 * r / (1.0 - r * r).sqrt())]
}

fn same_as_f(f: f64) -> Vec<(&'static str, f64)> {
    vec![("eta2", f * f / (1.0 + f * f)), ("f2", f * f)]
}

fn two_proportions(first: f64, second: f64) -> Found {
    let h = 2.0 * second.sqrt().asin() - 2.0 * first.sqrt().asin();
    let odds = second / (1.0 - second) / (first / (1.0 - first));
    Found { fill: vec![("baseline", first), ("effect", second)], also: vec![("difference", second - first), ("odds_ratio", odds), ("risk_ratio", second / first), ("h", h)] }
}

/// The end of an interval nearest to no effect, or a refusal when the interval reaches it.
fn cautious(end: f64, sign: f64, read: &mut Reader) -> f64 {
    if end > 0.0 || end.is_nan() {
        return sign * end;
    }
    read.0.push(FieldError::new("", "The interval reaches no effect, so that study can't support a cautious value. Plan for the smallest effect that would matter instead."));
    f64::NAN
}

pub fn run(ask: &Ask) -> Result<Value, Vec<FieldError>> {
    let mut i = Inputs { ask, read: Reader(Vec::new()) };
    let found = found(ask, &mut i);
    i.read.done()?;
    let bad = |v: &f64| !v.is_finite();
    if found.fill.iter().any(|(_, v)| bad(v)) {
        return Err(vec![FieldError::new("", "These numbers don't give an effect size. Check them against the study.")]);
    }
    let map = |list: Vec<(&'static str, f64)>| json!(list);
    let also = found.also.into_iter().filter(|(_, v)| !bad(v)).collect();
    Ok(json!({ "fill": map(found.fill), "also": map(also) }))
}

fn found(ask: &Ask, i: &mut Inputs) -> Found {
    let effect = |v: f64, also: Vec<(&'static str, f64)>| Found { fill: vec![("effect", v)], also };
    const WHOLE_R2: &str = "Enter the full model's R², above the increase and below 1.";
    match ask.tool.as_str() {
        // ---------------------------------------------------------------- d
        "d_from_means" => {
            let (m1, sd1, n1) = (i.any("m1"), i.positive("sd1"), i.whole("n1", 2));
            let (m2, sd2, n2) = (i.any("m2"), i.positive("sd2"), i.whole("n2", 2));
            let pooled = (((n1 - 1.0) * sd1 * sd1 + (n2 - 1.0) * sd2 * sd2) / (n1 + n2 - 2.0)).sqrt();
            let d = (m2 - m1) / pooled;
            effect(d, same_as_d(d, Some((n1, n2))))
        }
        "welch_from_means" => {
            let (m1, sd1, m2, sd2) = (i.any("m1"), i.positive("sd1"), i.any("m2"), i.positive("sd2"));
            Found { fill: vec![("sd_ratio", sd2 / sd1), ("effect", (m2 - m1) / ((sd1 * sd1 + sd2 * sd2) / 2.0).sqrt())], also: Vec::new() }
        }
        "d_from_t" => {
            let (t, n1, n2) = (i.any("t"), i.whole("n1", 2), i.whole("n2", 2));
            let d = t * (1.0 / n1 + 1.0 / n2).sqrt();
            effect(d, same_as_d(d, Some((n1, n2))))
        }
        "d_from_g" => {
            let (g, n1, n2) = (i.any("g"), i.whole("n1", 2), i.whole("n2", 2));
            let d = g / hedges(n1 + n2 - 2.0);
            effect(d, same_as_d(d, Some((n1, n2))))
        }
        "d_from_r" => {
            let r = i.correlation("r");
            let d = 2.0 * r / (1.0 - r * r).sqrt();
            effect(d, same_as_d(d, None))
        }
        "d_from_eta2" => {
            let e = i.share("eta2");
            let d = 2.0 * (e / (1.0 - e)).sqrt();
            effect(d, same_as_d(d, None))
        }
        "d_from_or" => {
            let d = i.positive("odds_ratio").ln() * 3f64.sqrt() / std::f64::consts::PI;
            effect(d, same_as_d(d, None))
        }
        "dz_from_means" => {
            let (m1, sd1, m2, sd2, r) = (i.any("m1"), i.positive("sd1"), i.any("m2"), i.positive("sd2"), i.correlation("r"));
            effect((m2 - m1) / (sd1 * sd1 + sd2 * sd2 - 2.0 * r * sd1 * sd2).sqrt(), Vec::new())
        }
        "dz_from_differences" => {
            let (m, sd) = (i.any("mean"), i.positive("sd"));
            effect(m / sd, Vec::new())
        }
        "dz_from_t" => {
            let (t, n) = (i.any("t"), i.whole("n", 2));
            effect(t / n.sqrt(), Vec::new())
        }
        "d_from_mean" => {
            let (m, sd, to) = (i.any("mean"), i.positive("sd"), i.any("compared"));
            effect((m - to) / sd, Vec::new())
        }
        // ---------------------------------------------------------------- r
        "r_from_r2" => {
            let r = i.share("r2").sqrt();
            effect(r, same_as_r(r))
        }
        "r_from_t" => {
            let (t, df) = (i.any("t"), i.whole("df", 1));
            let r = t / (t * t + df).sqrt();
            effect(r, same_as_r(r))
        }
        "r_from_d" => {
            let d = i.any("d");
            let r = d / (d * d + 4.0).sqrt();
            effect(r, same_as_r(r))
        }
        // ---------------------------------------------------------------- w
        "w_from_chisq" => {
            let (x, n) = (i.positive("chisq"), i.whole("n", 2));
            effect((x / n).sqrt(), Vec::new())
        }
        "w_from_v" => {
            let (v, rows, columns) = (i.get("v", |v| v > 0.0 && v <= 1.0, "Enter a value above 0 and no more than 1."), i.whole("rows", 2), i.whole("columns", 2));
            Found { fill: vec![("rows", rows), ("columns", columns), ("effect", v * (if rows < columns { rows } else { columns } - 1.0).sqrt())], also: Vec::new() }
        }
        "w_from_proportions" => {
            let expected = i.list("expected", |v| v > 0.0, "Enter 2 to 100 numbers above 0, separated by spaces.");
            let planned = i.list("planned", |v| v >= 0.0, "Enter 2 to 100 numbers, 0 or more, separated by spaces.");
            if i.read.0.is_empty() && planned.len() != expected.len() {
                i.wrong("planned", &format!("Enter {} numbers, one for each category.", expected.len()));
            }
            // Percentages, counts and proportions all work: each list is divided by its own total.
            let (p, q): (f64, f64) = (planned.iter().sum(), expected.iter().sum());
            let w2: f64 = planned.iter().zip(&expected).map(|(a, b)| (a / p - b / q).powi(2) / (b / q)).sum();
            Found { fill: vec![("groups", planned.len() as f64), ("effect", w2.sqrt())], also: Vec::new() }
        }
        // ---------------------------------------------------------------- f
        "f_from_eta2" => {
            let e = i.share("eta2");
            let f = (e / (1.0 - e)).sqrt();
            effect(f, same_as_f(f))
        }
        "f_from_f" => {
            let (x, df1, df2) = (i.positive("f_value"), i.whole("df1", 1), i.whole("df2", 1));
            let f = (x * df1 / df2).sqrt();
            effect(f, same_as_f(f))
        }
        "f_from_means" => {
            let means = i.list("means", |v| v.abs() < 1e9, "Enter 2 to 100 means, separated by spaces.");
            let sd = i.positive("sd");
            let k = means.len() as f64;
            let middle = means.iter().sum::<f64>() / k;
            let f = (means.iter().map(|m| (m - middle).powi(2)).sum::<f64>() / k).sqrt() / sd;
            Found { fill: vec![("groups", k), ("effect", f)], also: same_as_f(f) }
        }
        "f_from_d" => {
            let f = i.any("d").abs() / 2.0;
            effect(f, same_as_f(f))
        }
        // ---------------------------------------------------------------- R²
        "r2_from_r" => {
            let r = i.correlation("r");
            effect(r * r, vec![("f2", r * r / (1.0 - r * r))])
        }
        "r2_from_f2" => {
            let f2 = i.positive("f2");
            effect(f2 / (1.0 + f2), Vec::new())
        }
        "r2_from_f" => {
            let (x, df1, df2) = (i.positive("f_value"), i.whole("df1", 1), i.whole("df2", 1));
            let f2 = x * df1 / df2;
            effect(f2 / (1.0 + f2), vec![("f2", f2)])
        }
        // An increase in R² and the R² of the other predictors, from the full model's R² and f² = increase / (1 − full).
        "increase_from_r2s" => {
            let (full, others) = (i.share("full"), i.share("others"));
            if full <= others {
                i.wrong("full", "The full model's R² must be larger than the R² of the other predictors.");
            }
            Found { fill: vec![("baseline", others), ("effect", full - others)], also: vec![("f2", (full - others) / (1.0 - full)), ("partial_r2", (full - others) / (1.0 - others))] }
        }
        "increase_from_f2" | "increase_from_f" | "increase_from_t" => {
            let f2 = match ask.tool.as_str() {
                "increase_from_f2" => i.positive("f2"),
                "increase_from_f" => i.positive("f_value") * i.whole("df1", 1) / i.whole("df2", 1),
                _ => i.any("t").powi(2) / i.whole("df", 1),
            };
            let full = i.share("full");
            let added = f2 * (1.0 - full);
            if added > full {
                i.wrong("full", WHOLE_R2);
            }
            Found { fill: vec![("baseline", full - added), ("effect", added)], also: vec![("f2", f2), ("partial_r2", f2 / (1.0 + f2))] }
        }
        // ---------------------------------------------------------------- proportions
        "p_from_or" => {
            let (p, ratio) = (i.proportion("baseline"), i.positive("odds_ratio"));
            let odds = ratio * p / (1.0 - p);
            two_proportions(p, odds / (1.0 + odds))
        }
        "p_from_rr" => {
            let (p, ratio) = (i.proportion("baseline"), i.positive("risk_ratio"));
            if p * ratio >= 1.0 {
                i.wrong("risk_ratio", "With that group 1 proportion, this ratio would put group 2 at 1 or more.");
            }
            two_proportions(p, p * ratio)
        }
        "p_from_h" => {
            let (p, h) = (i.proportion("baseline"), i.any("h"));
            let angle = p.sqrt().asin() + h / 2.0;
            if !(angle > 0.0 && angle < std::f64::consts::FRAC_PI_2) {
                i.wrong("h", "With that group 1 proportion, this h would put group 2 outside 0 to 1.");
            }
            two_proportions(p, angle.sin().powi(2))
        }
        "pairs_from_cells" => {
            let (one, other) = (i.proportion("one_way"), i.proportion("other_way"));
            if one + other > 1.0 {
                i.wrong("other_way", "The two proportions can't add to more than 1.");
            }
            Found { fill: vec![("discordant", one + other), ("effect", one / (one + other))], also: vec![("difference", one - other), ("odds_ratio", one / other)] }
        }
        "pairs_from_or" => {
            let ratio = i.positive("odds_ratio");
            effect(ratio / (1.0 + ratio), Vec::new())
        }
        // ---------------------------------------------------------------- a cautious version of a published effect
        "shrink" => {
            let published = i.any("published");
            let less = i.get("shrink", |v| (0.0..1.0).contains(&v), "Enter a proportion from 0 to below 1, such as .25 for a quarter smaller.");
            let null = ask.plan.as_ref().map_or(0.0, |p| {
                // Only what no effect means is wanted here; the plan's own boxes are checked where they are.
                let mut read = Reader(Vec::new());
                crate::solve::no_effect(p, &mut read)
            });
            if null.is_nan() {
                i.wrong("", "First enter the value the effect is compared with.");
            }
            effect(null + (published - null) * (1.0 - less), Vec::new())
        }
        "lower_d" => {
            let (d, n1, n2, level) = (i.any("published"), i.whole("n1", 2), i.whole("n2", 2), i.confidence());
            if !i.read.0.is_empty() {
                return Found::default();
            }
            let per = (1.0 / n1 + 1.0 / n2).sqrt();
            let low = delta_interval(d.abs() / per, n1 + n2 - 2.0, level).0;
            effect(cautious(low * per, d.signum(), &mut i.read), Vec::new())
        }
        "lower_dz" => {
            let (d, n, level) = (i.any("published"), i.whole("n", 2), i.confidence());
            if !i.read.0.is_empty() {
                return Found::default();
            }
            let low = delta_interval(d.abs() * n.sqrt(), n - 1.0, level).0;
            effect(cautious(low / n.sqrt(), d.signum(), &mut i.read), Vec::new())
        }
        "lower_r" => {
            let (r, n, level) = (i.correlation("published"), i.whole("n", 4), i.confidence());
            let z = -norm_quantile((1.0 - level) / 2.0);
            effect(cautious((r.abs().atanh() - z / (n - 3.0).sqrt()).tanh(), r.signum(), &mut i.read), Vec::new())
        }
        "lower_w" => {
            let (w, n, df, level) = (i.positive("published"), i.whole("n", 2), i.whole("df", 1), i.confidence());
            if !i.read.0.is_empty() {
                return Found::default();
            }
            let x = w * w * n;
            let low = lambda_interval(x, level, |lambda| noncentral_chisq(x, df, lambda)).0;
            effect(cautious((low / n).sqrt(), 1.0, &mut i.read), Vec::new())
        }
        "lower_f" => {
            let (f, n, df1, df2, level) = (i.positive("published"), i.whole("n", 4), i.whole("df1", 1), i.whole("df2", 1), i.confidence());
            if !i.read.0.is_empty() {
                return Found::default();
            }
            let low = lower_lambda(f * f, n, df1, df2, level);
            effect(cautious((low / n).sqrt(), 1.0, &mut i.read), Vec::new())
        }
        "lower_r2" => {
            let (r2, n, k, level) = (i.share("published"), i.whole("n", 4), i.whole("predictors", 1), i.confidence());
            if i.read.0.is_empty() && n < k + 2.0 {
                i.wrong("n", "The sample must be at least 2 larger than the number of predictors.");
            }
            if !i.read.0.is_empty() {
                return Found::default();
            }
            let low = lower_lambda(r2 / (1.0 - r2), n, k, n - k - 1.0, level);
            effect(cautious(low / (low + n), 1.0, &mut i.read), Vec::new())
        }
        "lower_p" => {
            let (p, to, n, level) = (i.proportion("published"), i.proportion("baseline"), i.whole("n", 2), i.confidence());
            let (lo, hi) = wilson(p, n, -norm_quantile((1.0 - level) / 2.0));
            let (end, sign) = if p >= to { (lo - to, 1.0) } else { (to - hi, -1.0) };
            Found { fill: vec![("baseline", to), ("effect", to + cautious(end, sign, &mut i.read))], also: Vec::new() }
        }
        other => {
            i.wrong("", &format!("There is no tool {other}."));
            Found::default()
        }
    }
}

/// The lower noncentrality for a sample that showed f², whose F is f² df₂ / df₁.
fn lower_lambda(f2: f64, n: f64, df1: f64, df2: f64, level: f64) -> f64 {
    let x = f2 * df2 / df1;
    lambda_interval(f2 * n, level, |lambda| noncentral_f(x, df1, df2, lambda)).0
}
