# Golden files

Each folder holds the inputs (`sus.csv`, `tasks.csv`) and the outputs of the original Python
project `usability-test-kit` on those inputs. The outputs were made by running the original
commands on this computer (Python 3.14). `exit_codes.txt` lists each output file and the exit code
of the original. Line ends are LF.

| Case | Kind | Inputs |
|---|---|---|
| `clean` | clean | the demo samples (`samples/sus.csv`, `samples/tasks.csv`) |
| `defects` | planted defects | `samples/defects/` (SUS001, SUS002, SUS003, TSK001, TSK002, TSK003, TSK010, TSK011) |
| `edge` | edge case | BOM header, quoted ID, blank line, one scored sheet (n 1), a task with no time, 0/1 success |
| `empty` | edge case | header rows only (no sheets, no tasks) |

Files: `out_report.md` (report), `out_check.txt` (check), `out_score.txt|csv|json` (score),
`out_score_b75.txt` (score `--benchmark 75`), `out_tasks.txt|csv|json` (tasks),
`out_tasks_all.json` (tasks `--times all --format json`), `err_score.txt` and `err_tasks.txt`
(stderr of score and tasks in text format).

The `empty` case has no `out_score.txt`, `out_score_b75.txt` or `err_score.txt`: the original stops
there with a Python format error (exit 1, traceback). The port prints the planned line instead; see
"Differences from the original" in the main README.

The tests compare text and Markdown exactly. JSON and CSV numbers are compared with a relative
tolerance of 1e-9, because the last digits of a float can differ between the Python statistics
module and the Rust code.
