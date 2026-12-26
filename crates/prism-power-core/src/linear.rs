//! ANOVA and multiple regression, by the noncentral F with noncentrality λ = f² N (N is the whole sample).

use crate::correlation::partial_r_width;
use crate::distributions::{f_critical, noncentral_f};
use crate::error::FieldError;
use crate::means::{t_power, t_stats};
use crate::proportions::lambda_interval;
use crate::request::{Reader, Request, Test};
use crate::solve::{Design, Effects, Power, Size, Sizing};

pub fn design(r: &Request, read: &mut Reader) -> Box<dyn Design> {
    match r.test {
        Test::AnovaOneway => {
            let k = read.whole("groups", r.groups, 2, 100, "Enter a whole number of groups, from 2 to 100.");
            Box::new(Anova { cells: k, df1: k as f64 - 1.0 })
        }
        Test::AnovaFactorial => {
            let message = "Enter a whole number of levels, from 2 to 20.";
            let a = read.whole("levels_a", r.levels_a, 2, 20, message);
            let b = read.whole("levels_b", r.levels_b, 2, 20, message);
            let c = read.whole("levels_c", r.levels_c, 1, 20, "Enter a whole number of levels, from 2 to 20, or 1 for no third factor.");
            let term = r.term.as_deref().unwrap_or("");
            let known = ["a", "b", "ab", "c", "ac", "bc", "abc"].contains(&term) && !(c == 1 && term.contains('c'));
            if !known {
                read.0.push(FieldError::new("term", "Choose the effect to plan for."));
            }
            let part = |name: char, levels: u64| if term.contains(name) { levels as f64 - 1.0 } else { 1.0 };
            Box::new(Anova { cells: a * b * c, df1: part('a', a) * part('b', b) * part('c', c) })
        }
        _ => {
            let predictors = read.whole("predictors", r.predictors, 1, 200, "Enter a whole number of predictors, from 1 to 200.");
            if r.test == Test::RegressionR2 {
                return Box::new(Regression { predictors, tested: predictors, others: 0.0, tails: None });
            }
            let others = read.number("baseline", r.baseline, |v| (0.0..1.0).contains(&v), "Enter an R² from 0 to below 1. Use 0 if there are no other predictors.");
            let (tested, tails) = if r.test == Test::RegressionIncrease {
                (read.whole("tested", r.tested, 1, predictors, "Enter a whole number, from 1 to the number of predictors in the full model."), None)
            } else {
                (1, Some(crate::tails_for(r, read)))
            };
            if tested == predictors && others > 0.0 {
                read.0.push(FieldError::new("baseline", "There are no other predictors in this model, so their R² must be 0."));
            }
            Box::new(Regression { predictors, tested, others, tails })
        }
    }
}

fn f_power(df1: f64, df2: f64, lambda: f64, alpha: f64) -> Power {
    let t = noncentral_f(f_critical(alpha, df1, df2), df1, df2, lambda);
    Power { power: t.sf, beta: t.cdf }
}

fn f_stats(df1: f64, df2: f64, lambda: f64, alpha: f64) -> Vec<(&'static str, f64)> {
    vec![("df1", df1), ("df2", df2), ("critical_f", f_critical(alpha, df1, df2)), ("noncentrality", lambda)]
}

/// The interval for λ when F is what the planned effect leads one to expect, (df₁ + λ) / df₁. (A sample's own f² runs
/// high, so taking F from the planned f² itself would give an interval of no width in a tiny sample.)
fn f_interval(f2: f64, n: f64, df1: f64, df2: f64, confidence: f64) -> (f64, f64) {
    let x = 1.0 + f2 * n / df1;
    lambda_interval(f2 * n, confidence, |lambda| noncentral_f(x, df1, df2, lambda))
}

/// Fixed-effects ANOVA with equal cells: one-way, or one effect of a factorial design. The effect is Cohen's f.
struct Anova {
    cells: u64,
    df1: f64,
}

impl Anova {
    fn df2(&self, s: Size) -> f64 {
        (s.total() - self.cells) as f64
    }
}

impl Design for Anova {
    fn sizing(&self) -> Sizing {
        Sizing::Cells(self.cells, 2)
    }
    fn effects(&self) -> Effects {
        Effects { null: 0.0, top: 100.0, bottom: None, signed: false }
    }
    fn power(&self, s: Size, f: f64, alpha: f64) -> Power {
        f_power(self.df1, self.df2(s), f * f * s.total() as f64, alpha)
    }
    fn width(&self, s: Size, f: f64, confidence: f64) -> f64 {
        let n = s.total() as f64;
        let (lo, hi) = f_interval(f * f, n, self.df1, self.df2(s), confidence);
        (hi / n).sqrt() - (lo / n).sqrt()
    }
    fn widest(&self) -> f64 {
        10.0
    }
    fn stats(&self, s: Size, f: f64, alpha: f64) -> Vec<(&'static str, f64)> {
        let mut out = f_stats(self.df1, self.df2(s), f * f * s.total() as f64, alpha);
        out.push(("partial_eta2", f * f / (1.0 + f * f)));
        out
    }
    fn effect_message(&self) -> &'static str {
        "Enter an effect size f above 0, such as 0.25."
    }
}

/// Multiple regression with fixed predictors: the whole model, or the R² that `tested` predictors add to the others'.
/// A single coefficient is tested by t, so it can be one-sided.
struct Regression {
    predictors: u64,
    tested: u64,
    others: f64,
    tails: Option<u8>,
}

impl Regression {
    fn df2(&self, s: Size) -> f64 {
        (s.n1 - self.predictors - 1) as f64
    }
    fn f2(&self, added: f64) -> f64 {
        added / (1.0 - self.others - added)
    }
}

impl Design for Regression {
    fn sizing(&self) -> Sizing {
        Sizing::One(self.predictors + 2)
    }
    fn effects(&self) -> Effects {
        Effects { null: 0.0, top: 1.0 - self.others, bottom: None, signed: false }
    }
    fn power(&self, s: Size, added: f64, alpha: f64) -> Power {
        let lambda = self.f2(added) * s.n1 as f64;
        match self.tails {
            Some(tails) => t_power(self.df2(s), lambda.sqrt(), alpha, tails),
            None => f_power(self.tested as f64, self.df2(s), lambda, alpha),
        }
    }
    /// For R² (whole model), partial R² (increase) or the partial correlation (one coefficient).
    fn width(&self, s: Size, added: f64, confidence: f64) -> f64 {
        let (n, f2) = (s.n1 as f64, self.f2(added));
        if self.tails.is_some() {
            return partial_r_width((f2 / (1.0 + f2)).sqrt(), n, self.df2(s), confidence);
        }
        let (lo, hi) = f_interval(f2, n, self.tested as f64, self.df2(s), confidence);
        hi / (hi + n) - lo / (lo + n)
    }
    fn widest(&self) -> f64 {
        if self.tails.is_some() { 2.0 } else { 1.0 }
    }
    fn stats(&self, s: Size, added: f64, alpha: f64) -> Vec<(&'static str, f64)> {
        let f2 = self.f2(added);
        let lambda = f2 * s.n1 as f64;
        let mut out = match self.tails {
            Some(tails) => t_stats(self.df2(s), lambda.sqrt(), alpha, tails),
            None => f_stats(self.tested as f64, self.df2(s), lambda, alpha),
        };
        out.push(("f2", f2));
        out
    }
    fn effect_message(&self) -> &'static str {
        if self.tested == self.predictors && self.tails.is_none() {
            "Enter an R² above 0 and below 1, such as .10."
        } else {
            "Enter an increase in R² above 0. With the R² of the other predictors, it must stay below 1."
        }
    }
}
