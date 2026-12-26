//! Tests of correlations.

use prismqda_stats::dist::{norm_cdf, norm_quantile};

use crate::distributions::{correlation_tails, tail_search, t_critical, Tails};
use crate::means::{t_power, t_stats};
use crate::noncentral_t as nct;
use crate::request::{Reader, Request, Test};
use crate::solve::{Design, Effects, Power, Size, Sizing};

const R_MESSAGE: &str = "Enter a correlation between -1 and 1, but not 0.";

pub fn design(r: &Request, read: &mut Reader) -> Box<dyn Design> {
    let tails = crate::tails_for(r, read);
    match r.test {
        Test::Pearson => Box::new(Pearson { tails }),
        Test::PointBiserial => Box::new(PointBiserial { tails }),
        _ => Box::new(TwoCorrelations { tails, first: read.number("baseline", r.baseline, |v| v.abs() < 1.0, "Enter a correlation between -1 and 1.") }),
    }
}

/// The width of the interval that Fisher's z gives around `r`.
fn fisher_z_width(r: f64, n: f64, confidence: f64) -> f64 {
    let half = z_critical(confidence) / (n - 3.0).sqrt();
    (r.atanh() + half).tanh() - (r.atanh() - half).tanh()
}

fn z_critical(confidence: f64) -> f64 {
    -norm_quantile((1.0 - confidence) / 2.0)
}

/// The power of a normal test whose statistic is centered on `shift`.
pub fn z_power(shift: f64, alpha: f64, tails: u8) -> Power {
    let crit = -norm_quantile(alpha / tails as f64);
    let far = if tails == 2 { norm_cdf(-crit - shift) } else { 0.0 };
    Power { power: (norm_cdf(shift - crit) + far).clamp(0.0, 1.0), beta: (norm_cdf(crit - shift) - far).clamp(0.0, 1.0) }
}

/// Pearson's r with both variables random and normal: the exact distribution of the sample correlation.
struct Pearson {
    tails: u8,
}

impl Pearson {
    fn critical_r(&self, n: f64, alpha: f64) -> f64 {
        let t = t_critical(alpha / self.tails as f64, n - 2.0);
        t / (t * t + n - 2.0).sqrt()
    }
}

impl Design for Pearson {
    fn sizing(&self) -> Sizing {
        Sizing::One(4)
    }
    fn effects(&self) -> Effects {
        Effects { null: 0.0, top: 1.0, bottom: None, signed: true }
    }
    fn power(&self, s: Size, rho: f64, alpha: f64) -> Power {
        let (n, rho) = (s.n1 as f64, rho.abs());
        let crit = self.critical_r(n, alpha);
        let near = correlation_tails(crit, n, rho);
        let far = if self.tails == 2 { correlation_tails(-crit, n, rho).cdf } else { 0.0 };
        Power { power: (near.sf + far).clamp(0.0, 1.0), beta: (near.cdf - far).clamp(0.0, 1.0) }
    }
    fn width(&self, s: Size, r: f64, confidence: f64) -> f64 {
        fisher_z_width(r, s.n1 as f64, confidence)
    }
    fn widest(&self) -> f64 {
        2.0
    }
    fn stats(&self, s: Size, _: f64, alpha: f64) -> Vec<(&'static str, f64)> {
        vec![("df", s.n1 as f64 - 2.0), ("critical_r", self.critical_r(s.n1 as f64, alpha))]
    }
    fn effect_message(&self) -> &'static str {
        R_MESSAGE
    }
}

/// The noncentralities δ whose t distributions put `t` at each end of the interval.
pub fn delta_interval(t: f64, df: f64, confidence: f64) -> (f64, f64) {
    let spread = (1.0 + t * t / (2.0 * df)).sqrt();
    let tails = |delta: f64| Tails { cdf: nct::cdf(t, df, delta), sf: nct::sf(t, df, delta) };
    let z = z_critical(confidence);
    (tail_search(t - z * spread, spread, None, -z, tails), tail_search(t + z * spread, spread, None, z, tails))
}

/// The width of the interval for a correlation-like effect r = δ / √(δ² + n), from the noncentral t.
pub fn partial_r_width(r: f64, n: f64, df: f64, confidence: f64) -> f64 {
    let t = r * (df / (1.0 - r * r)).sqrt();
    let (lo, hi) = delta_interval(t, df, confidence);
    let back = |delta: f64| delta / (delta * delta + n).sqrt();
    back(hi) - back(lo)
}

/// The correlation of a measure with membership in two fixed groups: a t test in other clothes.
struct PointBiserial {
    tails: u8,
}

impl PointBiserial {
    fn delta(s: Size, r: f64) -> f64 {
        r.abs() * (s.n1 as f64 / (1.0 - r * r)).sqrt()
    }
}

impl Design for PointBiserial {
    fn sizing(&self) -> Sizing {
        Sizing::One(4)
    }
    fn effects(&self) -> Effects {
        Effects { null: 0.0, top: 1.0, bottom: None, signed: true }
    }
    fn power(&self, s: Size, r: f64, alpha: f64) -> Power {
        t_power(s.n1 as f64 - 2.0, Self::delta(s, r), alpha, self.tails)
    }
    fn width(&self, s: Size, r: f64, confidence: f64) -> f64 {
        partial_r_width(r, s.n1 as f64, s.n1 as f64 - 2.0, confidence)
    }
    fn widest(&self) -> f64 {
        2.0
    }
    fn stats(&self, s: Size, r: f64, alpha: f64) -> Vec<(&'static str, f64)> {
        t_stats(s.n1 as f64 - 2.0, Self::delta(s, r), alpha, self.tails)
    }
    fn effect_message(&self) -> &'static str {
        R_MESSAGE
    }
}

/// Two correlations from separate samples, compared by Fisher's z.
struct TwoCorrelations {
    tails: u8,
    first: f64,
}

impl TwoCorrelations {
    fn error(s: Size) -> f64 {
        (1.0 / (s.n1 as f64 - 3.0) + 1.0 / (s.n2.unwrap_or(0) as f64 - 3.0)).sqrt()
    }
}

impl Design for TwoCorrelations {
    fn sizing(&self) -> Sizing {
        Sizing::Two(4)
    }
    fn effects(&self) -> Effects {
        Effects { null: self.first, top: 1.0, bottom: Some(-1.0), signed: true }
    }
    fn power(&self, s: Size, second: f64, alpha: f64) -> Power {
        z_power((second.atanh() - self.first.atanh()).abs() / Self::error(s), alpha, self.tails)
    }
    /// The width for the difference between the two z values, Cohen's q.
    fn width(&self, s: Size, _: f64, confidence: f64) -> f64 {
        2.0 * z_critical(confidence) * Self::error(s)
    }
    fn width_needs_effect(&self) -> bool {
        false
    }
    fn widest(&self) -> f64 {
        5.0
    }
    fn stats(&self, s: Size, second: f64, alpha: f64) -> Vec<(&'static str, f64)> {
        let q = second.atanh() - self.first.atanh();
        vec![("q", q), ("critical_z", -norm_quantile(alpha / self.tails as f64)), ("expected_z", q / Self::error(s))]
    }
    fn effect_message(&self) -> &'static str {
        "Enter a correlation between -1 and 1 that differs from the one it is compared with."
    }
}
