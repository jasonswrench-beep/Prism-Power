//! The five questions, answered the same way for every test. A test says how its groups are made up, what power a sample
//! has and how wide its interval is ([`Design`]); this module searches for the answer.

use serde::Serialize;

use crate::error::FieldError;
use crate::request::{CurveOf, Mode, Reader, Request, Test, MAX_N};
use crate::{correlation, linear, means, proportions};

const CURVE_POINTS: usize = 61;

/// A sample: one group, two groups, or several groups of the same size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub n1: u64,
    pub n2: Option<u64>,
    /// How many groups (or cells) of n₁ there are.
    pub cells: u64,
}

impl Size {
    pub fn total(self) -> u64 {
        (self.n1 + self.n2.unwrap_or(0)) * self.cells
    }
}

/// How the sample is made up, and so which boxes ask for it.
#[derive(Debug, Clone, Copy)]
pub enum Sizing {
    /// One group: participants or pairs, at least this many.
    One(u64),
    /// Two groups, each at least this many.
    Two(u64),
    /// This many equal groups, each of at least so many.
    Cells(u64, u64),
}

/// The power of a sample, with β from its own tail.
#[derive(Debug, Clone, Copy)]
pub struct Power {
    pub power: f64,
    pub beta: f64,
}

/// Where the effects of a test lie.
#[derive(Debug, Clone, Copy)]
pub struct Effects {
    /// No effect.
    pub null: f64,
    /// The largest effect there can be (or that is worth searching).
    pub top: f64,
    /// The smallest, for a test whose effects lie on both sides of the null on an uneven scale, as proportions do.
    pub bottom: Option<f64>,
    /// Whether a negative effect can be entered. (Where there is no `bottom`, its sign makes no difference.)
    pub signed: bool,
}

pub trait Design {
    fn sizing(&self) -> Sizing;
    /// Any limit below [`MAX_N`] that keeps an exact calculation quick.
    fn max_n(&self) -> u64 {
        MAX_N
    }
    fn effects(&self) -> Effects;
    fn power(&self, size: Size, effect: f64, alpha: f64) -> Power;
    /// The interval's full width when the sample comes out as expected for the planned effect.
    fn width(&self, size: Size, effect: f64, confidence: f64) -> f64;
    /// Whether the interval's width depends on the effect, so that precision has to ask for it.
    fn width_needs_effect(&self) -> bool {
        true
    }
    /// The widest interval there can be.
    fn widest(&self) -> f64;
    /// For a test that counts whole outcomes, whose power moves in small steps up and down as the sample grows: how far
    /// around a sample size to look for the steps.
    fn ripple(&self, _effect: f64) -> Option<u64> {
        None
    }
    /// Numbers for the details list.
    fn stats(&self, size: Size, effect: f64, alpha: f64) -> Vec<(&'static str, f64)>;
    /// Checks an entered effect and gives the message for a bad one.
    fn effect_message(&self) -> &'static str;
}

#[derive(Debug, Clone, Serialize)]
pub struct Answer {
    pub test: Test,
    pub mode: Mode,
    pub n1: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n2: Option<u64>,
    pub cells: u64,
    pub total: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<f64>,
    /// Sensitivity: the detectable effect on the other side of the null, where the two sides differ.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect_below: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpha: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beta: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    /// Sample size: where power dips below the target again at some larger sizes, the total from which it no longer does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steady_total: Option<u64>,
    /// The α for all the tests together, where several share it and `alpha` is one test's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpha_overall: Option<f64>,
    /// How many to recruit so that enough remain after dropout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recruit: Option<Recruit>,
    pub stats: Vec<(&'static str, f64)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curve: Option<Curve>,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Recruit {
    pub n1: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n2: Option<u64>,
    pub total: u64,
}

fn recruit(size: Size, dropout: f64) -> Option<Recruit> {
    // The small allowance keeps 80 / (1 − .2) at 100.
    let up = |n: u64| (n as f64 / (1.0 - dropout) * (1.0 - 1e-12)).ceil() as u64;
    let more = Size { n1: up(size.n1), n2: size.n2.map(up), cells: size.cells };
    (dropout > 0.0).then_some(Recruit { n1: more.n1, n2: more.n2, total: more.total() })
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

/// The value that means no effect for a test, such as the first proportion.
pub fn no_effect(r: &Request, read: &mut Reader) -> f64 {
    design(r, read).effects().null
}

/// The largest effect a test can have, and the smallest where it has effects on both sides.
pub fn effect_ends(r: &Request) -> (f64, f64) {
    let range = design(r, &mut Reader(Vec::new())).effects();
    (range.top, range.bottom.unwrap_or(range.null))
}

fn design(r: &Request, read: &mut Reader) -> Box<dyn Design> {
    match r.test {
        Test::TOneSample | Test::TPaired | Test::TIndependent | Test::TWelch => means::design(r, read),
        Test::Pearson | Test::PointBiserial | Test::TwoCorrelations => correlation::design(r, read),
        Test::OneProportion | Test::TwoProportions | Test::Mcnemar | Test::Fisher | Test::ChisqFit | Test::ChisqIndependence => proportions::design(r, read),
        _ => linear::design(r, read),
    }
}

/// Finds x between `lo` and `hi` where `f` turns from negative to positive: false position, falling back on halving
/// whenever it stops closing in, so a function with steps is handled too.
pub fn root(mut lo: f64, mut hi: f64, f: impl Fn(f64) -> f64) -> f64 {
    let (mut flo, mut fhi) = (f(lo), f(hi));
    let mut halve = false;
    for _ in 0..200 {
        let width = hi - lo;
        let mid = 0.5 * (lo + hi);
        let near = 1e-11 * lo.abs().max(hi.abs());
        if width <= 4.0 * near || mid <= lo || mid >= hi {
            break;
        }
        let guess = (lo * fhi - hi * flo) / (fhi - flo);
        let x = if !halve && guess > lo && guess < hi {
            // A step just past the root, rather than onto it, closes the interval from both sides.
            guess.clamp(lo + near, hi - near)
        } else {
            mid
        };
        let v = f(x);
        if v == 0.0 {
            return x;
        }
        if v < 0.0 {
            (lo, flo) = (x, v);
            fhi *= 0.5;
        } else {
            (hi, fhi) = (x, v);
            flo *= 0.5;
        }
        halve = hi - lo > 0.5 * width;
    }
    0.5 * (lo + hi)
}

/// How the sample grows with its first group.
struct Shape {
    sizing: Sizing,
    ratio: f64,
    max: u64,
}

impl Shape {
    fn least(&self) -> u64 {
        match self.sizing {
            Sizing::One(n) | Sizing::Two(n) | Sizing::Cells(_, n) => n,
        }
    }
    fn at(&self, n1: u64) -> Size {
        match self.sizing {
            Sizing::One(_) => Size { n1, n2: None, cells: 1 },
            Sizing::Cells(cells, _) => Size { n1, n2: None, cells },
            // The second group is `ratio` times the first, rounded up. The small allowance keeps 20 × 1.1 at 22.
            Sizing::Two(least) => Size { n1, n2: Some(((n1 as f64 * self.ratio * (1.0 - 1e-12)).ceil() as u64).max(least)), cells: 1 },
        }
    }
    /// The smallest sample for which `enough` holds. `ripple` says how far around the crossing `enough` can still
    /// alternate; without it, `enough` must stay true once true.
    fn smallest(&self, ripple: Option<u64>, enough: impl Fn(Size) -> bool) -> Option<u64> {
        let least = self.least();
        let ok = |n: u64| enough(self.at(n));
        let (mut lo, mut hi) = (least, least);
        while !ok(hi) {
            if hi >= self.max {
                return None;
            }
            lo = hi;
            hi = (hi * 2).min(self.max);
        }
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if ok(mid) { hi = mid } else { lo = mid }
        }
        if let Some(reach) = ripple {
            let from = hi.saturating_sub(reach).max(least);
            hi = (from..hi).find(|n| ok(*n)).unwrap_or(hi);
        }
        (self.at(hi).n2.unwrap_or(hi) <= self.max).then_some(hi)
    }
}

fn entered_size(r: &Request, read: &mut Reader, sizing: Sizing, max: u64) -> Size {
    let most = if max < MAX_N { format!(", up to {}", grouped(max)) } else { String::new() };
    let mut whole = |field, value, least| read.whole(field, value, least, max, &format!("Enter a whole number, {least} or more{most}."));
    match sizing {
        Sizing::One(least) => Size { n1: whole("n", r.n, least), n2: None, cells: 1 },
        Sizing::Cells(cells, least) => Size { n1: whole("n", r.n, least), n2: None, cells },
        Sizing::Two(least) => Size { n1: whole("n1", r.n1, least), n2: Some(whole("n2", r.n2, least)), cells: 1 },
    }
}

fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Answers one plan. The curve takes most of the time, so tables of many plans leave it out.
pub fn analyze(r: &Request, with_curve: bool) -> Result<Answer, Vec<FieldError>> {
    let mut read = Reader(Vec::new());
    let test = design(r, &mut read);
    let range = test.effects();
    let sizing = test.sizing();
    let effect = |read: &mut Reader| {
        let zero_ok = r.mode == Mode::Precision; // an interval around no effect is a fair thing to plan
        let inside = |v: f64| {
            let past_bottom = if range.signed { v > range.bottom.unwrap_or(-range.top) } else { v >= range.null };
            v < range.top && past_bottom && (zero_ok || v != range.null)
        };
        read.number("effect", r.effect, inside, test.effect_message())
    };
    let ratio = |read: &mut Reader| match sizing {
        Sizing::Two(_) => read.number("ratio", r.ratio, |v| (0.01..=100.0).contains(&v), "Enter a ratio from 0.01 to 100. Use 1 for equal groups."),
        _ => 1.0,
    };
    let too_large = |field, limit: u64, what: &str| {
        let size = if matches!(sizing, Sizing::One(_)) { "a sample larger than" } else { "groups larger than" };
        let why = if limit < MAX_N { " This exact test is only calculated up to that size." } else { "" };
        vec![FieldError::new(field, format!("This needs {size} {}.{why} Try {what}.", grouped(limit)))]
    };
    let answer = |size: Size, effect: f64, alpha: f64, curve: &dyn Fn() -> Curve| {
        let p = test.power(size, effect, alpha);
        Answer {
            test: r.test,
            mode: r.mode,
            n1: size.n1,
            n2: size.n2,
            cells: size.cells,
            total: size.total(),
            effect: Some(effect),
            effect_below: None,
            alpha: Some(alpha),
            power: Some(p.power),
            beta: Some(p.beta),
            width: None,
            steady_total: None,
            alpha_overall: r.alpha.filter(|a| r.mode != Mode::Criterion && *a != alpha),
            recruit: None,
            stats: test.stats(size, effect, alpha),
            curve: with_curve.then(curve),
        }
    };
    match r.mode {
        Mode::APriori => {
            let (alpha, effect, ratio) = (read.alpha(r), effect(&mut read), ratio(&mut read));
            let target = read.power(r, alpha);
            let dropout = read.dropout(r);
            read.done()?;
            let shape = Shape { sizing, ratio, max: test.max_n() };
            let ripple = test.ripple(effect);
            let power = |s: Size| test.power(s, effect, alpha).power;
            let n = shape.smallest(ripple, |s| power(s) >= target).ok_or_else(|| too_large("effect", test.max_n(), "a larger effect"))?;
            let last_dip = ripple.and_then(|reach| (n + 1..=(n + reach).min(shape.max)).rev().find(|n| power(shape.at(*n)) < target));
            let size = shape.at(n);
            let curve = || {
                if r.curve == CurveOf::Size {
                    return by_size(&shape, size, Axis::Power, power);
                }
                // From a little over half the effect to twice it, or most of the way to the end of its scale.
                let end = if effect < range.null { range.bottom.unwrap_or(-range.top) } else { range.top };
                let (away, room) = (effect - range.null, (end - range.null) * 0.98);
                let far = if (2.0 * away).abs() < room.abs() { 2.0 } else { room / away };
                let parts = if ripple.is_some() { 6 } else { 20 };
                let below = (0..parts).map(|i| 0.6 + 0.4 * i as f64 / parts as f64);
                let above = (0..=parts).map(|i| 1.0 + (far - 1.0).clamp(0.0, 1.0) * i as f64 / parts as f64);
                let points = below.chain(above).map(|x| if x == 1.0 { effect } else { range.null + away * x }).filter_map(|e| {
                    let n = if e == effect { Some(n) } else { shape.smallest(test.ripple(e), |s| test.power(s, e, alpha).power >= target) };
                    n.map(|n| (e, shape.at(n).total() as f64))
                });
                let mut points: Vec<_> = points.collect();
                points.dedup();
                Curve { x: Axis::Effect, y: Axis::TotalN, points, answer: (effect, size.total() as f64) }
            };
            Ok(Answer { steady_total: last_dip.map(|n| shape.at(n + 1).total()), recruit: recruit(size, dropout), ..answer(size, effect, alpha, &curve) })
        }
        Mode::Achieved => {
            let (alpha, effect) = (read.alpha(r), effect(&mut read));
            let size = entered_size(r, &mut read, sizing, test.max_n());
            read.done()?;
            let shape = Shape { sizing, ratio: size.n2.map_or(1.0, |n2| n2 as f64 / size.n1 as f64), max: test.max_n() };
            Ok(answer(size, effect, alpha, &|| by_size(&shape, size, Axis::Power, |s| test.power(s, effect, alpha).power)))
        }
        Mode::Sensitivity => {
            let alpha = read.alpha(r);
            let size = entered_size(r, &mut read, sizing, test.max_n());
            let target = read.power(r, alpha);
            read.done()?;
            let reach = |e: f64| test.power(size, e, alpha).power;
            let toward = |end: f64| {
                let at = |x: f64| range.null + (end - range.null) * x;
                (reach(at(1.0 - 1e-12)) >= target).then(|| at(root(0.0, 1.0 - 1e-12, |x| reach(at(x)) - target)))
            };
            let (above, below) = (toward(range.top), range.bottom.and_then(toward));
            let Some(found) = above.or(below) else {
                // Tiny groups with a strict α may detect nothing, or only an effect too large to believe.
                let field = if size.n2.is_some() { "n1" } else { "n" };
                return Err(vec![FieldError::new(field, "This sample is too small to detect even the largest effect. Try a larger one.")]);
            };
            let end = if found >= range.null { (range.null + 2.0 * (found - range.null)).clamp(range.null, range.top) } else { range.bottom.unwrap_or(0.0) };
            let end = range.null + (end - range.null) * (1.0 - 1e-9);
            let curve = || Curve { x: Axis::Effect, y: Axis::Power, points: line(range.null, end, reach), answer: (found, reach(found)) };
            Ok(Answer { effect_below: if above.is_some() { below } else { None }, ..answer(size, found, alpha, &curve) })
        }
        Mode::Criterion => {
            let effect = effect(&mut read);
            let size = entered_size(r, &mut read, sizing, test.max_n());
            let q = read.number("beta_alpha", r.beta_alpha, |v| (0.01..=100.0).contains(&v), "Enter a ratio from 0.01 to 100. Use 1 to treat both errors as equally serious.");
            read.done()?;
            let beta = |a: f64| if a <= 0.0 { 1.0 } else if a >= 1.0 { 0.0 } else { test.power(size, effect, a).beta };
            // As α rises β falls, so ln α is searched for the point where they balance. Below 1e-12 nothing is left to
            // balance: both errors are negligible.
            let balance = root(1e-12f64.ln(), 0.0, |a| q * a.exp() - beta(a.exp())).exp();
            // An exact test's β moves in jumps, and the balance is often at one. The answer is always the side just below
            // it, where β is the larger; otherwise the last digits of α would decide which β is shown.
            let alpha = if test.ripple(effect).is_some() { balance * (1.0 - 1e-8) } else { balance };
            // β drops steeply near α = 0, so the points are squeezed toward it.
            let end = (2.0 * alpha).clamp(0.0, 1.0);
            let points = || line(0.0, 1.0, |x| x * x * end).into_iter().map(|(_, a)| (a, beta(a))).collect();
            Ok(answer(size, effect, alpha, &|| Curve { x: Axis::Alpha, y: Axis::Beta, points: points(), answer: (alpha, beta(alpha)) }))
        }
        Mode::Precision => {
            let effect = if test.width_needs_effect() { Some(effect(&mut read)) } else { None };
            let ratio = ratio(&mut read);
            let confidence = read.number("confidence", r.confidence, |v| (0.5..=0.9999).contains(&v), "Enter a confidence level from .50 to .9999, such as .95.");
            let widest = test.widest();
            let width = read.number("width", r.width, |v| v > 0.0 && v < widest, &format!("Enter a width above 0 and below {widest}."));
            let dropout = read.dropout(r);
            read.done()?;
            // The width never needs an exact test's limit: every interval has a quick formula.
            let shape = Shape { sizing, ratio, max: MAX_N };
            let e = effect.unwrap_or(range.null);
            let wide = |s: Size| test.width(s, e, confidence);
            let n = shape.smallest(None, |s| wide(s) <= width).ok_or_else(|| too_large("width", MAX_N, "a wider interval"))?;
            let size = shape.at(n);
            Ok(Answer {
                test: r.test,
                mode: r.mode,
                n1: size.n1,
                n2: size.n2,
                cells: size.cells,
                total: size.total(),
                effect,
                effect_below: None,
                alpha: None,
                power: None,
                beta: None,
                width: Some(wide(size)),
                steady_total: None,
                alpha_overall: None,
                recruit: recruit(size, dropout),
                stats: Vec::new(),
                curve: with_curve.then(|| by_size(&shape, size, Axis::Width, wide)),
            })
        }
    }
}

/// A curve over the total sample size, from the smallest groups to twice the answer's.
fn by_size(shape: &Shape, size: Size, y: Axis, f: impl Fn(Size) -> f64) -> Curve {
    let least = shape.least();
    // A very small first group makes an interval so wide that it would flatten the rest of the curve.
    let first = if y == Axis::Width { (size.n1 / 4).max(least) } else { least };
    let last = (size.n1 * 2).max(first + 8).min(shape.max.max(size.n1));
    let steps = CURVE_POINTS as u64 - 1;
    let mut sizes: Vec<u64> = (0..=steps).map(|i| first + (last - first) * i / steps).collect();
    sizes.push(size.n1);
    sizes.sort_unstable();
    sizes.dedup();
    let points = sizes.into_iter().map(|n| if n == size.n1 { size } else { shape.at(n) }).map(|s| (s.total() as f64, f(s))).collect();
    Curve { x: Axis::TotalN, y, points, answer: (size.total() as f64, f(size)) }
}

fn line(from: f64, to: f64, f: impl Fn(f64) -> f64) -> Vec<(f64, f64)> {
    (0..CURVE_POINTS).map(|i| from + (to - from) * i as f64 / (CURVE_POINTS - 1) as f64).map(|x| (x, f(x))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Power is a number, adds to 1 with β, and (for tests without steps) never falls as the sample or the effect grows,
    /// across a grid dense enough to meet coincidences that a handful of reference cases can miss.
    #[test]
    fn power_is_sound_everywhere() {
        let designs = [
            json!({ "test": "t_one_sample" }),
            json!({ "test": "t_independent" }),
            json!({ "test": "t_welch", "sd_ratio": 3 }),
            json!({ "test": "pearson" }),
            json!({ "test": "point_biserial" }),
            json!({ "test": "two_correlations", "baseline": -0.3 }),
            json!({ "test": "one_proportion", "baseline": 0.2 }),
            json!({ "test": "two_proportions", "baseline": 0.4 }),
            json!({ "test": "mcnemar", "discordant": 0.3 }),
            json!({ "test": "fisher", "baseline": 0.1 }),
            json!({ "test": "chisq_fit", "groups": 4 }),
            json!({ "test": "chisq_independence", "rows": 3, "columns": 4 }),
            json!({ "test": "anova_oneway", "groups": 3 }),
            json!({ "test": "anova_factorial", "levels_a": 2, "levels_b": 3, "levels_c": 2, "term": "abc" }),
            json!({ "test": "regression_r2", "predictors": 5 }),
            json!({ "test": "regression_increase", "predictors": 5, "tested": 2, "baseline": 0.2 }),
            json!({ "test": "regression_coefficient", "predictors": 1, "baseline": 0 }),
        ];
        std::thread::scope(|scope| {
            for args in designs {
                scope.spawn(move || {
                    for tails in [1, 2] {
                        let mut args = args.clone();
                        (args["mode"], args["tails"]) = (json!("achieved"), json!(tails));
                        let r: Request = serde_json::from_value(args.clone()).unwrap();
                        let mut read = Reader(Vec::new());
                        let test = design(&r, &mut read);
                        assert!(read.0.is_empty(), "{args}: {:?}", read.0);
                        let range = test.effects();
                        let shape = Shape { sizing: test.sizing(), ratio: 1.5, max: test.max_n() };
                        let steps = test.ripple(0.45).is_some();
                        let least = shape.least();
                        let sizes: Vec<u64> = (least..least + 40).chain([100, 128, 401, 1500]).chain(if steps { vec![] } else { vec![20_000, MAX_N / 2] }).filter(|n| *n >= least).collect();
                        let step = if range.top > 5.0 { 0.25 } else { (range.top - range.null) / 8.0 };
                        for alpha in [0.0001, 0.05, 0.4] {
                            for k in 1..8 {
                                let effect = range.null + step * k as f64;
                                let mut before = 0.0;
                                for n in &sizes {
                                    let p = test.power(shape.at(*n), effect, alpha);
                                    let say = format!("{args} n {n} effect {effect} alpha {alpha}: {p:?} after {before}");
                                    assert!((p.power + p.beta - 1.0).abs() < 1e-8, "{say}");
                                    assert!(steps || p.power >= before - 1e-9, "{say}");
                                    before = p.power;
                                }
                                let mut wider = f64::INFINITY;
                                for n in &sizes {
                                    let w = test.width(shape.at(*n), effect, 0.95);
                                    assert!(w > 0.0 && w <= wider, "{args} n {n} effect {effect}: width {w} after {wider}");
                                    wider = w;
                                }
                            }
                        }
                    }
                });
            }
        });
    }
}
