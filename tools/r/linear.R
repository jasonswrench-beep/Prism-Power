# Reference answers for ANOVA and regression, from pwr where it covers the design and from pf() and pt() elsewhere.
source("tools/r/common.R"); library(pwr)
# F is what the planned effect leads one to expect, (u + lambda) / u.
f_ends <- function(f2, N, u, v, level) lambda_ends(function(l) pf(1 + f2 * N / u, u, v, l), level, 4000)
f_width <- function(cells, df1) function(n, e, level, x) { N <- n * cells(x); l <- f_ends(e^2, N, df1(x), N - cells(x), level); abs(diff(sqrt(l / N))) }
groups <- function(x) x$groups
ask("anova_oneway", function(n, e, a, t, x) pwr.anova.test(k = x$groups, n = n, f = e, sig.level = a)$power, f_width(groups, function(x) x$groups - 1),
    sizes = c(2, 7, 52, 300), effects = c(.1, .25, .4, 1.2), settings = list(list(groups = 2), list(groups = 3), list(groups = 8)), tails = NULL, planned = c(.1, .4))
cells <- function(x) x$levels_a * x$levels_b * x$levels_c
df1 <- function(x) prod(sapply(strsplit(x$term, "")[[1]], function(k) x[[paste0("levels_", k)]] - 1))
ask("anova_factorial", function(n, e, a, t, x) { N <- n * cells(x); v <- N - cells(x); pf(qf(1 - a, df1(x), v), df1(x), v, N * e^2, lower.tail = FALSE) }, f_width(cells, df1),
    sizes = c(2, 11, 60), effects = c(.15, .4), tails = NULL, planned = .3,
    settings = list(list(levels_a = 2, levels_b = 2, levels_c = 1, term = "ab"), list(levels_a = 3, levels_b = 4, levels_c = 1, term = "b"), list(levels_a = 2, levels_b = 3, levels_c = 4, term = "abc"), list(levels_a = 2, levels_b = 3, levels_c = 4, term = "ac")))

r2_width <- function(u, f2) function(n, e, level, x) { l <- f_ends(f2(e, x), n, u(x), n - x$predictors - 1, level); abs(diff(l / (l + n))) }
least <- function(x) x$predictors + 2
whole <- function(e, x) e / (1 - e); part <- function(e, x) e / (1 - x$baseline - e)
ask("regression_r2", function(n, e, a, t, x) pwr.f2.test(u = x$predictors, v = n - x$predictors - 1, f2 = whole(e, x), sig.level = a)$power,
    r2_width(function(x) x$predictors, whole), sizes = c(8, 40, 250), effects = c(.02, .13, .5), settings = list(list(predictors = 1), list(predictors = 5), list(predictors = 12)),
    tails = NULL, least = least, top = function(x) .97, planned = c(.05, .4), widths = c(.15, .4))
ask("regression_increase", function(n, e, a, t, x) { v <- n - x$predictors - 1; pf(qf(1 - a, x$tested, v), x$tested, v, n * part(e, x), lower.tail = FALSE) },
    r2_width(function(x) x$tested, part), sizes = c(15, 90), effects = c(.03, .2), settings = list(list(predictors = 5, tested = 2, baseline = .3), list(predictors = 4, tested = 4, baseline = 0)),
    tails = NULL, least = least, top = function(x) (1 - x$baseline) * .97, planned = .1, widths = c(.15, .4))
ask("regression_coefficient", function(n, e, a, t, x) {
      v <- n - x$predictors - 1; d <- sqrt(n * part(e, x)); q <- qt(1 - a / t, v)
      pt(q, v, d, lower.tail = FALSE) + if (t == 2) pt(-q, v, d) else 0
    }, function(n, e, level, x) { v <- n - x$predictors - 1; f <- sqrt(part(e, x)); d <- t_ends(f * sqrt(v), v, level); abs(diff(d / sqrt(d^2 + n))) },
    sizes = c(15, 90), effects = c(.03, .2), settings = list(list(predictors = 1, baseline = 0), list(predictors = 6, baseline = .4)), least = least, top = function(x) (1 - x$baseline) * .9, planned = .1)
write_cases("linear", "pwr")
