# Standing rules for this repository

- Commit as `jasonswrench-beep <324576087+jasonswrench-beep@users.noreply.github.com>`.
- No `Co-Authored-By:` lines and no "Generated with Claude Code" lines in commits, pull requests or release notes.
- Every calculation is compared with R before it ships: a script in `tools/r` writes the reference answers, and a test
  requires six decimal places and identical sample sizes. Compare by output only. Never copy or port code from R or an R
  package; most are GPL, and this project is Apache 2.0.
- Don't use `f64::min` or `f64::max` to bound a result: they turn NaN into a believable number. Use `clamp`.
- The interface decides nothing: inputs are checked and answers calculated in `crates/prism-power-core`.
- Don't publish a release or a signed installer without the owner's word.
