# Runs the R code that Prism Power writes for its plans, and keeps the answers.  Rscript tools/r/rcode.R
# The tests then check that the app still writes this code, and that its own answers are the same.
dir <- tempfile(); dir.create(dir)
stopifnot(system2("cargo", c("run", "-q", "--release", "--example", "rcode", "--", dir)) == 0)
text <- function(x) paste0('"', gsub("\n", "\\\\n", gsub('"', '\\\\"', gsub("\\\\", "\\\\\\\\", x))), '"')
one <- function(file) {
  lines <- readLines(file); code <- paste0(paste(lines[-1], collapse = "\n"), "\n")
  room <- new.env(parent = globalenv()); took <- system.time(capture.output(eval(parse(text = code), room)))[["elapsed"]]
  a <- room$answer
  c(took, sprintf('  {"plan":%s,"answer":{%s},"code":%s}', lines[1], paste0('"', names(a), '":', format(a, digits = 13, scientific = FALSE, trim = TRUE), collapse = ","), text(code)))
}
files <- list.files(dir, full.names = TRUE)
done <- parallel::mclapply(files, function(f) tryCatch(one(f), error = function(e) stop(readLines(f, 1), ": ", conditionMessage(e))), mc.cores = 4, mc.preschedule = FALSE)
bad <- vapply(done, inherits, NA, "try-error"); if (any(bad)) stop(paste(unlist(done[bad]), collapse = ""))
writeLines(c("{", sprintf('"made_with": "%s",', R.version.string), '"cases": [', paste(vapply(done, `[`, "", 2), collapse = ",\n"), "]", "}"), "crates/prism-power-core/tests/fixtures/rcode.json")
cat(length(done), "plans; the slowest took", max(as.numeric(vapply(done, `[`, "", 1))), "seconds\n")
