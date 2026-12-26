# CLAUDE.md

This repo contains my solutions to some Advent of Code problems, written in Rust.

## Working rules

- **I solve the problems on my own.** While I'm working on a problem, don't give hints about the algorithm. Only answer questions about Rust syntax.
- **Faster solutions on request.** Once I've solved a problem, I may ask for a faster solution. Keep my code as it is and put yours in a `solve_input_claude()` function.
  - At the end of the day's `tests` module, add an ignored `timing` test that calls `crate::util::timing::compare("YYYY day DD", INPUT, solve_input, solve_input_claude)`.
  - For the first day of a new year, also add a `tests` module with a `timing_totals` test in that year's module in `src/lib.rs`, as for `year2026`.
- **I'm learning Rust.** When you see a smarter or more idiomatic way to write my code, suggest it.
- **No dependencies.** Use only the standard library: no external crates, in my code or in yours.
