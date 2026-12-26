# The release check: every test and question again, at settings drawn at random, so that agreement doesn't rest on the
# round numbers a person would choose.  SWEEP=1 Rscript tools/r/means.R  (and correlation.R, proportions.R, linear.R)
set.seed(20261226)
EACH <- 50 # settings for each test and question
between <- function(lo, hi) signif(exp(runif(1, log(lo), log(hi))), 3)
ask <- function(test, power, width, sizes, effects, settings = list(list()), tails = 1:2, ratios = NULL, least = function(x) 2,
                top = function(x) 12, null = function(x) 0, steady = TRUE, widths = c(.2, .5), planned = NULL,
                targets = c(.8, .95), alphas = c(.01, .05), plan_effects = effects, two_sided_effects = FALSE) {
  two <- !is.null(ratios)
  size <- function(n) if (two) list(n1 = n[1], n2 = n[2]) else list(n = n)
  pw <- function(...) quiet(power(...))
  most <- min(max(unlist(sizes)), 3000)
  each <- function(mode, one) {
    done <- 0; tries <- 0
    while (done < (if (steady) EACH else EACH / 2)) {
      tries <- tries + 1; if (tries > 4000) stop(test, " ", mode, ": too few of the random settings have an answer")
      x <- settings[[sample(length(settings), 1)]]
      # Proportions, correlations and ratios move off their round values; whole numbers stay whole.
      x <- lapply(x, function(v) if (is.numeric(v) && v != round(v)) round(v * runif(1, .8, 1.2), 3) else v)
      t <- if (is.null(tails)) NULL else sample(tails, 1)
      if (!is.null(one(x, t, if (is.null(t)) list() else list(tails = t)))) done <- done + 1
    }
  }
  sample_of <- function(x) { lo <- least(x); n <- round(exp(runif(if (two) 2 else 1, log(lo), log(max(most, lo + 5))))); n }
  effect <- function(from, x) { e <- round(runif(1, min(from), max(from)), 4); if (abs(e - null(x)) < .02 && null(x) != 0) NULL else e }
  each("achieved", function(x, t, s) {
    n <- sample_of(x); e <- effect(effects, x); a <- between(.0005, .2); if (is.null(e)) return(NULL)
    add(test, "achieved", c(size(n), x, s, list(effect = e, alpha = a)), list(power = pw(n, e, a, t, x)))
  })
  each("a_priori", function(x, t, s) {
    e <- effect(plan_effects, x); a <- between(.002, .15); target <- round(runif(1, .5, .97), 3); r <- if (two) round(runif(1, min(ratios), max(ratios)), 2) else 1
    if (is.null(e) || a >= target) return(NULL)
    if (null(x) != 0 && abs(e - null(x)) < .15) return(NULL) # exact tests try every size in turn, so R needs an effect in reach
    make <- function(n) if (two) c(n, second(n, r, least(x))) else n
    got <- make(first(function(n) pw(make(n), e, a, t, x) >= target, least(x), steady))
    add(test, "a_priori", c(x, s, list(effect = e, alpha = a, power = target), if (two) list(ratio = r)),
        c(list(n1 = got[1]), if (two) list(n2 = got[2]), list(power = pw(got, e, a, t, x))))
  })
  each("sensitivity", function(x, t, s) {
    n <- sample_of(x); a <- between(.002, .15); target <- round(runif(1, .5, .97), 3)
    if (pw(n, top(x), a, t, x) <= target) return(NULL)
    add(test, "sensitivity", c(size(n), x, s, list(alpha = a, power = target)), list(effect = turn(function(e) pw(n, e, a, t, x) - target, null(x), top(x))))
  })
  each("criterion", function(x, t, s) {
    n <- sample_of(x); e <- effect(effects, x); q <- between(.25, 8); if (is.null(e)) return(NULL)
    a <- turn(function(a) q * a - (1 - pw(n, e, a, t, x)), 1e-12, 1 - 1e-12); if (a < 1e-6) return(NULL)
    add(test, "criterion", c(size(n), x, s, list(effect = e, beta_alpha = q)), list(alpha = a))
  })
  each("precision", function(x, t, s) {
    level <- round(runif(1, .8, .995), 3); w <- round(runif(1, min(widths), min(max(widths), 1.5)), 3); r <- if (two) round(runif(1, min(ratios), max(ratios)), 2) else 1
    e <- if (!is.null(planned)) round(runif(1, min(planned), max(planned) + 1e-9), 4)
    make <- function(n) if (two) c(n, second(n, r, least(x))) else n
    got <- make(first(function(n) quiet(width(make(n), e, level, x)) <= w, least(x)))
    add(test, "precision", c(x, list(width = w, confidence = level), if (!is.null(e)) list(effect = e), if (two) list(ratio = r)),
        c(list(n1 = got[1]), if (two) list(n2 = got[2]), list(width = quiet(width(got, e, level, x)))))
  })
}
chosen <- write_cases
write_cases <- function(name, packages) chosen(paste0("sweep_", name), packages)
