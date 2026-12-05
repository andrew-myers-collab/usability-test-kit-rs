# Usability test report

## Summary

- SUS mean 75.0 (95% CI 55.4..94.6), n 6. Benchmark 68.0: mean above.
- The 95% CI includes the benchmark, so the data do not separate the mean from it.
- Best task by success: T2 (7/8, 87.5%).
- Worst task by success: T1 (6/7, 85.7%).

## SUS

| Participant | SUS |
|---|---|
| DEMO-P01 | 75.0 |
| DEMO-P02 | 100.0 |
| DEMO-P03 | 50.0 |
| DEMO-P06 | 87.5 |
| DEMO-P07 | 57.5 |
| DEMO-P08 | 80.0 |

Study (n 6):

```
mean 75.0  sd 18.6  95% CI 55.4..94.6
```

## Tasks

```
T1  success 6/7 85.7%  95% CI 46.7%..99.5%  time geo 138.0 s  95% CI 34.2..556.7  median 80.0  n_time 6
T2  success 7/8 87.5%  95% CI 50.8%..99.9%  time geo 54.1 s  95% CI 44.9..65.1  median 55.0  n_time 7
```

## Data checks

- SUS010 warning: line 4: DEMO-P03 gave the same answer 3 to all 10 items (items alternate tone)
- SUS001 error: line 5: DEMO-P04 q1 = '6' is not an integer 1..5 (sheet left out)
- SUS002 error: line 6: DEMO-P05 has blank item(s) q4 (sheet not scored)
- SUS003 error: line 10: duplicate participant DEMO-P02 (row left out)
- TSK001 error: line 5: DEMO-P04 T1 success 'Y' is not 0 or 1 (row left out)
- TSK002 error: line 6: DEMO-P05 T1 time_s '-5' is not a number > 0 (row left out)
- TSK003 error: line 18: DEMO-P01 T2 appears more than once (row left out)
- TSK011 info: DEMO-P07 T1 time 2000.0 s is more than 3 x the task geometric mean 149.4 s (kept)
- TSK010 warning: DEMO-P99 is in the tasks file but not in the SUS file

## Method

- SUS (Brooke 1996): odd items = response - 1; even items = 5 - response; score = 2.5 x sum, range 0 to 100. Sheets with a blank item are not scored.
- Study SUS: mean, sample SD (n - 1), 95% CI = mean +/- t(0.975, n-1) x SD / sqrt(n). The t value comes from a table (df 1..30; 1.960 above 30).
- Task success: point estimate x/n; 95% adjusted-Wald interval, p_adj = (x + z^2/2) / (n + z^2), z = 1.96, clipped to 0..1.
- Task time: geometric mean = exp(mean of ln times); 95% CI = exp(m +/- t(0.975, k-1) x s / sqrt(k)) on the log times; median also shown.
- Times use successful attempts only. Outliers are reported, not removed.
- This report scores data. It does not make a usability engineering file compliant.
