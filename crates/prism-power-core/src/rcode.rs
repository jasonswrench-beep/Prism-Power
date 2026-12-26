//! R code that answers the same plan with nothing but base R, so that a result can be checked outside Prism Power.
//!
//! Every piece is written for this purpose. tools/r/rcode.R runs the code for a set of plans in R and keeps what it
//! prints; the tests compare that with the app's own answers.

use crate::error::FieldError;
use crate::request::{Adjustment, Mode, Reader, Request, Test};
use crate::solve::{analyze, no_effect};

struct Parts {
    name: &'static str,
    /// Settings as R assignments, before anything uses them.
    settings: Vec<(&'static str, String, &'static str)>,
    /// `power <- function(n, effect, alpha)`: n is one number, or both group sizes.
    power: &'static str,
    /// `width <- function(n, effect, confidence)`.
    width: &'static str,
    /// The smallest n (or first group) and whether power can step down as n grows.
    least: String,
    steps: bool,
}

/// A number as R should read it, with every digit the plan has.
fn num(v: Option<f64>) -> String {
    let v = v.unwrap_or(f64::NAN);
    if v == v.trunc() && v.abs() < 1e15 { format!("{v:.0}") } else { format!("{v}") }
}

const T_POWER: &str = "  crit <- qt(1 - alpha / tails, df)
  pt(crit, df, shift, lower.tail = FALSE) + if (tails == 2) pt(-crit, df, shift) else 0
}";
const Z_POWER: &str = "  crit <- qnorm(1 - alpha / tails)
  pnorm(crit, shift, lower.tail = FALSE) + if (tails == 2) pnorm(-crit, shift) else 0
}";
const F_POWER: &str = "  pf(qf(1 - alpha, df1, df2), df1, df2, N * f2, lower.tail = FALSE)
}";
/// The noncentralities that put a statistic at each end of an interval.
const ENDS: &str = "ends <- function(cdf, confidence, from, to) {
  sapply(c(1 + confidence, 1 - confidence) / 2, function(p) {
    if (cdf(from) <= p) return(from)
    uniroot(function(ncp) cdf(ncp) - p, c(from, to), tol = 1e-10)$root
  })
}
";
const WELCH: &str = "# Variances of the two means, in units where the average variance is 1
parts <- function(n) c(1, sd_ratio^2) / mean(c(1, sd_ratio^2)) / n
welch_df <- function(n) sum(parts(n))^2 / sum(parts(n)^2 / (n - 1))
";
const WILSON: &str = "wilson <- function(p, n, confidence) {
  z <- qnorm((1 + confidence) / 2)
  (p + z^2 / (2 * n) + c(-1, 1) * z * sqrt(p * (1 - p) / n + z^2 / (4 * n^2))) / (1 + z^2 / n)
}
";
const BINOMIAL: &str = "# The exact binomial test, with at most alpha / tails in each tail
binomial <- function(n, p0, p, alpha) {
  x <- 0:n
  high <- pbinom(x - 1, n, p0, lower.tail = FALSE) <= alpha / tails * (1 + 1e-9)
  low <- pbinom(x, n, p0) <= alpha / tails * (1 + 1e-9)
  reject <- if (tails == 2) high | low else if (p > p0) high else low
  sum(dbinom(x[reject], n, p))
}
";

fn parts(r: &Request) -> Parts {
    let mut p = Parts { name: "", settings: Vec::new(), power: "", width: "", least: "2".into(), steps: false };
    let baseline = |what| ("baseline", num(r.baseline), what);
    match r.test {
        Test::TOneSample | Test::TPaired => {
            p.name = if r.test == Test::TPaired { "Paired-samples t test" } else { "One-sample t test" };
            p.power = "power <- function(n, effect, alpha) {\n  df <- n - 1\n  shift <- abs(effect) * sqrt(n)\n{T}";
            p.width = "width <- function(n, effect, confidence) 2 * qt((1 + confidence) / 2, n - 1) / sqrt(n)";
        }
        Test::TIndependent => {
            p.name = "Independent-samples t test";
            p.power = "power <- function(n, effect, alpha) {\n  df <- sum(n) - 2\n  shift <- abs(effect) / sqrt(sum(1 / n))\n{T}";
            p.width = "width <- function(n, effect, confidence) 2 * qt((1 + confidence) / 2, sum(n) - 2) * sqrt(sum(1 / n))";
        }
        Test::TWelch => {
            p.name = "Welch's t test";
            p.settings.push(("sd_ratio", num(r.sd_ratio), "SD of group 2 / SD of group 1"));
            p.power = "{WELCH}power <- function(n, effect, alpha) {\n  df <- welch_df(n)\n  shift <- abs(effect) / sqrt(sum(parts(n)))\n{T}";
            p.width = "{WELCH}width <- function(n, effect, confidence) 2 * qt((1 + confidence) / 2, welch_df(n)) * sqrt(sum(parts(n)))";
        }
        Test::Pearson => {
            p.name = "Pearson correlation";
            p.least = "4".into();
            p.power = "# With normal data, t is noncentral with a noncentrality that depends on the spread of x in the sample,
# so R's noncentral t is averaged over that spread (a chi variable with n - 1 df)
beyond <- function(crit, n, rho, upper) {
  inside <- function(v) suppressWarnings(pt(crit, n - 2, v * rho / sqrt(1 - rho^2), lower.tail = !upper)) * 2 * v * dchisq(v^2, n - 1)
  mid <- sqrt(n - 1)
  integrate(inside, max(0, mid - 8), mid, rel.tol = 1e-10, abs.tol = 1e-12)$value + integrate(inside, mid, mid + 8, rel.tol = 1e-10, abs.tol = 1e-12)$value
}
power <- function(n, effect, alpha) {
  crit <- qt(1 - alpha / tails, n - 2)
  beyond(crit, n, abs(effect), TRUE) + if (tails == 2) beyond(-crit, n, abs(effect), FALSE) else 0
}";
            p.width = "width <- function(n, effect, confidence) diff(tanh(atanh(effect) + c(-1, 1) * qnorm((1 + confidence) / 2) / sqrt(n - 3)))";
        }
        Test::PointBiserial => {
            p.name = "Point-biserial correlation";
            p.least = "4".into();
            p.power = "power <- function(n, effect, alpha) {\n  df <- n - 2\n  shift <- abs(effect) / sqrt(1 - effect^2) * sqrt(n)\n{T}";
            p.width = "{ENDS}width <- function(n, effect, confidence) {
  t <- abs(effect) * sqrt((n - 2) / (1 - effect^2))
  ncp <- ends(function(ncp) pt(t, n - 2, ncp), confidence, t - 20, t + 20)
  diff(ncp / sqrt(ncp^2 + n))
}";
        }
        Test::TwoCorrelations => {
            p.name = "Two independent correlations";
            p.least = "4".into();
            p.settings.push(baseline("correlation in group 1"));
            p.power = "power <- function(n, effect, alpha) {\n  shift <- abs(atanh(effect) - atanh(baseline)) / sqrt(sum(1 / (n - 3)))\n{Z}";
            p.width = "width <- function(n, effect, confidence) 2 * qnorm((1 + confidence) / 2) * sqrt(sum(1 / (n - 3)))";
        }
        Test::OneProportion => {
            p.name = "One proportion (exact binomial test)";
            p.steps = true;
            p.settings.push(baseline("the proportion it is compared with"));
            p.power = "{BINOMIAL}power <- function(n, effect, alpha) binomial(n, baseline, effect, alpha)";
            p.width = "{WILSON}width <- function(n, effect, confidence) diff(wilson(effect, n, confidence))";
        }
        Test::TwoProportions | Test::Fisher => {
            p.settings.push(baseline("proportion in group 1"));
            p.width = "{WILSON}width <- function(n, effect, confidence) { # Newcombe's interval for the difference
  one <- wilson(baseline, n[1], confidence)
  two <- wilson(effect, n[2], confidence)
  sqrt((baseline - one[1])^2 + (two[2] - effect)^2) + sqrt((one[2] - baseline)^2 + (effect - two[1])^2)
}";
            if r.test == Test::TwoProportions {
                p.name = "Two proportions (normal approximation)";
                p.power = "power <- function(n, effect, alpha) {\n  shift <- abs(2 * asin(sqrt(effect)) - 2 * asin(sqrt(baseline))) / sqrt(sum(1 / n))\n{Z}";
            } else {
                p.name = "Two proportions (Fisher's exact test)";
                p.steps = true;
                p.power = "# For each total number of successes m, find which results the test rejects, and add up their chances
power <- function(n, effect, alpha) {
  sum(sapply(0:sum(n), function(m) {
    x <- max(0, m - n[1]):min(m, n[2]) # successes in group 2
    null <- dhyper(x, n[2], n[1], m)
    if (tails == 1) {
      p <- if (effect > baseline) rev(cumsum(rev(null))) else cumsum(null)
    } else {
      size <- order(null)
      total <- cumsum(null[size])
      p <- total[findInterval(null * (1 + 1e-7), null[size])]
    }
    sum((dbinom(x, n[2], effect) * dbinom(m - x, n[1], baseline))[p <= alpha * (1 + 1e-9)])
  }))
}";
            }
        }
        Test::Mcnemar => {
            p.name = "Paired proportions (McNemar's exact test)";
            p.steps = true;
            p.settings.push(("discordant", num(r.discordant), "proportion of pairs that change"));
            p.power = "{BINOMIAL}# Averaged over how many of the pairs change
power <- function(n, effect, alpha) {
  chance <- dbinom(0:n, n, discordant)
  m <- (0:n)[chance > 1e-14]
  sum(chance[m + 1] * sapply(m, binomial, p0 = .5, p = effect, alpha = alpha))
}";
            p.width = "width <- function(n, effect, confidence) {
  difference <- discordant * (2 * effect - 1)
  2 * qnorm((1 + confidence) / 2) * sqrt((discordant - difference^2) / n)
}";
        }
        Test::ChisqFit | Test::ChisqIndependence => {
            if r.test == Test::ChisqFit {
                p.name = "Chi-square goodness of fit";
                p.settings.push(("df", num(r.groups.map(|k| k - 1.0)), "categories - 1"));
            } else {
                p.name = "Chi-square test of independence";
                p.settings.push(("df", num(r.rows.zip(r.columns).map(|(a, b)| (a - 1.0) * (b - 1.0))), "(rows - 1) * (columns - 1)"));
            }
            p.power = "power <- function(n, effect, alpha) pchisq(qchisq(1 - alpha, df), df, n * effect^2, lower.tail = FALSE)";
            p.width = "{ENDS}width <- function(n, effect, confidence) {
  ncp <- n * effect^2
  expected <- df + ncp
  diff(sqrt(ends(function(ncp) pchisq(expected, df, ncp), confidence, 0, ncp + 20 * sqrt(ncp + df) + 100) / n))
}";
        }
        Test::AnovaOneway | Test::AnovaFactorial => {
            if r.test == Test::AnovaOneway {
                p.name = "One-way ANOVA";
                p.settings.push(("cells", num(r.groups), "groups"));
                p.settings.push(("df1", num(r.groups.map(|k| k - 1.0)), "groups - 1"));
            } else {
                p.name = "Factorial ANOVA";
                let levels = [('a', r.levels_a), ('b', r.levels_b), ('c', r.levels_c)].map(|(k, l)| (k, l.unwrap_or(1.0)));
                let term = r.term.as_deref().unwrap_or("");
                p.settings.push(("cells", num(Some(levels.iter().map(|l| l.1).product())), "levels of A * levels of B * levels of C"));
                p.settings.push(("df1", num(Some(levels.iter().filter(|l| term.contains(l.0)).map(|l| l.1 - 1.0).product())), "for the planned effect: levels - 1, multiplied together"));
            }
            p.power = "# n is the size of each group (or cell)\npower <- function(n, effect, alpha) {\n  N <- n * cells\n  df2 <- N - cells\n  f2 <- effect^2\n{F}";
            p.width = "{ENDS}width <- function(n, effect, confidence) {
  N <- n * cells
  ncp <- N * effect^2
  expected <- 1 + ncp / df1
  diff(sqrt(ends(function(ncp) pf(expected, df1, N - cells, ncp), confidence, 0, ncp + 30 * sqrt(ncp + df1) + 200) / N))
}";
        }
        Test::RegressionR2 | Test::RegressionIncrease | Test::RegressionCoefficient => {
            p.least = num(r.predictors.map(|k| k + 2.0));
            p.settings.push(("predictors", num(r.predictors), "in the full model"));
            let whole = r.test == Test::RegressionR2;
            p.settings.push(("others", if whole { "0".into() } else { num(r.baseline) }, "R squared of the other predictors"));
            if r.test == Test::RegressionCoefficient {
                p.name = "Multiple regression: one predictor";
                p.power = "f2 <- function(effect) effect / (1 - others - effect)\npower <- function(n, effect, alpha) {\n  df <- n - predictors - 1\n  shift <- sqrt(n * f2(effect))\n{T}";
                p.width = "{ENDS}f2 <- function(effect) effect / (1 - others - effect)
width <- function(n, effect, confidence) { # for the partial correlation
  df <- n - predictors - 1
  t <- sqrt(f2(effect) * df)
  ncp <- ends(function(ncp) pt(t, df, ncp), confidence, t - 20, t + 20)
  diff(ncp / sqrt(ncp^2 + n))
}";
            } else {
                p.name = if whole { "Multiple regression: whole model" } else { "Multiple regression: increase in R squared" };
                p.settings.push(("df1", num(if whole { r.predictors } else { r.tested }), "predictors tested"));
                p.power = "power <- function(n, effect, alpha) {\n  N <- n\n  df2 <- n - predictors - 1\n  f2 <- effect / (1 - others - effect)\n{F}";
                p.width = "{ENDS}width <- function(n, effect, confidence) {
  ncp <- n * effect / (1 - others - effect)
  expected <- 1 + ncp / df1
  both <- ends(function(ncp) pf(expected, df1, n - predictors - 1, ncp), confidence, 0, ncp + 30 * sqrt(ncp + df1) + 200)
  diff(both / (both + n))
}";
            }
        }
    }
    p
}

/// The code for a plan, ready to run. It ends by printing `answer`.
pub fn code(r: &Request) -> Result<String, Vec<FieldError>> {
    let plan = analyze(r, false)?;
    let p = parts(r);
    let null = no_effect(r, &mut Reader(Vec::new()));
    let mode = match r.mode {
        Mode::APriori => "sample size",
        Mode::Achieved => "power",
        Mode::Sensitivity => "smallest detectable effect",
        Mode::Criterion => "alpha that balances the two kinds of error",
        Mode::Precision => "sample size for an interval of a chosen width",
    };
    let mut out = format!("# {}: {mode}\n# Written by Prism Power {}. It needs only R itself, no packages.\n\n", p.name, crate::VERSION);
    let mut set = |name: &str, value: String, note: &str| {
        out.push_str(&format!("{name} <- {value}{}{note}\n", if note.is_empty() { "" } else { " # " }));
    };
    for (name, value, note) in &p.settings {
        set(name, value.clone(), note);
    }
    let precision = r.mode == Mode::Precision;
    let tailed = p.power.contains("{T}") || p.power.contains("{Z}") || p.power.contains("tails") || p.power.contains("{BINOMIAL}");
    if tailed && !precision {
        set("tails", r.tails.unwrap_or(2).to_string(), "");
    }
    if r.mode != Mode::Sensitivity {
        set("effect", num(plan.effect.or(Some(null))), if plan.effect.is_none() { "the width doesn't depend on it" } else { "" });
    }
    if matches!(r.mode, Mode::APriori | Mode::Achieved | Mode::Sensitivity) {
        let m = num(r.comparisons);
        match r.adjustment {
            Some(Adjustment::Bonferroni) => set("alpha", format!("{} / {m}", num(r.alpha)), "Bonferroni: shared among the tests"),
            Some(Adjustment::Sidak) => set("alpha", format!("1 - (1 - {})^(1 / {m})", num(r.alpha)), "Sidak: shared among the tests"),
            _ => set("alpha", num(r.alpha), ""),
        }
    }
    if matches!(r.mode, Mode::APriori | Mode::Sensitivity) {
        set("target", num(r.power), "the power wanted");
    }
    if precision {
        set("target", num(r.width), "the width wanted");
        set("confidence", num(r.confidence), "");
    }
    let two = plan.n2.is_some();
    let searching = matches!(r.mode, Mode::APriori | Mode::Precision);
    if searching && two {
        set("ratio", num(r.ratio), "group 2 size / group 1 size");
    }
    if !searching {
        set("n", match plan.n2 { Some(n2) => format!("c({}, {n2})", plan.n1), None => plan.n1.to_string() }, if two { "group 1, group 2" } else { "" });
    }
    if r.mode == Mode::Criterion {
        set("q", num(r.beta_alpha), "beta / alpha");
    }

    let body = if precision { p.width } else { p.power };
    let body = body.replace("{T}", T_POWER).replace("{Z}", Z_POWER).replace("{F}", F_POWER).replace("{ENDS}", ENDS).replace("{WILSON}", WILSON).replace("{WELCH}", WELCH).replace("{BINOMIAL}", BINOMIAL);
    out.push_str(&format!("\n{body}\n\n"));

    let sizes = if two { format!("sizes <- function(n) c(n, max({}, ceiling(n * ratio - 1e-9)))\n", p.least) } else { "sizes <- function(n) n\n".into() };
    let show = if two { "n1 = sizes(n)[1], n2 = sizes(n)[2]" } else { "n1 = n" };
    let enough = if precision { "width(sizes(n), effect, confidence) <= target" } else { "power(sizes(n), effect, alpha) >= target" };
    let got = if precision { "width = width(sizes(n), effect, confidence)" } else { "power = power(sizes(n), effect, alpha)" };
    if searching {
        out.push_str(&sizes);
        out.push_str(&format!("enough <- function(n) {enough}\n\n"));
        if p.steps && !precision {
            let from = plan.n1.saturating_sub(12).max(2);
            out.push_str(&format!(
                "# This test counts whole people, so power moves up and down in small steps as n grows.\n# These are the sizes up to the answer; the first that is enough is the plan.\nnearby <- {from}:{}\nprint(data.frame(n = nearby, power = sapply(nearby, function(n) power(sizes(n), effect, alpha))))\nn <- nearby[sapply(nearby, enough)][1]\n",
                plan.n1
            ));
        } else {
            out.push_str(&format!("# Double n until it is enough, then halve the gap until the smallest is found\nhigh <- {0}\nlow <- high - 1\nwhile (!enough(high)) {{ low <- high; high <- 2 * high }}\nwhile (high - low > 1) {{\n  mid <- floor((low + high) / 2)\n  if (enough(mid)) high <- mid else low <- mid\n}}\nn <- high\n", p.least));
        }
        out.push_str(&format!("answer <- c({show}, {got})\n"));
        if let Some(more) = plan.recruit {
            let each = if plan.cells > 1 { "in each group or cell" } else { "" };
            out.push_str(&format!("\ndropout <- {}\nrecruit <- ceiling(sizes(n) / (1 - dropout) - 1e-9) # {} {each}\nanswer <- c(answer, recruit = {})\n", num(r.dropout), if more.n2.is_some() { "group 1, group 2" } else { "to end with enough" }, if plan.cells > 1 { "recruit * cells" } else { "sum(recruit)" }).replace(" \n", "\n"));
        }
    } else {
        out.push_str(&match r.mode {
            Mode::Achieved => "answer <- c(power = power(n, effect, alpha))\n".to_string(),
            Mode::Sensitivity => {
                let search = |end: f64| {
                    let (lo, hi) = if end < null { (end, null) } else { (null, end) };
                    format!("uniroot(function(effect) power(n, effect, alpha) - target, c({}, {}), tol = 1e-10)$root", num(Some(lo)), num(Some(hi)))
                };
                // The search ends a little past the answer: R's noncentral distributions fail far beyond it.
                // The end is rounded, because its last digits differ between operating systems.
                let rounded = |x: f64, places: f64| (x * places).round() / places;
                let past = |e: f64, top: f64| {
                    let beyond = null + (e - null) * 1.5;
                    if (beyond - null).abs() < (top - null).abs() { rounded(beyond, 1e4) } else { rounded(e + (top - e) * 0.999, 1e12) }
                };
                let effect = plan.effect.unwrap_or(null);
                let (top, bottom) = crate::solve::effect_ends(r);
                let mut found = format!("effect = {}", search(past(effect, if effect < null { bottom } else { top })));
                if let Some(below) = plan.effect_below {
                    found.push_str(&format!(",\n            effect_below = {}", search(past(below, bottom))));
                }
                format!("answer <- c({found})\n")
            }
            _ => format!("# As alpha rises beta falls, so there is one alpha where beta = q * alpha\nalpha <- uniroot(function(alpha) q * alpha - (1 - power(n, effect, alpha)), c(1e-12, 1 - 1e-12), tol = 1e-14)$root\n{}answer <- c(alpha = alpha, beta = 1 - power(n, effect, alpha))\n", if p.steps { "# This test counts whole people, so beta moves in jumps. Stay just below the jump, where beta is the larger\nalpha <- alpha * (1 - 1e-8)\n" } else { "" }),
        });
    }
    out.push_str("print(answer, digits = 7)\n");
    Ok(out)
}
