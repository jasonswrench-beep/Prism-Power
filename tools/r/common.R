# Shared by the scripts that make the reference answers. Each script describes its tests with R's own functions, and
# this file asks each one the five questions. Only outputs are stored; no code or data is copied from R.
options(warn = 1)
quiet <- suppressWarnings # pt() and pbeta() warn that a far tail may have lost digits; six decimals are compared

second <- function(n1, ratio, least = 2) max(least, ceiling(n1 * ratio - 1e-9))
cases <- list()
add <- function(test, mode, input, expect) cases[[length(cases) + 1]] <<- list(test = test, mode = mode, input = input, expect = expect)

# The first whole number, counting up from `least`, for which ok() holds. With steady = TRUE, ok() is known to stay true,
# so the search can halve; without it every number is tried in turn.
first <- function(ok, least, steady = TRUE) {
  if (!steady) { n <- least; while (!ok(n)) n <- n + 1; return(n) }
  hi <- least; lo <- least - 1
  while (!ok(hi)) { lo <- hi; hi <- hi * 2 }
  while (hi - lo > 1) { mid <- floor((lo + hi) / 2); if (ok(mid)) hi <- mid else lo <- mid }
  hi
}
# Where f turns from negative to positive, by halving (some of these functions have steps).
turn <- function(f, lo, hi) { for (i in 1:60) { mid <- (lo + hi) / 2; if (f(mid) < 0) lo <- mid else hi <- mid }; (lo + hi) / 2 }

# test:    the name Prism Power uses
# power:   function(n, e, a, tails, x), n being c(n) or c(n1, n2) and x the test's own settings
# width:   function(n, e, level, x)
# sizes, effects, settings: what to try; `ratios` for two groups; `top` the largest effect for sensitivity
ask <- function(test, power, width, sizes, effects, settings = list(list()), tails = 1:2, ratios = NULL, least = function(x) 2,
                top = function(x) 12, null = function(x) 0, steady = TRUE, widths = c(.2, .5), planned = NULL,
                targets = c(.8, .95), alphas = c(.01, .05), plan_effects = effects, two_sided_effects = FALSE) {
  two <- !is.null(ratios)
  size <- function(n) if (two) list(n1 = n[1], n2 = n[2]) else list(n = n)
  pw <- function(...) quiet(power(...))
  tl <- function(t) if (is.null(t)) list() else list(tails = t)
  sides <- if (is.null(tails)) list(NULL) else as.list(tails)
  for (x in settings) for (t in sides) {
    for (a in c(.001, alphas, .1)) for (n in sizes) for (e in effects)
      if (all(n >= least(x))) add(test, "achieved", c(size(n), x, tl(t), list(effect = e, alpha = a)), list(power = pw(n, e, a, t, x)))
    for (a in alphas) for (target in targets) {
      for (e in plan_effects) for (r in if (two) ratios else 1) {
        make <- function(n) if (two) c(n, second(n, r, least(x))) else n
        n <- first(function(n) pw(make(n), e, a, t, x) >= target, least(x), steady)
        got <- make(n)
        add(test, "a_priori", c(x, tl(t), list(effect = e, alpha = a, power = target), if (two) list(ratio = r)),
            c(list(n1 = got[1]), if (two) list(n2 = got[2]), list(power = pw(got, e, a, t, x))))
      }
      for (n in sizes) if (all(n >= least(x)) && pw(n, top(x), a, t, x) > target) {
        e <- turn(function(e) pw(n, e, a, t, x) - target, null(x), top(x))
        below <- if (two_sided_effects) turn(function(e) target - pw(n, e, a, t, x), if (null(x) <= 0) -1 + 1e-12 else 1e-12, null(x))
        add(test, "sensitivity", c(size(n), x, tl(t), list(alpha = a, power = target)),
            c(list(effect = e), if (two_sided_effects && below > -1 + 1e-9 && pw(n, if (null(x) <= 0) -1 + 1e-12 else 1e-12, a, t, x) > target) list(effect_below = below)))
      }
    }
    for (n in sizes) for (e in effects) for (q in c(.5, 4)) if (all(n >= least(x))) {
      a <- turn(function(a) q * a - (1 - pw(n, e, a, t, x)), 1e-12, 1 - 1e-12)
      if (a > 1e-7) add(test, "criterion", c(size(n), x, tl(t), list(effect = e, beta_alpha = q)), list(alpha = a))
    }
  }
  for (x in settings) for (level in c(.9, .99)) for (w in widths) for (e in if (is.null(planned)) list(NULL) else as.list(planned)) for (r in if (two) ratios else 1) {
    make <- function(n) if (two) c(n, second(n, r, least(x))) else n
    n <- first(function(n) quiet(width(make(n), e, level, x)) <= w, least(x))
    got <- make(n)
    stopifnot(n == least(x) || quiet(width(make(n - 1), e, level, x)) > w, width(got, e, level, x) > 0)
    add(test, "precision", c(x, list(width = w, confidence = level), if (!is.null(e)) list(effect = e), if (two) list(ratio = r)),
        c(list(n1 = got[1]), if (two) list(n2 = got[2]), list(width = quiet(width(got, e, level, x)))))
  }
}

# Intervals for a noncentrality: the values that put the observed statistic at each tail.
t_ends <- function(t, df, level) sapply(c(1 + level, 1 - level) / 2, function(p) turn(function(d) p - pt(t, df, d), t - 38, min(t + 38, 37.5)))
lambda_ends <- function(cdf, level, most) sapply(c(1 + level, 1 - level) / 2, function(p) if (cdf(0) <= p) 0 else turn(function(l) p - cdf(l), 0, most))
wilson <- function(p, n, level) quiet(prop.test(n * p, n, conf.level = level, correct = FALSE)$conf.int)

write_cases <- function(name, packages) {
  show <- function(x) paste0("{", paste0('"', names(x), '":', vapply(x, function(v) if (is.character(v)) paste0('"', v, '"') else format(v, digits = 13, scientific = FALSE, trim = TRUE), ""), collapse = ","), "}")
  lines <- vapply(cases, function(k) sprintf('  {"test":"%s","mode":"%s","input":%s,"expect":%s}', k$test, k$mode, show(k$input), show(k$expect)), "")
  made <- paste(c(R.version.string, vapply(packages, function(p) paste(p, packageVersion(p)), "")), collapse = ", ")
  writeLines(c("{", sprintf('"made_with": "%s",', made), '"cases": [', paste(lines, collapse = ",\n"), "]", "}"),
             sprintf("crates/prism-power-core/tests/fixtures/%s.json", name))
  print(table(vapply(cases, `[[`, "", "test"), vapply(cases, `[[`, "", "mode")))
}

# SWEEP=1 runs the same definitions at random settings instead of the chosen ones (tools/r/sweep.R).
if (nzchar(Sys.getenv("SWEEP"))) source("tools/r/sweep.R")
