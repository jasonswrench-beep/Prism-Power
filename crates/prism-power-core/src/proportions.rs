//! Tests of proportions and frequencies.

use std::cell::RefCell;
use std::collections::HashMap;

use prismqda_stats::dist::{beta_inc, ln_gamma, norm_quantile};

use crate::correlation::z_power;
use crate::distributions::{chisq_critical, noncentral_chisq, tail_search, Tails};
use crate::request::{Reader, Request, Test};
use crate::solve::{Design, Effects, Power, Size, Sizing};

const P_MESSAGE: &str = "Enter a proportion between 0 and 1 that differs from the one it is compared with.";

pub fn design(r: &Request, read: &mut Reader) -> Box<dyn Design> {
    let share = |v: f64| v > 0.0 && v < 1.0;
    match r.test {
        Test::ChisqFit => {
            let k = read.whole("groups", r.groups, 2, 100, "Enter a whole number of categories, from 2 to 100.");
            Box::new(ChiSquare { df: k as f64 - 1.0 })
        }
        Test::ChisqIndependence => {
            let rows = read.whole("rows", r.rows, 2, 100, "Enter a whole number of rows, from 2 to 100.");
            let columns = read.whole("columns", r.columns, 2, 100, "Enter a whole number of columns, from 2 to 100.");
            Box::new(ChiSquare { df: ((rows - 1) * (columns - 1)) as f64 })
        }
        Test::Mcnemar => {
            let tails = crate::tails_for(r, read);
            let discordant = read.number("discordant", r.discordant, |v| v > 0.0 && v <= 1.0, "Enter a proportion above 0 and no more than 1.");
            Box::new(McNemar { tails, discordant, known: Default::default() })
        }
        _ => {
            let tails = crate::tails_for(r, read);
            let first = read.number("baseline", r.baseline, share, "Enter a proportion between 0 and 1, such as .50.");
            match r.test {
                Test::OneProportion => Box::new(OneProportion { tails, null: first }),
                Test::Fisher => Box::new(TwoProportions { tails, first, exact: true, regions: Default::default() }),
                _ => Box::new(TwoProportions { tails, first, exact: false, regions: Default::default() }),
            }
        }
    }
}

// ---------------------------------------------------------------- the binomial

/// P(X >= k) for X ~ Binomial(n, p).
fn at_least(k: u64, n: u64, p: f64) -> f64 {
    if k == 0 {
        1.0
    } else if k > n {
        0.0
    } else {
        beta_inc(p, k as f64, (n - k + 1) as f64)
    }
}

/// Whether a tail's chance is within its limit. A chance can equal the limit exactly (1/20 in a Fisher's test of two
/// groups of 3, at α = .05), and the last digits must not decide which side it falls on.
fn within(chance: f64, limit: f64) -> bool {
    chance <= limit * (1.0 + 1e-9)
}

/// The smallest k with P(X >= k) <= level: the upper critical count.
fn critical_count(n: u64, p: f64, level: f64) -> u64 {
    let (mut lo, mut hi) = (0, n + 1); // lo is never in the region (its tail is 1), hi always is
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if within(at_least(mid, n, p), level) { hi = mid } else { lo = mid }
    }
    hi
}

/// Which results the exact binomial test counts against the null.
#[derive(Clone, Copy)]
enum Side {
    /// At most α/2 in each tail.
    Both,
    Above,
    Below,
}

fn side(tails: u8, p: f64, null: f64) -> Side {
    match tails {
        2 => Side::Both,
        _ if p >= null => Side::Above,
        _ => Side::Below,
    }
}

/// The chance that the exact binomial test rejects `null` when the proportion is `p`.
fn binomial_power(n: u64, null: f64, p: f64, alpha: f64, side: Side) -> f64 {
    let upper = |null: f64, p: f64, level: f64| at_least(critical_count(n, null, level), n, p);
    // The lower tail is the upper tail of the failures.
    match side {
        Side::Both => upper(null, p, alpha / 2.0) + upper(1.0 - null, 1.0 - p, alpha / 2.0),
        Side::Above => upper(null, p, alpha),
        Side::Below => upper(1.0 - null, 1.0 - p, alpha),
    }
}

/// How far to look for a counting test's ups and downs: they repeat about every 1/difference participants.
fn ripple(difference: f64) -> Option<u64> {
    Some((6.0 / difference.abs()).ceil() as u64 + 20)
}

pub fn wilson(p: f64, n: f64, z: f64) -> (f64, f64) {
    let shrink = 1.0 + z * z / n;
    let center = (p + z * z / (2.0 * n)) / shrink;
    let half = z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt() / shrink;
    (center - half, center + half)
}

fn z_of(confidence: f64) -> f64 {
    -norm_quantile((1.0 - confidence) / 2.0)
}

/// One proportion against a fixed value, by the exact binomial test.
struct OneProportion {
    tails: u8,
    null: f64,
}

impl Design for OneProportion {
    fn sizing(&self) -> Sizing {
        Sizing::One(2)
    }
    fn effects(&self) -> Effects {
        Effects { null: self.null, top: 1.0, bottom: Some(0.0), signed: true }
    }
    fn power(&self, s: Size, p: f64, alpha: f64) -> Power {
        let power = binomial_power(s.n1, self.null, p, alpha, side(self.tails, p, self.null)).clamp(0.0, 1.0);
        Power { power, beta: 1.0 - power }
    }
    fn width(&self, s: Size, p: f64, confidence: f64) -> f64 {
        let (lo, hi) = wilson(p, s.n1 as f64, z_of(confidence));
        hi - lo
    }
    fn widest(&self) -> f64 {
        1.0
    }
    fn ripple(&self, p: f64) -> Option<u64> {
        ripple(p - self.null)
    }
    fn stats(&self, s: Size, p: f64, alpha: f64) -> Vec<(&'static str, f64)> {
        let (n, level) = (s.n1, alpha / self.tails as f64);
        let mut out = Vec::new();
        let high = critical_count(n, self.null, level);
        if (self.tails == 2 || p > self.null) && high <= n {
            out.push(("reject_from", high as f64));
        }
        let failures = critical_count(n, 1.0 - self.null, level);
        if (self.tails == 2 || p < self.null) && failures <= n {
            out.push(("reject_to", (n - failures) as f64));
        }
        let actual = binomial_power(n, self.null, self.null, alpha, side(self.tails, p, self.null));
        out.push(("actual_alpha", actual));
        out
    }
    fn effect_message(&self) -> &'static str {
        P_MESSAGE
    }
}

#[derive(Default)]
struct Known {
    share: f64,
    alpha: f64,
    critical: HashMap<u64, u64>,
    power: HashMap<u64, f64>,
}

/// McNemar's exact test: of the pairs that differ, is one direction as common as the other? The effect is the share of
/// differing pairs that go the more common way (.5 is no effect). The number of differing pairs is itself random.
struct McNemar {
    tails: u8,
    discordant: f64,
    /// The critical count and power for each number of differing pairs, kept while the effect and α stay the same:
    /// neighboring sample sizes need nearly the same ones.
    known: RefCell<Known>,
}

impl Design for McNemar {
    fn sizing(&self) -> Sizing {
        Sizing::One(2)
    }
    fn max_n(&self) -> u64 {
        10_000
    }
    fn effects(&self) -> Effects {
        Effects { null: 0.5, top: 1.0, bottom: Some(0.0), signed: true }
    }
    fn power(&self, s: Size, share: f64, alpha: f64) -> Power {
        let (n, p) = (s.n1, self.discordant);
        let side = side(self.tails, share, 0.5);
        let (mean, sd) = (n as f64 * p, (n as f64 * p * (1.0 - p)).sqrt());
        let first = (mean - 9.0 * sd - 20.0).max(0.0) as u64;
        let last = ((mean + 9.0 * sd + 20.0) as u64).min(n);
        let pmf = binomial_pmf(n, p);
        let mut known = self.known.borrow_mut();
        if known.alpha != alpha {
            *known = Known { alpha, ..Default::default() };
        }
        if known.share != share {
            known.share = share;
            known.power.clear();
        }
        let Known { critical, power: powers, .. } = &mut *known;
        // With a null of one half the two tails mirror each other, so one critical count serves both.
        let mut one = |m: u64| {
            *powers.entry(m).or_insert_with(|| {
                let from = *critical.entry(m).or_insert_with(|| critical_count(m, 0.5, alpha / self.tails as f64));
                match side {
                    Side::Both => at_least(from, m, share) + at_least(from, m, 1.0 - share),
                    Side::Above => at_least(from, m, share),
                    Side::Below => at_least(from, m, 1.0 - share),
                }
            })
        };
        let power: f64 = (first..=last).map(|m| (pmf(m), m)).filter(|(w, _)| *w > 1e-14).map(|(w, m)| w * one(m)).sum();
        let power = power.clamp(0.0, 1.0);
        Power { power, beta: 1.0 - power }
    }
    /// For the difference between the two paired proportions, by the usual large-sample formula.
    fn width(&self, s: Size, share: f64, confidence: f64) -> f64 {
        let difference = self.discordant * (2.0 * share - 1.0);
        2.0 * z_of(confidence) * ((self.discordant - difference * difference) / s.n1 as f64).sqrt()
    }
    fn widest(&self) -> f64 {
        2.0
    }
    fn ripple(&self, share: f64) -> Option<u64> {
        ripple((share - 0.5) * self.discordant)
    }
    fn stats(&self, s: Size, share: f64, _: f64) -> Vec<(&'static str, f64)> {
        vec![("expected_discordant", s.n1 as f64 * self.discordant), ("odds_ratio", share / (1.0 - share))]
    }
    fn effect_message(&self) -> &'static str {
        "Enter a proportion between 0 and 1, but not .50, which is no change."
    }
}

fn binomial_pmf(n: u64, p: f64) -> impl Fn(u64) -> f64 {
    let whole = ln_gamma(n as f64 + 1.0);
    move |k| {
        if p >= 1.0 {
            return if k == n { 1.0 } else { 0.0 };
        }
        let (k, rest) = (k as f64, (n - k) as f64);
        (whole - ln_gamma(k + 1.0) - ln_gamma(rest + 1.0) + k * p.ln() + rest * (-p).ln_1p()).exp()
    }
}

/// Two independent proportions: by Cohen's h (the arcsine transformation) or by Fisher's exact test.
struct TwoProportions {
    tails: u8,
    first: f64,
    exact: bool,
    /// Fisher's test: what it rejects, kept while the groups, α and direction stay the same.
    regions: RefCell<Regions>,
}

#[derive(Default)]
struct Regions {
    of: Option<(Size, f64, bool)>,
    /// For each total number of successes, once asked for: it rejects x below the first and x from the second on.
    bounds: Vec<Option<(u64, u64)>>,
}

fn h_between(p1: f64, p2: f64) -> f64 {
    2.0 * p2.sqrt().asin() - 2.0 * p1.sqrt().asin()
}

impl TwoProportions {
    fn scale(s: Size) -> f64 {
        let (a, b) = (s.n1 as f64, s.n2.unwrap_or(0) as f64);
        (a * b / (a + b)).sqrt()
    }

    /// Adds up, over every total number of successes, the chance of a result Fisher's test rejects.
    fn fisher(&self, s: Size, second: f64, alpha: f64) -> f64 {
        let (n1, n2) = (s.n1, s.n2.unwrap_or(0));
        let n = n1 + n2;
        // The cumulative logs of the factorials, so that each table's chance is a few additions.
        let mut ln_fact = vec![0.0; n as usize + 1];
        for k in 1..=n as usize {
            ln_fact[k] = ln_fact[k - 1] + (k as f64).ln();
        }
        let choose = |n: u64, k: u64| ln_fact[n as usize] - ln_fact[k as usize] - ln_fact[(n - k) as usize];
        let chances = |n: u64, p: f64| -> Vec<f64> {
            (0..=n).map(|k| (choose(n, k) + k as f64 * p.ln() + (n - k) as f64 * (-p).ln_1p()).exp()).collect()
        };
        let (b1, b2) = (chances(n1, self.first), chances(n2, second));
        let up = second > self.first;
        let mut regions = self.regions.borrow_mut();
        if regions.of != Some((s, alpha, up)) {
            *regions = Regions { of: Some((s, alpha, up)), bounds: vec![None; n as usize + 1] };
        }
        // Totals further than 9 standard deviations out add nothing.
        let mean = n1 as f64 * self.first + n2 as f64 * second;
        let sd = (n1 as f64 * self.first * (1.0 - self.first) + n2 as f64 * second * (1.0 - second)).sqrt();
        let from = (mean - 9.0 * sd - 20.0).max(0.0) as u64;
        let to = ((mean + 9.0 * sd + 20.0) as u64).min(n);
        let mut power = 0.0;
        for m in from..=to {
            // x is the successes in group 2, given m in all.
            let (lo, hi) = (m.saturating_sub(n1), m.min(n2));
            let (below, above) = *regions.bounds[m as usize]
                .get_or_insert_with(|| rejected(m, n1, n2, alpha, self.tails, up, |x| (choose(n2, x) + choose(n1, m - x) - choose(n, m)).exp()));
            let chance = |x: u64| b2[x as usize] * b1[(m - x) as usize];
            power += (lo..below).chain(above..=hi).map(chance).sum::<f64>();
        }
        power
    }
}

/// Fisher's test given `m` successes in all: it rejects x (the successes in group 2) below the first number returned and
/// from the second on. `null` is the chance of x when the proportions are equal.
fn rejected(m: u64, n1: u64, n2: u64, alpha: f64, tails: u8, up: bool, null: impl Fn(u64) -> f64) -> (u64, u64) {
    let (lo, hi) = (m.saturating_sub(n1), m.min(n2));
    // Only x within 10 standard deviations of its mean carry any chance; those further out are always rejected.
    let (m, a, b) = (m as f64, n1 as f64, n2 as f64);
    let n = a + b;
    let mean = m * b / n;
    let reach = 10.0 * (mean * (a / n) * (n - m) / (n - 1.0)).sqrt() + 20.0;
    let first = lo.max((mean - reach).max(0.0) as u64);
    let last = hi.min((mean + reach) as u64);
    let chances: Vec<f64> = (first..=last).map(null).collect();
    let (mut left, mut right) = (0, chances.len()); // rejected: outside left..right
    let mut spent = 0.0;
    if tails == 1 && up {
        while right > 0 && within(spent + chances[right - 1], alpha) {
            right -= 1;
            spent += chances[right];
        }
        return (lo, first + right as u64);
    }
    if tails == 1 {
        while left < chances.len() && within(spent + chances[left], alpha) {
            spent += chances[left];
            left += 1;
        }
        return (first + left as u64, hi + 1);
    }
    // Two-sided: results are added from the least likely up, ties together, while the total stays within α.
    while left < right {
        let least = chances[left].min(chances[right - 1]) * (1.0 + 1e-7);
        let (mut l, mut r, mut more) = (left, right, spent);
        while l < r && chances[l] <= least {
            more += chances[l];
            l += 1;
        }
        while r > l && chances[r - 1] <= least {
            r -= 1;
            more += chances[r];
        }
        if !within(more, alpha) {
            break;
        }
        (left, right, spent) = (l, r, more);
    }
    (first + left as u64, first + right as u64)
}

impl Design for TwoProportions {
    fn sizing(&self) -> Sizing {
        Sizing::Two(2)
    }
    fn max_n(&self) -> u64 {
        if self.exact { 2_000 } else { crate::request::MAX_N }
    }
    fn effects(&self) -> Effects {
        Effects { null: self.first, top: 1.0, bottom: Some(0.0), signed: true }
    }
    fn power(&self, s: Size, second: f64, alpha: f64) -> Power {
        if !self.exact {
            return z_power(h_between(self.first, second).abs() * Self::scale(s), alpha, self.tails);
        }
        let power = self.fisher(s, second, alpha).clamp(0.0, 1.0);
        Power { power, beta: 1.0 - power }
    }
    /// For the difference between the proportions: Newcombe's interval, built from the two Wilson intervals.
    fn width(&self, s: Size, second: f64, confidence: f64) -> f64 {
        let z = z_of(confidence);
        let (p1, p2) = (self.first, second);
        let ((l1, u1), (l2, u2)) = (wilson(p1, s.n1 as f64, z), wilson(p2, s.n2.unwrap_or(0) as f64, z));
        (p1 - l1).hypot(u2 - p2) + (u1 - p1).hypot(p2 - l2)
    }
    fn widest(&self) -> f64 {
        2.0
    }
    fn ripple(&self, second: f64) -> Option<u64> {
        if self.exact { ripple(second - self.first) } else { None }
    }
    fn stats(&self, s: Size, second: f64, alpha: f64) -> Vec<(&'static str, f64)> {
        let h = h_between(self.first, second);
        let odds = second / (1.0 - second) / (self.first / (1.0 - self.first));
        if self.exact {
            vec![("odds_ratio", odds), ("h", h)]
        } else {
            vec![("h", h), ("odds_ratio", odds), ("critical_z", -norm_quantile(alpha / self.tails as f64)), ("expected_z", h * Self::scale(s))]
        }
    }
    fn effect_message(&self) -> &'static str {
        P_MESSAGE
    }
}

/// Chi-square tests of frequencies, with Cohen's w: goodness of fit and independence differ only in their df.
struct ChiSquare {
    df: f64,
}

impl Design for ChiSquare {
    fn sizing(&self) -> Sizing {
        Sizing::One(2)
    }
    fn effects(&self) -> Effects {
        Effects { null: 0.0, top: 10.0, bottom: None, signed: false }
    }
    fn power(&self, s: Size, w: f64, alpha: f64) -> Power {
        let t = noncentral_chisq(chisq_critical(alpha, self.df), self.df, w * w * s.n1 as f64);
        Power { power: t.sf, beta: t.cdf }
    }
    fn width(&self, s: Size, w: f64, confidence: f64) -> f64 {
        let n = s.n1 as f64;
        let x = self.df + w * w * n; // what the planned effect leads one to expect
        let (lo, hi) = lambda_interval(w * w * n, confidence, |lambda| noncentral_chisq(x, self.df, lambda));
        (hi / n).sqrt() - (lo / n).sqrt()
    }
    fn widest(&self) -> f64 {
        10.0
    }
    fn stats(&self, s: Size, w: f64, alpha: f64) -> Vec<(&'static str, f64)> {
        vec![("df", self.df), ("critical_chisq", chisq_critical(alpha, self.df)), ("noncentrality", w * w * s.n1 as f64)]
    }
    fn effect_message(&self) -> &'static str {
        "Enter an effect size w above 0, such as 0.3."
    }
}

/// The noncentralities that put a statistic at each end of the interval, given its tails as a function of λ and the
/// statistic's own rough λ. An end that no λ >= 0 reaches is 0.
pub fn lambda_interval(guess: f64, confidence: f64, tails: impl Fn(f64) -> Tails) -> (f64, f64) {
    let z = z_of(confidence);
    // Searched as √λ, on which the statistic's tail is close to a normal's.
    let at = |target: f64| tail_search((guess.sqrt() + target).max(0.5), 1.0, Some(0.0), target, |s| tails(s * s)).powi(2);
    (at(-z), at(z))
}
