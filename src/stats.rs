//! Small-sample statistics. No statistics crate: t values come from a table.

/// t(0.975, df) for df 1..30, 3 decimals.
pub const T975: [f64; 30] = [
    12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228, 2.201, 2.179, 2.160,
    2.145, 2.131, 2.120, 2.110, 2.101, 2.093, 2.086, 2.080, 2.074, 2.069, 2.064, 2.060, 2.056,
    2.052, 2.048, 2.045, 2.042,
];

/// z for a 95% interval.
pub const Z: f64 = 1.96;

/// t(0.975, df). Above df 30 the value is 1.960. None when df is 0.
pub fn t_crit(df: usize) -> Option<f64> {
    if df == 0 {
        None
    } else if df <= 30 {
        Some(T975[df - 1])
    } else {
        Some(1.960)
    }
}

/// Sum with error compensation (Shewchuk partials), so the result does not depend on order.
pub fn fsum(values: &[f64]) -> f64 {
    let mut partials: Vec<f64> = Vec::new();
    for v in values {
        let mut x = *v;
        let mut kept: Vec<f64> = Vec::new();
        for p in partials.iter() {
            let mut y = *p;
            if x.abs() < y.abs() {
                std::mem::swap(&mut x, &mut y);
            }
            let hi = x + y;
            let lo = y - (hi - x);
            if lo != 0.0 {
                kept.push(lo);
            }
            x = hi;
        }
        kept.push(x);
        partials = kept;
    }
    partials.iter().sum()
}

/// Arithmetic mean. NaN for an empty slice.
pub fn fmean(values: &[f64]) -> f64 {
    fsum(values) / values.len() as f64
}

/// Sample standard deviation (n - 1). Needs 2 or more values.
pub fn stdev(values: &[f64]) -> f64 {
    let n = values.len() as f64;
    let m = fmean(values);
    let dev: Vec<f64> = values.iter().map(|v| v - m).collect();
    let squares: Vec<f64> = dev.iter().map(|d| d * d).collect();
    // Remove the small error that comes from the rounded mean.
    let shift = fsum(&dev);
    let ss = fsum(&squares) - shift * shift / n;
    (ss / (n - 1.0)).sqrt()
}

/// Median: the middle value, or the mean of the two middle values.
pub fn median(values: &[f64]) -> f64 {
    let mut v = values.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

/// (mean, sd, low, high) with a t interval. sd and the interval are None when n < 2.
pub fn mean_sd_ci(values: &[f64]) -> (f64, Option<f64>, Option<f64>, Option<f64>) {
    let n = values.len();
    let m = fmean(values);
    let t = match t_crit(n.saturating_sub(1)) {
        Some(t) => t,
        None => return (m, None, None, None),
    };
    let sd = stdev(values);
    let half = t * sd / (n as f64).sqrt();
    (m, Some(sd), Some(m - half), Some(m + half))
}

/// 95% adjusted-Wald interval (low, high) for x successes in n, clipped to 0..1.
pub fn adjusted_wald(x: usize, n: usize) -> Option<(f64, f64)> {
    if n == 0 {
        return None;
    }
    let zz = Z * Z;
    let nn = n as f64 + zz;
    let p = (x as f64 + zz / 2.0) / nn;
    let half = Z * (p * (1.0 - p) / nn).sqrt();
    Some(((p - half).max(0.0), (p + half).min(1.0)))
}

/// Geometric mean, log-t 95% interval and median of positive times.
#[derive(Debug, Clone, PartialEq)]
pub struct GeoStats {
    pub k: usize,
    pub geo: Option<f64>,
    pub low: Option<f64>,
    pub high: Option<f64>,
    pub median: Option<f64>,
}

pub fn geo_stats(times: &[f64]) -> GeoStats {
    let k = times.len();
    if k == 0 {
        return GeoStats { k: 0, geo: None, low: None, high: None, median: None };
    }
    let logs: Vec<f64> = times.iter().map(|t| t.ln()).collect();
    let m = fmean(&logs);
    let mut g = GeoStats { k, geo: Some(m.exp()), low: None, high: None, median: Some(median(times)) };
    if let Some(t) = t_crit(k - 1) {
        let half = t * stdev(&logs) / (k as f64).sqrt();
        g.low = Some((m - half).exp());
        g.high = Some((m + half).exp());
    }
    g
}
