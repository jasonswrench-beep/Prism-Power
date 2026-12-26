# Reference answers for the tests of proportions and frequencies, from pwr, fisher.test, prop.test and base R.
source("tools/r/common.R"); library(pwr)
base <- function(...) lapply(c(...), function(p) list(baseline = p))
# A chance that equals its limit exactly, such as .1^2 = .01, counts as within it, whatever its last digits.
within_limit <- function(chance, limit) chance <= limit * (1 + 1e-9)
# The exact binomial test with at most alpha / tails in a tail, by looking at every possible count.
binomial <- function(n, null, e, a, t) {
  k <- 0:n; up <- pbinom(k - 1, n, null, lower.tail = FALSE); down <- pbinom(k, n, null)
  out <- if (t == 2) within_limit(up, a / 2) | within_limit(down, a / 2) else within_limit(if (e >= null) up else down, a)
  sum(dbinom(k, n, e)[out])
}
ask("one_proportion", function(n, e, a, t, x) binomial(n, x$baseline, e, a, t), function(n, e, level, x) diff(wilson(e, n, level)),
    sizes = c(5, 20, 47, 300), effects = c(.35, .7), plan_effects = c(.35, .7, .9), settings = base(.1, .5), top = function(x) 1 - 1e-12, null = function(x) x$baseline,
    steady = FALSE, planned = c(.05, .5), widths = c(.1, .3), two_sided_effects = TRUE)
newcombe <- function(n, e, level, x) {
  i <- wilson(x$baseline, n[1], level); j <- wilson(e, n[2], level)
  sqrt((x$baseline - i[1])^2 + (j[2] - e)^2) + sqrt((i[2] - x$baseline)^2 + (e - j[1])^2)
}
ask("two_proportions", function(n, e, a, t, x) pwr.2p2n.test(h = abs(ES.h(e, x$baseline)), n1 = n[1], n2 = n[2], sig.level = a, alternative = if (t == 2) "two.sided" else "greater")$power,
    newcombe, sizes = list(c(10, 10), c(40, 90), c(400, 400)), effects = c(.15, .42, .8), settings = base(.1, .5), ratios = c(1, 2), top = function(x) 1 - 1e-12,
    null = function(x) x$baseline, planned = c(.2, .6), widths = c(.1, .3), two_sided_effects = TRUE)
ask("mcnemar", function(n, e, a, t, x) sum(sapply(0:n, function(m) dbinom(m, n, x$discordant) * binomial(m, .5, e, a, t))),
    function(n, e, level, x) { b <- x$discordant * e; c <- x$discordant - b; 2 * qnorm((1 + level) / 2) * sqrt((b + c - (b - c)^2) / n) },
    sizes = c(12, 60), effects = c(.3, .75), plan_effects = .8, settings = list(list(discordant = .4), list(discordant = 1)), top = function(x) 1 - 1e-12, null = function(x) .5,
    steady = FALSE, planned = .7, widths = c(.1, .3), two_sided_effects = TRUE)

# Fisher's exact test: every table's p value from fisher.test itself (kept, since the same tables come up again).
seen <- new.env()
p_values <- function(n, side) {
  key <- paste(n[1], n[2], side)
  if (is.null(seen[[key]])) seen[[key]] <- outer(0:n[2], 0:n[1], Vectorize(function(y, x) fisher.test(matrix(c(y, n[2] - y, x, n[1] - x), 2), alternative = side, conf.int = FALSE)$p.value))
  seen[[key]]
}
ask("fisher", function(n, e, a, t, x) {
      side <- if (t == 2) "two.sided" else if (e >= x$baseline) "greater" else "less"
      sum(outer(dbinom(0:n[2], n[2], e), dbinom(0:n[1], n[1], x$baseline))[within_limit(p_values(n, side), a)])
    }, newcombe, sizes = list(c(5, 5), c(12, 20), c(25, 25)), effects = c(.1, .85), plan_effects = .9, settings = base(.2, .45), ratios = c(1, 1.5),
    top = function(x) 1 - 1e-12, null = function(x) x$baseline, steady = FALSE, planned = c(.2, .6), widths = c(.1, .3), alphas = .05, targets = .8, two_sided_effects = TRUE)

# The statistic is what the planned effect leads one to expect, df + lambda.
chisq_width <- function(df) function(n, e, level, x) { l <- lambda_ends(function(l) pchisq(df(x) + n * e^2, df(x), l), level, 4000); diff(rev(sqrt(l / n))) * -1 }
fit <- function(x) x$groups - 1; independence <- function(x) (x$rows - 1) * (x$columns - 1)
chisq_power <- function(df) function(n, e, a, t, x) pwr.chisq.test(w = e, N = n, df = df(x), sig.level = a)$power
ask("chisq_fit", chisq_power(fit), chisq_width(fit), sizes = c(8, 90, 700), effects = c(.1, .3, .7), settings = list(list(groups = 2), list(groups = 6)), tails = NULL, top = function(x) 5, planned = c(.1, .4))
ask("chisq_independence", chisq_power(independence), chisq_width(independence), sizes = c(20, 250), effects = c(.1, .5), settings = list(list(rows = 2, columns = 2), list(rows = 4, columns = 5)), tails = NULL, top = function(x) 5, planned = .3)
write_cases("proportions", "pwr")
