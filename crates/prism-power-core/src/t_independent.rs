//! Planning for the independent-samples t test (Student's, equal variances assumed).
//!
//! With group sizes n₁ and n₂ and a standardized mean difference d, the test statistic follows a noncentral t with
//! df = n₁ + n₂ − 2 and noncentrality d √(n₁n₂/(n₁ + n₂)). Every answer except precision comes from that distribution.
//! A one-sided test puts all of α in the predicted direction, so the sign of d is not used.

use prismqda_stats::dist::t_quantile;
use serde::{Deserialize, Serialize};

use crate::error::FieldError;
use crate::noncentral_t as nct;

/// The largest group the search will consider, and the largest accepted as an input.
pub const MAX_GROUP: u64 = 10_000_000;
const MAX_D: f64 = 10.0;
const CURVE_POINTS: usize = 61;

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

/// What was entered. Each mode reads the inputs it needs and ignores the others.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub mode: Mode,
    /// 1 or 2.
    pub tails: Option<u8>,
    pub alpha: Option<f64>,
    pub power: Option<f64>,
    /// The standardized mean difference, Cohen's d.
    pub d: Option<f64>,
    pub n1: Option<f64>,
    pub n2: Option<f64>,
    /// n₂ / n₁, where the sample size is the answer.
    pub ratio: Option<f64>,
    /// β / α, for the criterion mode.
    pub beta_alpha: Option<f64>,
    /// Precision: the full width of the interval for the mean difference, in standard deviations.
    pub width: Option<f64>,
    /// Precision: the confidence level, such as .95.
    pub confidence: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Answer {
    pub mode: Mode,
    pub n1: u64,
    pub n2: u64,
    pub total: u64,
    pub df: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub d: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpha: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beta: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noncentrality: Option<f64>,
    pub critical_t: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    pub curve: Curve,
}

/// A line for the plot, with the answer marked on it.
#[derive(Debug, Clone, Serialize)]
pub struct Curve {
    pub x: Axis,
    pub y: Axis,
    pub points: Vec<(f64, f64)>,
    pub answer: (f64, f64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Axis {
    TotalN,
    Effect,
    Power,
    Alpha,
    Beta,
    Width,
}

/// The two groups' sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Groups(u64, u64);

impl Groups {
    /// The second group is `ratio` times the first, rounded up. The small allowance keeps 20 × 1.1 at 22.
    fn from_ratio(n1: u64, ratio: f64) -> Self {
        let n2 = n1 as f64 * ratio;
        Groups(n1, ((n2 * (1.0 - 1e-12)).ceil() as u64).max(2))
    }
    fn total(self) -> u64 {
        self.0 + self.1
    }
    fn df(self) -> f64 {
        (self.total() - 2) as f64
    }
    /// √(n₁n₂/(n₁ + n₂)): what d is multiplied by to give the noncentrality.
    fn scale(self) -> f64 {
        let (a, b) = (self.0 as f64, self.1 as f64);
        (a * b / (a + b)).sqrt()
    }
}

fn critical(alpha: f64, tails: u8, df: f64) -> f64 {
    // The quantile of the small tail, so a tiny α keeps its digits.
    -t_quantile(alpha / tails as f64, df)
}

fn power_of(g: Groups, d: f64, alpha: f64, tails: u8) -> f64 {
    let (crit, delta) = (critical(alpha, tails, g.df()), d * g.scale());
    let far_side = if tails == 2 { nct::cdf(-crit, g.df(), delta) } else { 0.0 };
    // clamp, not min: min would turn a failed calculation (NaN) into a power of 1.
    (nct::sf(crit, g.df(), delta) + far_side).clamp(0.0, 1.0)
}

/// β, from its own tail.
fn beta_of(g: Groups, d: f64, alpha: f64, tails: u8) -> f64 {
    let (crit, delta) = (critical(alpha, tails, g.df()), d * g.scale());
    let far_side = if tails == 2 { nct::cdf(-crit, g.df(), delta) } else { 0.0 };
    (nct::cdf(crit, g.df(), delta) - far_side).clamp(0.0, 1.0)
}

fn width_of(g: Groups, confidence: f64) -> f64 {
    2.0 * critical(1.0 - confidence, 2, g.df()) / g.scale()
}

/// The smallest first group for which `enough` holds, given that it stays true as the groups grow.
fn smallest(ratio: f64, enough: impl Fn(Groups) -> bool) -> Option<Groups> {
    let at = |n: u64| Groups::from_ratio(n, ratio);
    let mut hi = 2;
    while !enough(at(hi)) {
        if hi >= MAX_GROUP {
            return None;
        }
        hi = (hi * 2).min(MAX_GROUP);
    }
    let mut lo = hi / 2; // too small, or below the smallest group allowed
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if enough(at(mid)) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    let g = at(hi);
    (g.1 <= MAX_GROUP).then_some(g)
}

/// The root of a function that rises from below zero to above it.
fn rising_root(mut lo: f64, mut hi: f64, f: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if mid <= lo || mid >= hi || hi - lo < 1e-13 * hi.abs() {
            break;
        }
        if f(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Reads inputs, collecting every problem rather than stopping at the first.
struct Reader(Vec<FieldError>);

impl Reader {
    fn number(&mut self, field: &'static str, value: Option<f64>, ok: impl Fn(f64) -> bool, message: &str) -> f64 {
        match value {
            Some(v) if v.is_finite() && ok(v) => v,
            _ => {
                self.0.push(FieldError::new(field, message));
                f64::NAN
            }
        }
    }
    fn alpha(&mut self, r: &Request) -> f64 {
        self.number("alpha", r.alpha, |v| (1e-10..=0.5).contains(&v), "Enter an alpha above 0 and no more than .50, such as .05.")
    }
    fn tails(&mut self, r: &Request) -> u8 {
        match r.tails {
            Some(t @ (1 | 2)) => t,
            _ => {
                self.0.push(FieldError::new("tails", "Choose a one-sided or two-sided test."));
                2
            }
        }
    }
    fn power(&mut self, r: &Request, alpha: f64) -> f64 {
        let p = self.number("power", r.power, |v| v > 0.0 && v <= 0.9999, "Enter a power above alpha and no more than .9999, such as .80.");
        if p <= alpha {
            self.0.push(FieldError::new("power", "Power must be larger than alpha: a test reaches alpha even when there is no effect."));
        }
        p
    }
    fn d(&mut self, r: &Request) -> f64 {
        self.number("d", r.d, |v| v != 0.0 && v.abs() <= MAX_D, "Enter an effect size d between 0 and 10, but not 0.").abs()
    }
    fn group(&mut self, field: &'static str, value: Option<f64>) -> u64 {
        let ok = |v: f64| v.fract() == 0.0 && (2.0..=MAX_GROUP as f64).contains(&v);
        // NaN, for a problem already recorded, becomes 0 and is never used.
        self.number(field, value, ok, "Enter a whole number of participants, 2 or more.") as u64
    }
    fn groups(&mut self, r: &Request) -> Groups {
        Groups(self.group("n1", r.n1), self.group("n2", r.n2))
    }
    fn ratio(&mut self, r: &Request) -> f64 {
        self.number("ratio", r.ratio, |v| (0.01..=100.0).contains(&v), "Enter a ratio from 0.01 to 100. Use 1 for equal groups.")
    }
    fn done(&mut self) -> Result<(), Vec<FieldError>> {
        if self.0.is_empty() { Ok(()) } else { Err(std::mem::take(&mut self.0)) }
    }
}

pub fn analyze(r: &Request) -> Result<Answer, Vec<FieldError>> {
    let mut read = Reader(Vec::new());
    let too_large = |field, what: &str| vec![FieldError::new(field, format!("This needs more than 10 million people in a group. Try {what}."))];
    match r.mode {
        Mode::APriori => {
            let (tails, alpha, d, ratio) = (read.tails(r), read.alpha(r), read.d(r), read.ratio(r));
            let power = read.power(r, alpha);
            read.done()?;
            let g = smallest(ratio, |g| power_of(g, d, alpha, tails) >= power).ok_or_else(|| too_large("d", "a larger effect size"))?;
            let shape = |n1| Groups::from_ratio(n1, ratio);
            Ok(tested(r.mode, g, d, alpha, tails, by_size(g, Axis::Power, shape, |g| power_of(g, d, alpha, tails))))
        }
        Mode::Achieved => {
            let (tails, alpha, d, g) = (read.tails(r), read.alpha(r), read.d(r), read.groups(r));
            read.done()?;
            let ratio = g.1 as f64 / g.0 as f64;
            let shape = |n1| if n1 == g.0 { g } else { Groups::from_ratio(n1, ratio) };
            Ok(tested(r.mode, g, d, alpha, tails, by_size(g, Axis::Power, shape, |g| power_of(g, d, alpha, tails))))
        }
        Mode::Sensitivity => {
            let (tails, alpha, g) = (read.tails(r), read.alpha(r), read.groups(r));
            let power = read.power(r, alpha);
            read.done()?;
            let reach = |d: f64| power_of(g, d, alpha, tails);
            // Tiny groups with a strict α can need an enormous d; say so instead of printing one.
            if reach(100.0) < power {
                return Err(vec![FieldError::new("n1", "These groups are too small to detect even an enormous effect. Try larger groups.")]);
            }
            let d = rising_root(0.0, 100.0, |d| reach(d) - power);
            let points = line(0.0, 2.0 * d, reach);
            let curve = Curve { x: Axis::Effect, y: Axis::Power, points, answer: (d, reach(d)) };
            Ok(tested(r.mode, g, d, alpha, tails, curve))
        }
        Mode::Criterion => {
            let (tails, d, g) = (read.tails(r), read.d(r), read.groups(r));
            let q = read.number("beta_alpha", r.beta_alpha, |v| (0.01..=100.0).contains(&v), "Enter a ratio from 0.01 to 100. Use 1 to treat both errors as equally serious.");
            read.done()?;
            // As α rises β falls, so ln α is searched for the point where they balance. Below 1e-15 nothing is left to
            // balance: both errors are negligible.
            let alpha = rising_root(1e-15f64.ln(), 0.0, |a| q * a.exp() - beta_of(g, d, a.exp(), tails)).exp();
            // β drops steeply near α = 0, so the points are squeezed toward it.
            let end = (2.0 * alpha).min(1.0);
            let beta = |a: f64| if a <= 0.0 { 1.0 } else if a >= 1.0 { 0.0 } else { beta_of(g, d, a, tails) };
            let points = line(0.0, 1.0, |x| x * x * end).into_iter().map(|(_, a)| (a, beta(a))).collect();
            let curve = Curve { x: Axis::Alpha, y: Axis::Beta, points, answer: (alpha, beta_of(g, d, alpha, tails)) };
            Ok(tested(r.mode, g, d, alpha, tails, curve))
        }
        Mode::Precision => {
            let ratio = read.ratio(r);
            let confidence = read.number("confidence", r.confidence, |v| (0.5..=0.9999).contains(&v), "Enter a confidence level from .50 to .9999, such as .95.");
            let width = read.number("width", r.width, |v| v > 0.0 && v <= MAX_D, "Enter a width above 0 and no more than 10 standard deviations.");
            read.done()?;
            let g = smallest(ratio, |g| width_of(g, confidence) <= width).ok_or_else(|| too_large("width", "a wider interval"))?;
            let curve = by_size(g, Axis::Width, |n1| Groups::from_ratio(n1, ratio), |g| width_of(g, confidence));
            Ok(Answer {
                mode: r.mode,
                n1: g.0,
                n2: g.1,
                total: g.total(),
                df: g.df(),
                d: None,
                alpha: None,
                power: None,
                beta: None,
                noncentrality: None,
                critical_t: critical(1.0 - confidence, 2, g.df()),
                width: Some(width_of(g, confidence)),
                curve,
            })
        }
    }
}

fn tested(mode: Mode, g: Groups, d: f64, alpha: f64, tails: u8, curve: Curve) -> Answer {
    Answer {
        mode,
        n1: g.0,
        n2: g.1,
        total: g.total(),
        df: g.df(),
        d: Some(d),
        alpha: Some(alpha),
        power: Some(power_of(g, d, alpha, tails)),
        beta: Some(beta_of(g, d, alpha, tails)),
        noncentrality: Some(d * g.scale()),
        critical_t: critical(alpha, tails, g.df()),
        width: None,
        curve,
    }
}

/// A curve over the total sample size, from the smallest groups to twice the answer's.
fn by_size(g: Groups, y: Axis, shape: impl Fn(u64) -> Groups, f: impl Fn(Groups) -> f64) -> Curve {
    // A very small first group makes an interval so wide that it would flatten the rest of the curve.
    let first = if y == Axis::Width { (g.0 / 4).max(2) } else { 2 };
    let last = (g.0 * 2).max(first + 8);
    let mut sizes: Vec<u64> = (0..CURVE_POINTS as u64).map(|i| first + (last - first) * i / (CURVE_POINTS as u64 - 1)).collect();
    sizes.push(g.0);
    sizes.sort_unstable();
    sizes.dedup();
    let points = sizes.into_iter().map(&shape).map(|g| (g.total() as f64, f(g))).collect();
    Curve { x: Axis::TotalN, y, points, answer: (g.total() as f64, f(g)) }
}

fn line(from: f64, to: f64, f: impl Fn(f64) -> f64) -> Vec<(f64, f64)> {
    (0..CURVE_POINTS).map(|i| from + (to - from) * i as f64 / (CURVE_POINTS - 1) as f64).map(|x| (x, f(x))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Power is a number, adds to 1 with β, and never falls as the groups grow, across a grid dense enough to meet the
    /// coincidences (such as d√(n/2) exactly 2) that a handful of reference cases can miss.
    #[test]
    fn power_is_sound_everywhere() {
        for d in [0.05, 0.1, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0] {
            for alpha in [0.0001, 0.01, 0.05, 0.5] {
                for tails in [1, 2] {
                    for ratio in [0.5, 1.0, 2.0] {
                        let mut before = 0.0;
                        for n1 in (2..130).chain([200, 1000, 20_000, MAX_GROUP / 2]) {
                            let g = Groups::from_ratio(n1, ratio);
                            let (power, beta) = (power_of(g, d, alpha, tails), beta_of(g, d, alpha, tails));
                            assert!((power + beta - 1.0).abs() < 1e-10, "{g:?} d {d} alpha {alpha} tails {tails}: {power} + {beta}");
                            assert!(power >= before - 1e-12, "{g:?} d {d} alpha {alpha} tails {tails}: {power} after {before}");
                            before = power;
                        }
                    }
                }
            }
        }
    }
}
