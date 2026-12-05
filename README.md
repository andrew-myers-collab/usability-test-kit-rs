# usability-test-kit-rs

[![ci](https://github.com/andrew-myers-collab/usability-test-kit-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/andrew-myers-collab/usability-test-kit-rs/actions/workflows/ci.yml)

A Rust port of the Python project `usability-test-kit`, with the same rules, rule IDs, rounding and exit codes.

After a small usability test, System Usability Scale (SUS) sheets and task logs are often scored by hand, with reversed items scored wrongly and no confidence intervals for 5 to 20 participants. This tool reads SUS answers and task results from CSV, scores SUS with the published method, summarizes task success and task time with small-sample intervals, and writes a short text or Markdown report. It scores data. It does not make a usability engineering file compliant, and it makes no claim of conformity to IEC 62366-1 or ISO 9241-11.

## Quick start

```
cargo run --quiet -- demo
cargo run --quiet -- report --sus samples/sus.csv --tasks samples/tasks.csv
cargo test
```

Other commands: `score --sus F [--benchmark 68] [--format text|csv|json] [--out FILE]`, `tasks --tasks F [--times success|all] [--format ...] [--out FILE]`, `check --sus F [--tasks F]`, `report --sus F --tasks F [--title T] [--benchmark 68] [--out FILE]`. Options take `--name value` or `--name=value`. Exit codes: 0 no error findings, 1 one or more error findings (output is still printed, bad rows are left out), 2 usage or file error. Rust stable, edition 2021, no crates.

File formats: SUS CSV `participant,q1..q10` (integers 1 to 5, blank = not answered); tasks CSV `participant,task,success,time_s` (`success` 1 or 0, time in seconds or blank).

## SUS scoring (Brooke 1996)

| Item | Rule |
|---|---|
| q1, q3, q5, q7, q9 | response - 1 |
| q2, q4, q6, q8, q10 | 5 - response |
| Participant score | 2.5 x sum of the 10 values, range 0 to 100 |

A sheet with any blank item is not scored and is left out of the study figures.

## Statistics

- Study SUS: mean, sample SD (n - 1), 95% CI = mean +/- t x SD / sqrt(n). With n = 1, SD and CI are `n/a`.
- Task success: printed rate is x/n. The 95% interval is adjusted Wald (Sauro and Lewis; Agresti and Coull): p_adj = (x + z^2/2) / (n + z^2), z = 1.96, clipped to 0..1.
- Task time: geometric mean = exp(mean of ln times); 95% CI = exp(m +/- t x s / sqrt(k)) on the log times; the median is also shown.
- t values: a built-in table of t(0.975, df) for df 1 to 30 (3 decimals), and 1.960 for df above 30. Above 30 the table value is a normal approximation.
- Benchmark wording compares the study mean with the benchmark (`mean above`, `mean below`; `CI includes benchmark` when the mean equals it). The Markdown Summary also states when the 95% CI includes the benchmark.

## Data checks

| ID | Severity | Condition |
|---|---|---|
| SUS001 | error | response not an integer 1..5 |
| SUS002 | error | one or more blank items (sheet not scored) |
| SUS003 | error | duplicate participant ID in the SUS file |
| SUS010 | warning | all 10 answers the same value |
| SUS011 | warning | fewer than 5 scored sheets |
| TSK001 | error | `success` not 0 or 1 |
| TSK002 | error | `time_s` not a number > 0 |
| TSK003 | error | same participant and task more than once |
| TSK010 | warning | participant in only one of the two files |
| TSK011 | info | time more than 3 x the task geometric mean (reported, not removed) |

`samples/defects/` holds files with planted defects. `check` on them exits 1.

## Sample output

Output of `cargo run --quiet -- demo`. This text is the golden file `golden/clean/out_report.md`, made by the original; the test `demo_binary_exits0_and_prints_summary` asserts that the port prints the same text.

```
# Usability test report

## Summary

- SUS mean 75.0 (95% CI 61.4..88.6), n 8. Benchmark 68.0: mean above.
- The 95% CI includes the benchmark, so the data do not separate the mean from it.
- Best task by success: T1 (7/8, 87.5%).
- Worst task by success: T4 (3/8, 37.5%).

## SUS

| Participant | SUS |
|---|---|
| DEMO-P01 | 75.0 |
| DEMO-P02 | 100.0 |
| DEMO-P03 | 50.0 |
| DEMO-P04 | 82.5 |
| DEMO-P05 | 67.5 |
| DEMO-P06 | 87.5 |
| DEMO-P07 | 57.5 |
| DEMO-P08 | 80.0 |

Study (n 8):

    mean 75.0  sd 16.3  95% CI 61.4..88.6

## Tasks

    T1  success 7/8 87.5%  95% CI 50.8%..99.9%  time geo 92.6 s  95% CI 69.8..122.8  median 90.0  n_time 7
    T2  success 7/8 87.5%  95% CI 50.8%..99.9%  time geo 54.1 s  95% CI 44.9..65.1  median 55.0  n_time 7
    T3  success 6/8 75.0%  95% CI 40.1%..93.7%  time geo 102.9 s  95% CI 92.3..114.7  median 102.5  n_time 6
    T4  success 3/8 37.5%  95% CI 13.5%..69.6%  time geo 199.3 s  95% CI 155.3..255.8  median 200.0  n_time 3

## Data checks

- SUS010 warning: line 4: DEMO-P03 gave the same answer 3 to all 10 items (items alternate tone)

## Method
...
```

(In the real output the Study and Tasks blocks are fenced with three backticks; they are indented here so that this README block stays valid. The Method section is cut.)

## Design notes

- One crate, no dependencies. The CSV reader and the JSON writer are small and written by hand (`src/csvio.rs`, `src/json.rs`).
- `cli::run` takes the arguments and returns an `Outcome` (exit code, stdout, stderr). The binary only prints it, so the tests call the commands in process.
- Blank SUS items are not imputed and partial sheets are not scored.
- Task times use successful attempts only by default (`--times all` includes failures).
- No capping or trimming. Outliers are reported, not removed.
- The headline task time is the geometric mean, not the arithmetic mean.
- Scores stay `f64` and are rounded only when printed. JSON and CSV keep full precision, in the shortest form that reads back as the same float (the same form as the original).
- Sums use error compensation, so the mean does not depend on row order.
- Golden tests (`tests/golden.rs`) run every command of the original on 4 cases and compare the output with the files in `golden/`. See `golden/README.md`.

## Differences from the original

- New command `demo`: it prints the `report` of `samples/sus.csv` and `samples/tasks.csv` (the demo command of the original CI). Run it from the project folder.
- `score` in text format with no scored sheet: the original stops with a Python format error (exit 1, traceback). The port prints `SUS  n 0  mean n/a  sd n/a  95% CI n/a  benchmark 68.0` and uses the normal exit-code rule (0 when there is no error finding).
- Usage errors: same exit code 2, but the help and error text is not the argparse text. Option prefixes (for example `--fo` for `--format`) are not accepted; give the full option name.
- File errors: same exit code 2 and `error: ` prefix, but the text after it is the Rust I/O message, not the Python one.
- A file that is not valid UTF-8 gives exit 2 with a message. The original stops with a Python traceback (exit 1).
- Numbers: Python `int()` and `float()` accept a few forms that the Rust parsers do not, for example `1_000` and non-ASCII digits. Such a cell gives SUS001 or TSK002 in the port.
- The last digits of full-precision floats in JSON and CSV can differ from the original (for example the SD). Values rounded to one decimal place are the same.
- `tools/gen_samples.py` (the sample generator) is not ported. The sample files are copied from the original.
- The Python unit tests are not copied; `cargo test` has its own tests with the same checks plus golden tests.

## Limits

- Binary task success only; no partial credit.
- 95% intervals only.
- No adjective labels, letter grades, or percentile ranks.
- Small-sample methods only; no sample-size planning or tests between designs.
- Only SUS. No UMUX, SEQ, NASA-TLX, or PSSUQ.
- The terms effectiveness, efficiency, and satisfaction follow ISO 9241-11:2018, but this tool does not claim conformity to it.
- This report scores data. It does not make a usability engineering file compliant.

## References

- J. Brooke, "SUS: A quick and dirty usability scale," in Usability Evaluation in Industry, Taylor and Francis, 1996, pp. 189-194.
- J. Sauro and J. R. Lewis, Quantifying the User Experience, 2nd ed., Morgan Kaufmann, 2016.
- J. Sauro and J. R. Lewis, "Estimating completion rates from small samples using binomial confidence intervals," Proc. HFES 49th Annual Meeting, 2005.
- A. Agresti and B. A. Coull, "Approximate is better than 'exact' for interval estimation of binomial proportions," The American Statistician, 1998.
- ISO 9241-11:2018, Ergonomics of human-system interaction, Part 11: Usability: Definitions and concepts (2nd edition).

All data is synthetic.

## License

MIT. See `LICENSE`.
