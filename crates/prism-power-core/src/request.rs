//! What was entered, and the reading of it. Every problem is collected, rather than stopping at the first.

use serde::{Deserialize, Deserializer, Serialize};

use crate::error::FieldError;

/// The largest group, or sample, that is accepted or searched for.
pub const MAX_N: u64 = 10_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Test {
    TOneSample,
    TPaired,
    TIndependent,
    TWelch,
    Pearson,
    PointBiserial,
    TwoCorrelations,
    OneProportion,
    TwoProportions,
    Mcnemar,
    Fisher,
    ChisqFit,
    ChisqIndependence,
    AnovaOneway,
    AnovaFactorial,
    RegressionR2,
    RegressionIncrease,
    RegressionCoefficient,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// The sample size for a chosen effect, α and power.
    APriori,
    /// The smallest effect a sample detects with a chosen α and power.
    Sensitivity,
    /// The power of a sample for a chosen effect and α.
    Achieved,
    /// The α at which β is a chosen multiple of α, for a sample and effect.
    Criterion,
    /// The sample size for a confidence interval of a chosen width.
    Precision,
}

/// Each test and mode reads the inputs it needs and ignores the others.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub test: Test,
    pub mode: Mode,
    /// 1 or 2.
    pub tails: Option<u8>,
    #[serde(default, deserialize_with = "number")]
    pub alpha: Option<f64>,
    #[serde(default, deserialize_with = "number")]
    pub power: Option<f64>,
    /// The effect, on the test's own scale: d, r, a proportion, w, f or R².
    #[serde(default, deserialize_with = "number")]
    pub effect: Option<f64>,
    /// What the effect is compared with, or added to: the null or first proportion, the first correlation, or the R² of
    /// the other predictors.
    #[serde(default, deserialize_with = "number")]
    pub baseline: Option<f64>,
    /// Participants, pairs, or participants in each group or cell.
    #[serde(default, deserialize_with = "number")]
    pub n: Option<f64>,
    #[serde(default, deserialize_with = "number")]
    pub n1: Option<f64>,
    #[serde(default, deserialize_with = "number")]
    pub n2: Option<f64>,
    /// n₂ / n₁, where the sample size is the answer.
    #[serde(default, deserialize_with = "number")]
    pub ratio: Option<f64>,
    /// β / α, for the criterion mode.
    #[serde(default, deserialize_with = "number")]
    pub beta_alpha: Option<f64>,
    /// Precision: the full width of the interval.
    #[serde(default, deserialize_with = "number")]
    pub width: Option<f64>,
    /// Precision: the confidence level, such as .95.
    #[serde(default, deserialize_with = "number")]
    pub confidence: Option<f64>,
    /// Welch: the second group's standard deviation over the first's.
    #[serde(default, deserialize_with = "number")]
    pub sd_ratio: Option<f64>,
    /// McNemar: the share of pairs whose two answers differ.
    #[serde(default, deserialize_with = "number")]
    pub discordant: Option<f64>,
    /// Goodness of fit: categories. One-way ANOVA: groups.
    #[serde(default, deserialize_with = "number")]
    pub groups: Option<f64>,
    #[serde(default, deserialize_with = "number")]
    pub rows: Option<f64>,
    #[serde(default, deserialize_with = "number")]
    pub columns: Option<f64>,
    /// Factorial ANOVA: the levels of up to three factors (1 where there is no third factor).
    #[serde(default, deserialize_with = "number")]
    pub levels_a: Option<f64>,
    #[serde(default, deserialize_with = "number")]
    pub levels_b: Option<f64>,
    #[serde(default, deserialize_with = "number")]
    pub levels_c: Option<f64>,
    /// Factorial ANOVA: the effect of interest, such as "a" or "ab".
    pub term: Option<String>,
    /// Regression: all predictors in the model.
    #[serde(default, deserialize_with = "number")]
    pub predictors: Option<f64>,
    /// R² increase: the predictors being tested.
    #[serde(default, deserialize_with = "number")]
    pub tested: Option<f64>,
    /// How α is shared among several tests; without it there is one test.
    pub adjustment: Option<Adjustment>,
    /// How many tests share α.
    #[serde(default, deserialize_with = "number")]
    pub comparisons: Option<f64>,
    /// The share of participants expected to drop out, where the sample size is the answer.
    #[serde(default, deserialize_with = "number")]
    pub dropout: Option<f64>,
    /// Sample size: whether the curve shows power by size, or size by effect.
    #[serde(default)]
    pub curve: CurveOf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Adjustment {
    None,
    Bonferroni,
    Sidak,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CurveOf {
    #[default]
    Size,
    Effect,
}

/// Reads a number. Text that isn't a number arrives as text, and becomes NaN so that the check on that input names it;
/// treating it as missing would quietly use a default.
pub fn number<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Typed {
        Number(f64),
        Text(#[allow(dead_code)] String),
    }
    Ok(Option::<Typed>::deserialize(d)?.map(|v| match v {
        Typed::Number(x) => x,
        Typed::Text(_) => f64::NAN,
    }))
}

pub struct Reader(pub Vec<FieldError>);

impl Reader {
    pub fn number(&mut self, field: &'static str, value: Option<f64>, ok: impl Fn(f64) -> bool, message: &str) -> f64 {
        match value {
            Some(v) if v.is_finite() && ok(v) => v,
            _ => {
                self.0.push(FieldError::new(field, message));
                f64::NAN
            }
        }
    }

    /// A whole number. A problem is recorded and gives `lo`, which is never used.
    pub fn whole(&mut self, field: &'static str, value: Option<f64>, lo: u64, hi: u64, message: &str) -> u64 {
        let v = self.number(field, value, |v| v.fract() == 0.0 && (lo as f64..=hi as f64).contains(&v), message);
        if v.is_nan() { lo } else { v as u64 }
    }

    /// The α for one test: the one entered, or its share when several tests are planned.
    pub fn alpha(&mut self, r: &Request) -> f64 {
        let alpha = self.number("alpha", r.alpha, |v| (1e-10..=0.5).contains(&v), "Enter an alpha above 0 and no more than .50, such as .05.");
        let (Some(how), true) = (r.adjustment, r.adjustment != Some(Adjustment::None)) else { return alpha };
        let m = self.whole("comparisons", r.comparisons, 1, 1000, "Enter a whole number of tests, from 1 to 1,000.") as f64;
        match how {
            Adjustment::Sidak => -((-alpha).ln_1p() / m).exp_m1(),
            _ => alpha / m,
        }
    }

    pub fn dropout(&mut self, r: &Request) -> f64 {
        self.number("dropout", r.dropout.or(Some(0.0)), |v| (0.0..=0.9).contains(&v), "Enter a proportion from 0 to .90, such as .15 for 15%.")
    }

    pub fn tails(&mut self, r: &Request) -> u8 {
        match r.tails {
            Some(t @ (1 | 2)) => t,
            _ => {
                self.0.push(FieldError::new("tails", "Choose a one-sided or two-sided test."));
                2
            }
        }
    }

    pub fn power(&mut self, r: &Request, alpha: f64) -> f64 {
        let p = self.number("power", r.power, |v| v > 0.0 && v <= 0.9999, "Enter a power above alpha and no more than .9999, such as .80.");
        if p <= alpha {
            self.0.push(FieldError::new("power", "Power must be larger than alpha: a test reaches alpha even when there is no effect."));
        }
        p
    }

    pub fn done(&mut self) -> Result<(), Vec<FieldError>> {
        if self.0.is_empty() { Ok(()) } else { Err(std::mem::take(&mut self.0)) }
    }
}
