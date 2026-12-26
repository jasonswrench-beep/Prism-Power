# Reference answers for the correlation tests, from base R.
source("tools/r/common.R")
# The exact distribution of r. For normal data r sqrt(n - 2) / sqrt(1 - r^2) is a noncentral t whose noncentrality is
# rho / sqrt(1 - rho^2) times a chi variable with n - 1 df, so R's pt() is averaged over that variable. (SuppDists has
# the distribution too, but its answers are good to only about four decimals: at rho = 0 it misses Student's t by that.)
tail_beyond <- function(q, n, rho, upper) {
  k <- rho / sqrt(1 - rho^2)
  inside <- function(v) quiet(pt(q, n - 2, k * v, lower.tail = !upper)) * 2 * v * dchisq(v^2, n - 1)
  mid <- sqrt(n - 1); ends <- c(max(0, mid - 8), mid, mid + 8)
  sum(sapply(1:2, function(i) integrate(inside, ends[i], ends[i + 1], rel.tol = 1e-10, abs.tol = 1e-12)$value))
}
ask("pearson", function(n, e, a, t, x) {
      q <- qt(1 - a / t, n - 2)
      tail_beyond(q, n, e, TRUE) + if (t == 2) tail_beyond(-q, n, e, FALSE) else 0
    }, function(n, e, level, x) if (n < 4) Inf else diff(tanh(atanh(e) + c(-1, 1) * qnorm((1 + level) / 2) / sqrt(n - 3))),
    sizes = c(4, 5, 12, 29, 84, 400), effects = c(.02, .1, .3, .5, .9), plan_effects = c(.1, .3, .5, .9), least = function(x) 4, top = function(x) .99, planned = c(0, .3, .8))
ask("point_biserial", function(n, e, a, t, x) {
      q <- qt(1 - a / t, n - 2); d <- e / sqrt(1 - e^2) * sqrt(n)
      pt(q, n - 2, d, lower.tail = FALSE) + if (t == 2) pt(-q, n - 2, d) else 0
    }, function(n, e, level, x) { d <- t_ends(e * sqrt((n - 2) / (1 - e^2)), n - 2, level); diff(d / sqrt(d^2 + n)) },
    sizes = c(6, 30, 130), effects = c(.1, .3, .6), least = function(x) 4, top = function(x) .95, planned = c(.1, .4))
ask("two_correlations", function(n, e, a, t, x) {
      z <- abs(atanh(e) - atanh(x$baseline)) / sqrt(sum(1 / (n - 3))); q <- qnorm(1 - a / t)
      pnorm(q, z, lower.tail = FALSE) + if (t == 2) pnorm(-q, z) else 0
    }, function(n, e, level, x) 2 * qnorm((1 + level) / 2) * sqrt(sum(1 / (n - 3))),
    sizes = list(c(10, 10), c(50, 90), c(300, 120)), effects = c(-.5, .15, .6), settings = list(list(baseline = 0), list(baseline = .3)), ratios = c(1, 2),
    least = function(x) 4, top = function(x) 1 - 1e-12, null = function(x) x$baseline, two_sided_effects = TRUE)
write_cases("correlation", NULL)
