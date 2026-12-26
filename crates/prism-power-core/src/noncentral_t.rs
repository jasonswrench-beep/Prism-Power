//! The noncentral t distribution, computed from its definition.
//!
//! T = (Z + δ) / S, where Z is standard normal and S = √(χ²_df / df) is independent of it. Given S = s, T <= t exactly
//! when Z <= ts − δ, so
//!
//! ```text
//! P(T <= t) = ∫₀^∞ Φ(ts − δ) f(s) ds,    f(s) = 2 (df/2)^(df/2) / Γ(df/2) · s^(df−1) · exp(−df s²/2)
//! ```
//!
//! The integral is taken by 16-point Gauss-Legendre quadrature on panels that cover the mass of f and close in on
//! s = δ/t, where Φ turns from 0 to 1. This is Prism Power's own implementation: it uses no code from R or from any
//! other package, and is compared with R by output only.

use std::f64::consts::PI;
use std::sync::OnceLock;

use prismqda_stats::dist::{ln_gamma, norm_cdf};

/// P(T <= t).
pub fn cdf(t: f64, df: f64, delta: f64) -> f64 {
    integrate(t, df, delta, 1.0)
}

/// P(T > t), from the upper tail, so a small probability keeps its digits.
pub fn sf(t: f64, df: f64, delta: f64) -> f64 {
    integrate(t, df, delta, -1.0)
}

fn integrate(t: f64, df: f64, delta: f64, sign: f64) -> f64 {
    if !(t.is_finite() && delta.is_finite() && df.is_finite() && df > 0.0) {
        return f64::NAN;
    }
    // Work in u = s − 1, which keeps the digits of a narrow density when df is large.
    let spread = 1.0 / (2.0 * df).sqrt();
    let lo = (-14.0 * spread).max(-1.0);
    let hi = 14.0 * spread;
    let mut edges: Vec<f64> = (0..=24).map(|i| lo + (hi - lo) * i as f64 / 24.0).collect();
    if t != 0.0 {
        let turn = delta / t - 1.0;
        let width = 1.0 / t.abs();
        for k in [0.0, 1.0, 2.0, 4.0, 8.0, 16.0] {
            edges.extend([turn - k * width, turn + k * width].into_iter().filter(|e| *e > lo && *e < hi));
        }
    }
    // Welch's degrees of freedom are rarely whole, and s^(df−1) then has no smooth start at s = 0 when df is small. Panels
    // that shrink towards 0 keep its digits.
    if lo == -1.0 && df < 12.0 && df.fract() != 0.0 {
        let first = (hi - lo) / 24.0;
        edges.extend((1..=16).map(|k| first * 0.25f64.powi(k) - 1.0));
    }
    edges.sort_by(f64::total_cmp);
    let ln_scale = ln_density_at_one(df);
    let mut total = 0.0;
    for pair in edges.windows(2) {
        let (mid, half) = ((pair[0] + pair[1]) / 2.0, (pair[1] - pair[0]) / 2.0);
        if half <= 0.0 {
            continue;
        }
        for (x, w) in nodes() {
            let u = mid + half * x;
            // A panel can be so thin that rounding puts a node on s = 0, where the density has no logarithm.
            if u <= -1.0 {
                continue;
            }
            let ln_s = u.ln_1p();
            let density = (ln_scale + df * (ln_s - u - u * u / 2.0) - ln_s).exp();
            total += w * half * density * norm_cdf(sign * (t * (1.0 + u) - delta));
        }
    }
    total.clamp(0.0, 1.0)
}

/// ln f(1) = ln 2 + a ln a − a − lnΓ(a), with a = df/2. For larger a the Stirling series is subtracted by hand, because
/// the large terms cancel.
fn ln_density_at_one(df: f64) -> f64 {
    let a = df / 2.0;
    let rest = if a < 20.0 {
        a * a.ln() - a - ln_gamma(a)
    } else {
        let i2 = 1.0 / (a * a);
        0.5 * (a / (2.0 * PI)).ln() - (1.0 / 12.0 - i2 * (1.0 / 360.0 - i2 * (1.0 / 1260.0 - i2 / 1680.0))) / a
    };
    std::f64::consts::LN_2 + rest
}

/// The nodes and weights of 16-point Gauss-Legendre quadrature on [−1, 1]: the roots of the Legendre polynomial P₁₆, by
/// Newton's method.
pub(crate) fn nodes() -> &'static [(f64, f64); 16] {
    static NODES: OnceLock<[(f64, f64); 16]> = OnceLock::new();
    NODES.get_or_init(|| {
        const N: usize = 16;
        std::array::from_fn(|i| {
            let mut x = (PI * (i as f64 + 0.75) / (N as f64 + 0.5)).cos();
            let mut slope = 0.0;
            for _ in 0..50 {
                let (mut before, mut p) = (1.0, x);
                for k in 2..=N {
                    let k = k as f64;
                    (before, p) = (p, ((2.0 * k - 1.0) * x * p - (k - 1.0) * before) / k);
                }
                slope = N as f64 * (x * p - before) / (x * x - 1.0);
                let step = p / slope;
                x -= step;
                if step.abs() < 1e-16 {
                    break;
                }
            }
            (x, 2.0 / ((1.0 - x * x) * slope * slope))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use prismqda_stats::dist::t_cdf;

    #[test]
    fn is_the_central_t_when_delta_is_zero() {
        for df in [1.0, 2.0, 3.0, 7.5, 30.0, 400.0, 1e5, 1e7] {
            for t in [-30.0, -2.0, -0.3, 0.0, 0.7, 1.96, 12.7, 600.0] {
                let (got, want) = (cdf(t, df, 0.0), t_cdf(t, df));
                assert!((got - want).abs() < 1e-11, "t {t} df {df}: {got} against {want}");
            }
        }
    }

    #[test]
    fn tails_add_to_one_and_mirror() {
        for df in [1.0, 4.0, 58.0, 9998.0] {
            for delta in [-3.0, 0.4, 2.8, 25.0] {
                for t in [-4.0, 0.0, 2.0, 24.0] {
                    assert!((cdf(t, df, delta) + sf(t, df, delta) - 1.0).abs() < 1e-11);
                    assert!((cdf(t, df, delta) - sf(-t, df, -delta)).abs() < 1e-13);
                }
            }
        }
    }

    /// Welch's test with a group of two has degrees of freedom a little above 1, where the density starts almost upright.
    /// The values are R's.
    #[test]
    fn small_fractional_degrees_of_freedom() {
        assert!((sf(6.40443268658759, 1.044880939317459, 0.777028963983689) - 0.104305816175538).abs() < 1e-10);
        assert!((cdf(-6.40443268658759, 1.044880939317459, 0.777028963983689) - 0.0142169192892622).abs() < 1e-10);
    }
}
