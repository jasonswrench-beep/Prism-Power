# Reference answers for the independent-samples t test, from R's pwr package and base R.
# Run from the repository's root:  Rscript tools/r/t_independent.R
# It writes crates/prism-power-core/tests/fixtures/t_independent.json. Only outputs are stored; nothing is copied from R.
suppressPackageStartupMessages(library(pwr))
options(warn = 1)

alt <- function(tails) if (tails == 2) "two.sided" else "greater"
# pt() warns that a far tail may have lost precision; the comparison is to six decimals.
power <- function(n1, n2, d, alpha, tails) suppressWarnings(
  pwr.t2n.test(n1 = n1, n2 = n2, d = d, sig.level = alpha, alternative = alt(tails))$power)
second <- function(n1, ratio) max(2, ceiling(n1 * ratio - 1e-9))

cases <- list()
add <- function(mode, input, expect) cases[[length(cases) + 1]] <<- list(mode = mode, input = input, expect = expect)

# Achieved power: small, unbalanced and large groups, tiny and huge effects, strict and loose alpha, both directions.
for (g in list(c(2, 2), c(2, 5), c(3, 3), c(10, 10), c(12, 30), c(64, 64), c(150, 50), c(1000, 1200), c(50000, 50000)))
  for (d in c(0.01, 0.2, 0.5, 0.8, 2.5)) for (a in c(.001, .05, .10)) for (tails in 1:2)
    add("achieved", list(n1 = g[1], n2 = g[2], d = d, alpha = a, tails = tails),
        list(power = power(g[1], g[2], d, a, tails)))

# A priori: the first sample size, counting up in R, that reaches the power.
for (d in c(0.1, 0.35, 0.5, 0.8, 1.5, 4)) for (pw in c(.80, .95)) for (tails in 1:2) for (ratio in c(0.5, 1, 1.1, 3))
  for (a in c(.01, .05)) {
    n1 <- 2
    guess <- floor((qnorm(1 - a / tails) + qnorm(pw))^2 / d^2 * (1 + 1 / ratio)) - 5
    if (guess > 2 && power(guess, second(guess, ratio), d, a, tails) < pw) n1 <- guess
    while (power(n1, second(n1, ratio), d, a, tails) < pw) n1 <- n1 + 1
    n2 <- second(n1, ratio)
    add("a_priori", list(d = d, power = pw, alpha = a, tails = tails, ratio = ratio),
        list(n1 = n1, n2 = n2, power = power(n1, n2, d, a, tails)))
  }

# Sensitivity: the effect at which R's power equals the one asked for.
for (g in list(c(4, 4), c(8, 20), c(30, 30), c(64, 64), c(400, 100))) for (pw in c(.80, .95)) for (tails in 1:2) for (a in c(.01, .05)) {
  d <- uniroot(function(d) power(g[1], g[2], d, a, tails) - pw, c(1e-6, 12), tol = 1e-12)$root
  add("sensitivity", list(n1 = g[1], n2 = g[2], power = pw, alpha = a, tails = tails), list(d = d))
}

# Criterion: the alpha at which beta / alpha is the ratio asked for.
for (g in list(c(5, 5), c(20, 20), c(20, 45), c(100, 100))) for (d in c(0.2, 0.5, 1)) for (q in c(0.5, 1, 4)) for (tails in 1:2) {
  a <- uniroot(function(a) q * a - (1 - power(g[1], g[2], d, a, tails)), c(1e-9, 1 - 1e-9), tol = 1e-13)$root
  add("criterion", list(n1 = g[1], n2 = g[2], d = d, beta_alpha = q, tails = tails), list(alpha = a))
}

# Precision: the first sample size whose interval for the mean difference, in SDs, is no wider than asked.
width <- function(n1, n2, level) 2 * qt((1 + level) / 2, n1 + n2 - 2) * sqrt(1 / n1 + 1 / n2)
for (w in c(0.1, 0.4, 1, 3, 8)) for (level in c(.90, .95, .99)) for (ratio in c(0.5, 1, 2.5)) {
  n1 <- 2
  while (width(n1, second(n1, ratio), level) > w) n1 <- n1 + 1
  n2 <- second(n1, ratio)
  add("precision", list(width = w, confidence = level, ratio = ratio), list(n1 = n1, n2 = n2, width = width(n1, n2, level)))
}

show <- function(x) paste0("{", paste0('"', names(x), '":', vapply(x, function(v) format(v, digits = 15, scientific = FALSE, trim = TRUE), ""), collapse = ","), "}")
lines <- vapply(cases, function(k) sprintf('  {"mode":"%s","input":%s,"expect":%s}', k$mode, show(k$input), show(k$expect)), "")
out <- c("{", sprintf('"made_with": "%s, pwr %s",', R.version.string, packageVersion("pwr")), '"cases": [', paste(lines, collapse = ",\n"), "]", "}")
writeLines(out, "crates/prism-power-core/tests/fixtures/t_independent.json")
cat(length(cases), "cases\n")
