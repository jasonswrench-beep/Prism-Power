# Reference answers for the t tests, from the pwr package and base R.  Rscript tools/r/means.R
source("tools/r/common.R"); library(pwr)
alt <- function(t) if (t == 2) "two.sided" else "greater"
one <- function(type) function(n, e, a, t, x) pwr.t.test(n = n, d = e, sig.level = a, type = type, alternative = alt(t))$power
one_width <- function(n, e, level, x) 2 * qt((1 + level) / 2, n - 1) / sqrt(n)
ask("t_one_sample", one("one.sample"), one_width, sizes = c(2, 3, 9, 34, 500), effects = c(.05, .3, .8, 2.5), plan_effects = c(.1, .35, .8, 2.5))
ask("t_paired", one("paired"), one_width, sizes = c(4, 27), effects = c(.4, 1.2))

ask("t_independent", function(n, e, a, t, x) pwr.t2n.test(n1 = n[1], n2 = n[2], d = e, sig.level = a, alternative = alt(t))$power,
    function(n, e, level, x) 2 * qt((1 + level) / 2, sum(n) - 2) * sqrt(sum(1 / n)),
    sizes = list(c(2, 2), c(2, 5), c(3, 3), c(12, 30), c(32, 32), c(64, 64), c(150, 50), c(50000, 50000)),
    effects = c(.01, .2, .5, .8, 2.5), plan_effects = c(.1, .35, .5, .8, 1.5, 4), ratios = c(.5, 1, 1.1, 3), widths = c(.1, .4, 1, 3, 8))

# Welch: d is in units of the root mean square of the SDs; the df are Satterthwaite's at the population SDs.
welch <- function(n, x) { s <- c(1, x$sd_ratio); v <- (s / sqrt(mean(s^2)))^2 / n; c(df = sum(v)^2 / sum(v^2 / (n - 1)), se = sqrt(sum(v))) }
ask("t_welch", function(n, e, a, t, x) {
      w <- welch(n, x); crit <- qt(1 - a / t, w[["df"]])
      pt(crit, w[["df"]], e / w[["se"]], lower.tail = FALSE) + if (t == 2) pt(-crit, w[["df"]], e / w[["se"]]) else 0
    }, function(n, e, level, x) { w <- welch(n, x); 2 * qt((1 + level) / 2, w[["df"]]) * w[["se"]] },
    sizes = list(c(5, 5), c(20, 60), c(60, 20)), effects = c(.2, .5, 1.1), settings = list(list(sd_ratio = .5), list(sd_ratio = 1), list(sd_ratio = 3)), ratios = c(1, 2.5))
write_cases("means", "pwr")
