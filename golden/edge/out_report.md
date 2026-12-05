# Usability test report

## Summary

- SUS mean 97.5 (95% CI n/a), n 1. Benchmark 68.0: mean above.
- Best task by success: TC (1/1, 100.0%).
- Worst task by success: TB (0/1, 0.0%).

## SUS

| Participant | SUS |
|---|---|
| DEMO-E01 | 97.5 |

Study (n 1):

```
mean 97.5  sd n/a  95% CI n/a
```

## Tasks

```
TA  success 1/2 50.0%  95% CI 9.5%..90.5%  time geo n/a  95% CI n/a  median n/a  n_time 0
TB  success 0/1 0.0%  95% CI 0.0%..83.3%  time geo n/a  95% CI n/a  median n/a  n_time 0
TC  success 1/1 100.0%  95% CI 16.7%..100.0%  time geo 45.5 s  95% CI n/a  median 45.5  n_time 1
```

## Data checks

- SUS002 error: line 4: DEMO-E02 has blank item(s) q2 (sheet not scored)
- SUS011 warning: only 1 scored sheet(s); fewer than 5
- TSK010 warning: DEMO-E03 is in the tasks file but not in the SUS file
- TSK010 warning: DEMO-E02 is in the SUS file but not in the tasks file

## Method

- SUS (Brooke 1996): odd items = response - 1; even items = 5 - response; score = 2.5 x sum, range 0 to 100. Sheets with a blank item are not scored.
- Study SUS: mean, sample SD (n - 1), 95% CI = mean +/- t(0.975, n-1) x SD / sqrt(n). The t value comes from a table (df 1..30; 1.960 above 30).
- Task success: point estimate x/n; 95% adjusted-Wald interval, p_adj = (x + z^2/2) / (n + z^2), z = 1.96, clipped to 0..1.
- Task time: geometric mean = exp(mean of ln times); 95% CI = exp(m +/- t(0.975, k-1) x s / sqrt(k)) on the log times; median also shown.
- Times use successful attempts only. Outliers are reported, not removed.
- This report scores data. It does not make a usability engineering file compliant.
