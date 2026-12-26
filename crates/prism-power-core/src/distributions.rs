//! The noncentral F and chi-square distributions, the exact distribution of a sample correlation, and the tails they
//! need. All are written from published definitions, and compared with R by output only.

use prismqda_stats::dist::{beta_inc_pair, chisq_quantile, chisq_sf, f_quantile, gamma_p, gamma_q, ln_beta, ln_gamma, norm_quantile, t_quantile};

use crate::noncentral_t::nodes;
use crate::solve::root;

/// The two tails of a distribution at one point, each computed as itself.
#[derive(Debug, Clone, Copy)]
pub struct Tails {
    pub cdf: f64,
    pub sf: f64,
}

/// The upper-tail critical value of Student's t.
pub fn t_critical(alpha: f64, df: f64) -> f64 {
    -t_quantile(alpha, df)
}

/// The upper-tail critical value of F, by way of the lower tail of its reciprocal so that a small α keeps its digits.
pub fn f_critical(alpha: f64, d1: f64, d2: f64) -> f64 {
    if alpha < 0.5 { 1.0 / f_quantile(alpha, d2, d1) } else { f_quantile(1.0 - alpha, d1, d2) }
}

/// The upper-tail critical value of chi-square.
pub fn chisq_critical(alpha: f64, df: f64) -> f64 {
    if alpha > 1e-6 {
        return chisq_quantile(1.0 - alpha, df);
    }
    let mut hi = df + 10.0;
    while chisq_sf(hi, df) > alpha {
        hi *= 2.0;
    }
    root(0.0, hi, |x| alpha.ln() - chisq_sf(x, df).ln())
}

/// Finds the x at which an upper tail that rises with x equals the normal's at `target`. As a z score the tail is close
/// to a straight line, so the search takes few steps. It starts around `near`, widening by `step`; with a `floor`, the
/// answer is the floor when the tail is already that large there.
pub fn tail_search(near: f64, step: f64, floor: Option<f64>, target: f64, tails: impl Fn(f64) -> Tails) -> f64 {
    let z = |x: f64| {
        let t = tails(x);
        let z = if t.sf < 0.5 { norm_quantile(t.sf) } else { -norm_quantile(t.cdf) };
        z.clamp(-30.0, 30.0) - target // a tail of 0 or 1 has no finite z
    };
    let (mut lo, mut hi, mut stride) = (near - 0.5 * step, near + 0.5 * step, step);
    while z(lo) > 0.0 {
        if let Some(floor) = floor.filter(|f| lo <= *f) {
            return floor;
        }
        hi = lo;
        lo = floor.map_or(lo - stride, |f| (lo - stride).max(f));
        stride *= 2.0;
    }
    while z(hi) < 0.0 {
        lo = hi;
        hi += stride;
        stride *= 2.0;
        if hi >= 1e12 {
            return hi; // no noncentrality is large enough: the statistic says next to nothing
        }
    }
    root(lo, hi, z)
}

/// Past this noncentrality it is worth asking first whether the answer is already certain: the number of terms grows with
/// √λ, and the CDF only falls as λ rises.
const LARGE: f64 = 1e5;

/// The Poisson(m) weights that matter, with the first index: everything outside is below about 1e-17.
fn poisson(m: f64) -> (u64, Vec<f64>) {
    if m <= 0.0 {
        return (0, vec![1.0]);
    }
    let reach = 10.0 * m.sqrt() + 30.0;
    let (first, last) = ((m - reach).max(0.0).floor() as u64, (m + reach).ceil() as u64);
    let mode = (m.floor() as u64).max(first);
    let mut w = vec![0.0; (last - first + 1) as usize];
    let at = |j: u64| (j - first) as usize;
    w[at(mode)] = 1.0;
    for j in mode + 1..=last {
        w[at(j)] = w[at(j - 1)] * m / j as f64;
    }
    for j in (first..mode).rev() {
        w[at(j)] = w[at(j + 1)] * (j + 1) as f64 / m;
    }
    let total: f64 = w.iter().sum();
    w.iter_mut().for_each(|v| *v /= total);
    (first, w)
}

/// Mixes central distributions over Poisson weights. Moving from index j to j + 1 lowers the central CDF by
/// step(j), so the CDFs are summed downward and the upper tails upward, adding positive terms each way. Each step is
/// `ratio`(j) times the one before it; they are worked out from the largest, near `peak`, so that none is lost.
fn mixture(first: u64, weights: &[f64], cdf_last: f64, sf_first: f64, peak: f64, ln_step: impl Fn(u64) -> f64, ratio: impl Fn(u64) -> f64) -> Tails {
    let mut steps = vec![0.0; weights.len()];
    let start = (peak - first as f64).clamp(0.0, (weights.len() - 1) as f64) as usize;
    steps[start] = ln_step(first + start as u64).exp();
    for i in start + 1..steps.len() {
        steps[i] = steps[i - 1] * ratio(first + i as u64);
    }
    for i in (0..start).rev() {
        steps[i] = steps[i + 1] / ratio(first + i as u64 + 1);
    }
    let (mut sf, mut upper) = (0.0, sf_first);
    for (w, step) in weights.iter().zip(&steps) {
        sf += w * upper;
        upper += step;
    }
    let (mut cdf, mut lower) = (0.0, cdf_last);
    for i in (0..weights.len()).rev() {
        cdf += weights[i] * lower;
        if i > 0 {
            lower += steps[i - 1];
        }
    }
    Tails { cdf: cdf.clamp(0.0, 1.0), sf: sf.clamp(0.0, 1.0) }
}

/// The noncentral F: a Poisson(λ/2) mixture of beta distributions of y = d₁x / (d₁x + d₂).
pub fn noncentral_f(x: f64, d1: f64, d2: f64, lambda: f64) -> Tails {
    if x <= 0.0 || (lambda > LARGE && noncentral_f(x, d1, d2, LARGE).cdf < 1e-17) {
        return Tails { cdf: 0.0, sf: 1.0 };
    }
    let (y, rest) = (d1 * x / (d1 * x + d2), d2 / (d1 * x + d2));
    let (first, w) = poisson(lambda / 2.0);
    let (a, b) = (|j: u64| d1 / 2.0 + j as f64, d2 / 2.0);
    let last = first + w.len() as u64 - 1;
    // I_y(a, b) − I_y(a + 1, b) = y^a (1 − y)^b / (a B(a, b))
    let ln_step = |j: u64| a(j) * y.ln() + b * rest.ln() - a(j).ln() - ln_beta(a(j), b);
    let ratio = |j: u64| y * (a(j) - 1.0 + b) / a(j);
    let peak = y * (b - 1.0) / rest - d1 / 2.0; // where the ratio is 1
    mixture(first, &w, beta_inc_pair(y, rest, a(last), b), beta_inc_pair(rest, y, b, a(first)), peak, ln_step, ratio)
}

/// The noncentral chi-square: a Poisson(λ/2) mixture of central chi-squares.
pub fn noncentral_chisq(x: f64, df: f64, lambda: f64) -> Tails {
    if x <= 0.0 || (lambda > LARGE && noncentral_chisq(x, df, LARGE).cdf < 1e-17) {
        return Tails { cdf: 0.0, sf: 1.0 };
    }
    let (first, w) = poisson(lambda / 2.0);
    let (a, h) = (|j: u64| df / 2.0 + j as f64, x / 2.0);
    let last = first + w.len() as u64 - 1;
    // P(a, h) − P(a + 1, h) = h^a e^(−h) / Γ(a + 1)
    let ln_step = |j: u64| a(j) * h.ln() - h - ln_gamma(a(j) + 1.0);
    mixture(first, &w, gamma_p(a(last), h), gamma_q(a(first), h), h - df / 2.0, ln_step, |j| h / a(j))
}

/// The tails of a sample correlation at `r`, for `n` pairs from a bivariate normal population with correlation `rho`.
///
/// Hotelling's (1953) density is proportional to
/// (1 − r²)^((n−4)/2) (1 − ρr)^(−(n−3/2)) ₂F₁(½, ½; n − ½; (1 + ρr)/2). It is integrated over z = atanh r, where its shape
/// is close to normal, and divided by its own total.
pub fn correlation_tails(r: f64, n: f64, rho: f64) -> Tails {
    let (at, center) = (r.atanh(), rho.atanh());
    let reach = 14.0 / (n - 1.0).sqrt() + 40.0 / (n - 2.0);
    let (lo, hi) = (center - reach, center + reach);
    let kernel = |z: f64| {
        let v = z.tanh();
        let rv = rho * v;
        // ln(1 − r²) = −2 ln cosh z, written so a large |z| doesn't overflow.
        let ln_cosh = z.abs() + (-2.0 * z.abs()).exp().ln_1p() - std::f64::consts::LN_2;
        (-(n - 2.0) * ln_cosh - (n - 1.5) * (-rv).ln_1p(), half_half(n - 0.5, (1.0 + rv) / 2.0))
    };
    let peak = kernel(center).0;
    let mass = |from: f64, to: f64| {
        if to <= from {
            return 0.0;
        }
        const PANELS: usize = 24;
        let h = (to - from) / PANELS as f64 / 2.0;
        let mut sum = 0.0;
        for i in 0..PANELS {
            let mid = from + h * (2 * i + 1) as f64;
            for (x, w) in nodes() {
                let (ln_k, f) = kernel(mid + h * x);
                sum += w * h * (ln_k - peak).exp() * f;
            }
        }
        sum
    };
    let cut = at.clamp(lo, hi);
    let (below, above) = (mass(lo, cut), mass(cut, hi));
    Tails { cdf: below / (below + above), sf: above / (below + above) }
}

/// ₂F₁(½, ½; c; x) for 0 <= x < 1, by its series.
fn half_half(c: f64, x: f64) -> f64 {
    let (mut term, mut sum) = (1.0, 1.0);
    for k in 0..5000 {
        let k = k as f64;
        term *= (0.5 + k) * (0.5 + k) / ((c + k) * (1.0 + k)) * x;
        sum += term;
        if term < 1e-17 * sum {
            break;
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;
    use prismqda_stats::dist::{f_cdf, t_cdf};

    #[test]
    fn central_cases_agree() {
        for (x, d1, d2) in [(0.3, 1.0, 5.0), (2.5, 3.0, 40.0), (1.01, 60.0, 90_000.0)] {
            assert!((noncentral_f(x, d1, d2, 0.0).cdf - f_cdf(x, d1, d2)).abs() < 1e-13);
        }
        // With ρ = 0, r √(n − 2) / √(1 − r²) is Student's t.
        for (r, n) in [(0.9, 4.0), (-0.2, 12.0), (0.05, 3000.0), (0.0005, 1e7)] {
            let t = r * ((n - 2.0) / (1.0 - r * r) as f64).sqrt();
            assert!((correlation_tails(r, n, 0.0).cdf - t_cdf(t, n - 2.0)).abs() < 1e-10, "{r} {n}");
        }
    }

    #[test]
    fn tails_add_to_one() {
        for lambda in [0.0, 1e-6, 0.5, 9.0, 300.0, 1e6] {
            for (x, d1, d2) in [(0.5, 1.0, 2.0), (3.0, 2.0, 57.0), (40.0, 7.0, 1e6)] {
                let f = noncentral_f(x, d1, d2, lambda);
                assert!((f.cdf + f.sf - 1.0).abs() < 1e-9, "F {x} {d1} {d2} {lambda}: {f:?}");
                let c = noncentral_chisq(x * d1, d1, lambda);
                assert!((c.cdf + c.sf - 1.0).abs() < 1e-9, "chi-square {x} {d1} {lambda}: {c:?}");
            }
        }
    }

    #[test]
    fn critical_values_return_their_alpha() {
        use prismqda_stats::dist::{f_sf, t_sf};
        for alpha in [1e-12, 1e-6, 0.001, 0.05, 0.3, 0.7] {
            for (d1, d2) in [(1.0, 1.0), (3.0, 20.0), (12.0, 1e6)] {
                for back in [f_sf(f_critical(alpha, d1, d2), d1, d2), chisq_sf(chisq_critical(alpha, d1), d1), t_sf(t_critical(alpha, d2), d2)] {
                    assert!((back / alpha - 1.0).abs() < 1e-7, "alpha {alpha} df {d1}, {d2}: {back}");
                }
            }
        }
    }
}
