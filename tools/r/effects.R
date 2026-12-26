# Reference answers for the effect size tools, worked out in base R by another route where there is one.
source("tools/r/common.R")
cases <- list()
tool <- function(name, values = list(), lists = list(), plan = NULL, fill, also = list()) cases[[length(cases) + 1]] <<- list(tool = name, values = values, lists = lists, plan = plan, fill = fill, also = also)
J <- function(df) exp(lgamma(df / 2) - log(sqrt(df / 2)) - lgamma((df - 1) / 2))
or_d <- function(d) exp(d * pi / sqrt(3))
of_d <- function(d, n = NULL) {
  a <- if (is.null(n)) 4 else sum(n)^2 / prod(n); r <- d / sqrt(d^2 + a)
  c(if (!is.null(n)) list(g = d * J(sum(n) - 2)), list(r = r, eta2 = r^2, f = sqrt(r^2 / (1 - r^2)), odds_ratio = or_d(d)))
}
of_r <- function(r) list(r2 = r^2, z = atanh(r), d = 2 * r / sqrt(1 - r^2))
of_f <- function(f) list(eta2 = f^2 / (1 + f^2), f2 = f^2)
# A sample with exactly this mean and SD, so that R's own tests and models do the arithmetic.
sample_with <- function(m, s, n) { z <- qnorm(ppoints(n)); m + s * (z - mean(z)) / sd(z) }

for (k in list(list(10, 2, 20, 11.5, 3, 30), list(5, 1, 2, 4, 1.5, 2), list(100, 15, 400, 103, 14, 90))) {
  names(k) <- c("m1", "sd1", "n1", "m2", "sd2", "n2"); n <- c(k$n1, k$n2)
  t <- t.test(sample_with(k$m2, k$sd2, k$n2), sample_with(k$m1, k$sd1, k$n1), var.equal = TRUE)$statistic[[1]]
  d <- t * sqrt(sum(1 / n))
  tool("d_from_means", k, fill = list(effect = d), also = of_d(d, n))
  tool("d_from_t", list(t = t, n1 = k$n1, n2 = k$n2), fill = list(effect = d), also = of_d(d, n))
  tool("d_from_g", list(g = d * J(sum(n) - 2), n1 = k$n1, n2 = k$n2), fill = list(effect = d), also = of_d(d, n))
  tool("welch_from_means", k[c("m1", "sd1", "m2", "sd2")], fill = list(sd_ratio = k$sd2 / k$sd1, effect = (k$m2 - k$m1) / sqrt(mean(c(k$sd1, k$sd2)^2))))
}
for (r in c(-.4, .1, .7)) {
  d <- 2 * r / sqrt(1 - r^2)
  tool("d_from_r", list(r = r), fill = list(effect = d), also = of_d(d))
  tool("r_from_d", list(d = d), fill = list(effect = r), also = of_r(r))
  tool("d_from_or", list(odds_ratio = or_d(d)), fill = list(effect = d), also = of_d(d))
  tool("d_from_eta2", list(eta2 = r^2), fill = list(effect = abs(d)), also = of_d(abs(d)))
  tool("r_from_r2", list(r2 = r^2), fill = list(effect = abs(r)), also = of_r(abs(r)))
  tool("r_from_t", list(t = r * sqrt(28 / (1 - r^2)), df = 28), fill = list(effect = r), also = of_r(r))
  tool("r2_from_r", list(r = r), fill = list(effect = r^2), also = list(f2 = r^2 / (1 - r^2)))
}
# Pairs: the variance of the differences, from a covariance matrix.
for (r in c(-.2, .5, .9)) {
  v <- matrix(c(4, r * 6, r * 6, 9), 2); sdd <- sqrt(drop(c(-1, 1) %*% v %*% c(-1, 1)))
  tool("dz_from_means", list(m1 = 10, sd1 = 2, m2 = 11, sd2 = 3, r = r), fill = list(effect = 1 / sdd))
  tool("dz_from_differences", list(mean = 1, sd = sdd), fill = list(effect = 1 / sdd))
  tool("dz_from_t", list(t = t.test(sample_with(1, sdd, 25))$statistic[[1]], n = 25), fill = list(effect = 1 / sdd))
  tool("d_from_mean", list(mean = 101, sd = sdd, compared = 100), fill = list(effect = 1 / sdd))
}
# Frequencies: chisq.test on a table, and its statistic turned back.
table3 <- matrix(c(30, 20, 10, 15, 25, 40), 2, byrow = TRUE); x <- quiet(chisq.test(table3))$statistic[[1]]; N <- sum(table3)
tool("w_from_chisq", list(chisq = x, n = N), fill = list(effect = sqrt(x / N)))
tool("w_from_v", list(v = .25, rows = 3, columns = 5), fill = list(rows = 3, columns = 5, effect = .25 * sqrt(2)))
for (k in list(list(c(25, 25, 25, 25), c(40, 30, 20, 10)), list(c(9, 3, 3, 1), c(.5, .25, .15, .1)), list(c(.5, .5), c(.6, .4)))) {
  big <- 1e6 * k[[2]] / sum(k[[2]])
  tool("w_from_proportions", lists = list(expected = k[[1]], planned = k[[2]]), fill = list(groups = length(k[[1]]), effect = sqrt(chisq.test(big, p = k[[1]] / sum(k[[1]]))$statistic[[1]] / 1e6)))
}
# ANOVA: from a model fitted to groups with exactly these means and SD.
for (k in list(list(c(10, 12, 15), 4, 20), list(c(1, 1.5), 1, 30), list(c(3, 5, 4, 8), 6, 11))) {
  y <- unlist(lapply(k[[1]], sample_with, s = k[[2]], n = k[[3]])); g <- factor(rep(seq_along(k[[1]]), each = k[[3]]))
  a <- anova(lm(y ~ g)); f <- sqrt(a$`Sum Sq`[1] / a$`Sum Sq`[2])
  tool("f_from_f", list(f_value = a$`F value`[1], df1 = a$Df[1], df2 = a$Df[2]), fill = list(effect = f), also = of_f(f))
  tool("f_from_eta2", list(eta2 = a$`Sum Sq`[1] / sum(a$`Sum Sq`)), fill = list(effect = f), also = of_f(f))
  tool("r2_from_f", list(f_value = a$`F value`[1], df1 = a$Df[1], df2 = a$Df[2]), fill = list(effect = summary(lm(y ~ g))$r.squared), also = list(f2 = f^2))
  p <- sqrt(a$`Sum Sq`[1] / length(y)) / k[[2]]
  tool("f_from_means", list(sd = k[[2]]), list(means = k[[1]]), fill = list(groups = length(k[[1]]), effect = p), also = of_f(p))
}
tool("f_from_d", list(d = -.5), fill = list(effect = .25), also = of_f(.25))
tool("r2_from_f2", list(f2 = .15), fill = list(effect = .15 / 1.15))
# Regression: a full and a smaller model of R's own data set, compared by anova() and by the coefficient's t.
full <- lm(mpg ~ wt + hp + qsec, mtcars); small <- lm(mpg ~ wt + hp, mtcars)
R <- summary(full)$r.squared; S <- summary(small)$r.squared; f2 <- (R - S) / (1 - R); both <- list(baseline = S, effect = R - S)
tool("increase_from_r2s", list(full = R, others = S), fill = both, also = list(f2 = f2, partial_r2 = (R - S) / (1 - S)))
tool("increase_from_f2", list(f2 = f2, full = R), fill = both, also = list(f2 = f2, partial_r2 = (R - S) / (1 - S)))
tool("increase_from_f", list(f_value = anova(small, full)$F[2], df1 = 1, df2 = 28, full = R), fill = both, also = list(f2 = f2))
tool("increase_from_t", list(t = coef(summary(full))["qsec", "t value"], df = 28, full = R), fill = both, also = list(f2 = f2))
# Proportions.
for (k in list(c(.3, .45), c(.8, .6), c(.05, .1))) {
  o <- (k[2] / (1 - k[2])) / (k[1] / (1 - k[1])); h <- 2 * asin(sqrt(k[2])) - 2 * asin(sqrt(k[1]))
  fill <- list(baseline = k[1], effect = k[2]); also <- list(difference = k[2] - k[1], odds_ratio = o, risk_ratio = k[2] / k[1], h = h)
  tool("p_from_or", list(baseline = k[1], odds_ratio = o), fill = fill, also = also)
  tool("p_from_rr", list(baseline = k[1], risk_ratio = k[2] / k[1]), fill = fill, also = also)
  tool("p_from_h", list(baseline = k[1], h = h), fill = fill, also = also)
}
tool("pairs_from_cells", list(one_way = .15, other_way = .05), fill = list(discordant = .2, effect = .75), also = list(difference = .1, odds_ratio = 3))
tool("pairs_from_or", list(odds_ratio = 3), fill = list(effect = .75))

# A cautious value: less by a share of its distance from no effect, or the near end of an interval.
plan <- function(test, ...) c(list(test = test, mode = "a_priori"), list(...))
tool("shrink", list(published = .6, shrink = .25), plan = plan("t_independent"), fill = list(effect = .45))
tool("shrink", list(published = -.4, shrink = .5), plan = plan("two_correlations", baseline = .2), fill = list(effect = -.1))
tool("shrink", list(published = .8, shrink = .5), plan = plan("mcnemar", discordant = .3), fill = list(effect = .65))
low <- function(cdf, level, most) turn(function(x) (1 + level) / 2 - cdf(x), 0, most)
for (level in c(.6, .95)) {
  for (k in list(list(.6, 40, 50), list(-1.2, 12, 9))) {
    t <- abs(k[[1]]) / sqrt(1 / k[[2]] + 1 / k[[3]]); df <- k[[2]] + k[[3]] - 2
    tool("lower_d", list(published = k[[1]], n1 = k[[2]], n2 = k[[3]], confidence = level), fill = list(effect = sign(k[[1]]) * low(function(x) pt(t, df, x), level, 37) * sqrt(1 / k[[2]] + 1 / k[[3]])))
    t <- abs(k[[1]]) * sqrt(k[[2]])
    tool("lower_dz", list(published = k[[1]], n = k[[2]], confidence = level), fill = list(effect = sign(k[[1]]) * low(function(x) pt(t, k[[2]] - 1, x), level, 37) / sqrt(k[[2]])))
  }
  # cor.test() on data with exactly this correlation.
  for (k in list(c(.35, 60), c(-.7, 15))) {
    a <- sample_with(0, 1, k[2]); b <- resid(lm(sin(seq_len(k[2])) ~ a)); y <- k[1] * a + sqrt(1 - k[1]^2) * b / sd(b)
    ends <- cor.test(a, y, conf.level = level)$conf.int
    tool("lower_r", list(published = k[1], n = k[2], confidence = level), fill = list(effect = if (k[1] > 0) ends[1] else ends[2]))
  }
  tool("lower_w", list(published = .4, n = 120, df = 3, confidence = level), fill = list(effect = sqrt(low(function(l) pchisq(.16 * 120, 3, l), level, 500) / 120)))
  for (k in list(c(.4, 90, 2, 87), c(.9, 24, 3, 16)))
    tool("lower_f", list(published = k[1], n = k[2], df1 = k[3], df2 = k[4], confidence = level), fill = list(effect = sqrt(low(function(l) pf(k[1]^2 * k[4] / k[3], k[3], k[4], l), level, 500) / k[2])))
  l <- low(function(l) pf(.3 / .7 * 74 / 5, 5, 74, l), level, 500)
  tool("lower_r2", list(published = .3, n = 80, predictors = 5, confidence = level), fill = list(effect = l / (l + 80)))
  tool("lower_p", list(published = .7, baseline = .5, n = 100, confidence = level), fill = list(baseline = .5, effect = wilson(.7, 100, level)[1]))
  tool("lower_p", list(published = .1, baseline = .3, n = 50, confidence = level), fill = list(baseline = .3, effect = wilson(.1, 50, level)[2]))
}

num <- function(v) format(v, digits = 13, scientific = FALSE, trim = TRUE)
show <- function(x) { x <- Filter(Negate(is.null), x); if (!length(x)) return("{}"); paste0("{", paste0('"', names(x), '":', vapply(x, function(v) if (is.character(v)) paste0('"', v, '"') else if (length(v) > 1) paste0("[", paste(num(v), collapse = ","), "]") else num(v), ""), collapse = ","), "}") }
lines <- vapply(cases, function(k) sprintf('  {"ask":{"tool":"%s","values":%s,"lists":%s,"plan":%s},"fill":%s,"also":%s}', k$tool, show(k$values), show(k$lists), if (is.null(k$plan)) "null" else show(k$plan), show(k$fill), show(k$also)), "")
writeLines(c("{", sprintf('"made_with": "%s",', R.version.string), '"cases": [', paste(lines, collapse = ",\n"), "]", "}"), "crates/prism-power-core/tests/fixtures/effects.json")
cat(length(cases), "cases\n")
