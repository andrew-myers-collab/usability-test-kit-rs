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

```
mean 75.0  sd 16.3  95% CI 61.4..88.6
```

## Tasks

```
T1  success 7/8 87.5%  95% CI 50.8%..99.9%  time geo 92.6 s  95% CI 69.8..122.8  median 90.0  n_time 7
T2  success 7/8 87.5%  95% CI 50.8%..99.9%  time geo 54.1 s  95% CI 44.9..65.1  median 55.0  n_time 7
T3  success 6/8 75.0%  95% CI 40.1%..93.7%  time geo 102.9 s  95% CI 92.3..114.7  median 102.5  n_time 6
T4  success 3/8 37.5%  95% CI 13.5%..69.6%  time geo 199.3 s  95% CI 155.3..255.8  median 200.0  n_time 3
```

## Data checks

- SUS010 warning: line 4: DEMO-P03 gave the same answer 3 to all 10 items (items alternate tone)

## Method

- SUS (Brooke 1996): odd items = response - 1; even items = 5 - response; score = 2.5 x sum, range 0 to 100. Sheets with a blank item are not scored.
- Study SUS: mean, sample SD (n - 1), 95% CI = mean +/- t(0.975, n-1) x SD / sqrt(n). The t value comes from a table (df 1..30; 1.960 above 30).
- Task success: point estimate x/n; 95% adjusted-Wald interval, p_adj = (x + z^2/2) / (n + z^2), z = 1.96, clipped to 0..1.
- Task time: geometric mean = exp(mean of ln times); 95% CI = exp(m +/- t(0.975, k-1) x s / sqrt(k)) on the log times; median also shown.
- Times use successful attempts only. Outliers are reported, not removed.
- This report scores data. It does not make a usability engineering file compliant.
