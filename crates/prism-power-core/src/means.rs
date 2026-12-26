//! The t tests for means. The statistic follows a noncentral t; the tests differ in its degrees of freedom and in what
//! d is multiplied by to give the noncentrality.

use crate::distributions::t_critical;
use crate::noncentral_t as nct;
use crate::request::{Reader, Request, Test};
use crate::solve::{Design, Effects, Power, Size, Sizing};

/// The power of a t test: all of α in the predicted direction, or half in each tail.
pub fn t_power(df: f64, delta: f64, alpha: f64, tails: u8) -> Power {
    let crit = t_critical(alpha / tails as f64, df);
    let far = if tails == 2 { nct::cdf(-crit, df, delta) } else { 0.0 };
    // clamp, not min or max: those would turn a failed calculation (NaN) into a believable power.
    Power { power: (nct::sf(crit, df, delta) + far).clamp(0.0, 1.0), beta: (nct::cdf(crit, df, delta) - far).clamp(0.0, 1.0) }
}

pub fn t_stats(df: f64, delta: f64, alpha: f64, tails: u8) -> Vec<(&'static str, f64)> {
    vec![("df", df), ("critical_t", t_critical(alpha / tails as f64, df)), ("noncentrality", delta)]
}

enum Kind {
    /// One sample, or pairs taken as one sample of differences.
    One,
    /// Student's test for two groups.
    Two,
    /// Welch's test. d is in units of the root mean square of the two standard deviations, and this is σ₂/σ₁.
    Welch(f64),
}

struct TTest {
    kind: Kind,
    tails: u8,
}

pub fn design(r: &Request, read: &mut Reader) -> Box<dyn Design> {
    let kind = match r.test {
        Test::TIndependent => Kind::Two,
        Test::TWelch => Kind::Welch(read.number("sd_ratio", r.sd_ratio, |v| (0.05..=20.0).contains(&v), "Enter a ratio from 0.05 to 20. Use 1 for equal standard deviations.")),
        _ => Kind::One,
    };
    Box::new(TTest { kind, tails: crate::tails_for(r, read) })
}

impl TTest {
    /// The degrees of freedom, and the standard error of the mean difference in the units of d.
    fn df_and_error(&self, s: Size) -> (f64, f64) {
        let (n1, n2) = (s.n1 as f64, s.n2.unwrap_or(0) as f64);
        match self.kind {
            Kind::One => (n1 - 1.0, 1.0 / n1.sqrt()),
            Kind::Two => (n1 + n2 - 2.0, (1.0 / n1 + 1.0 / n2).sqrt()),
            Kind::Welch(ratio) => {
                // The variances, scaled so that their mean is 1.
                let v1 = 2.0 / (1.0 + ratio * ratio);
                let (a, b) = (v1 / n1, v1 * ratio * ratio / n2);
                // Satterthwaite's degrees of freedom at the population variances.
                ((a + b) * (a + b) / (a * a / (n1 - 1.0) + b * b / (n2 - 1.0)), (a + b).sqrt())
            }
        }
    }
}

impl Design for TTest {
    fn sizing(&self) -> Sizing {
        match self.kind {
            Kind::One => Sizing::One(2),
            _ => Sizing::Two(2),
        }
    }
    fn effects(&self) -> Effects {
        Effects { null: 0.0, top: 100.0, bottom: None, signed: true }
    }
    fn power(&self, s: Size, d: f64, alpha: f64) -> Power {
        let (df, error) = self.df_and_error(s);
        t_power(df, d.abs() / error, alpha, self.tails)
    }
    fn width(&self, s: Size, _: f64, confidence: f64) -> f64 {
        let (df, error) = self.df_and_error(s);
        2.0 * t_critical((1.0 - confidence) / 2.0, df) * error
    }
    fn width_needs_effect(&self) -> bool {
        false
    }
    fn widest(&self) -> f64 {
        10.0
    }
    fn stats(&self, s: Size, d: f64, alpha: f64) -> Vec<(&'static str, f64)> {
        let (df, error) = self.df_and_error(s);
        t_stats(df, d.abs() / error, alpha, self.tails)
    }
    fn effect_message(&self) -> &'static str {
        "Enter an effect size d other than 0, such as 0.4."
    }
}
