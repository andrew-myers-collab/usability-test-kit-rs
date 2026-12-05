//! SUS scoring (Brooke 1996).

use crate::stats::mean_sd_ci;

/// Item 1..10. Odd items: response - 1. Even items: 5 - response.
pub fn contribution(item: usize, response: i64) -> i64 {
    if item % 2 == 1 {
        response - 1
    } else {
        5 - response
    }
}

/// The 0..100 SUS score for 10 integer answers: 2.5 x the sum of the contributions.
pub fn score(answers: &[i64]) -> f64 {
    let total: i64 = answers
        .iter()
        .enumerate()
        .map(|(i, a)| contribution(i + 1, *a))
        .sum();
    2.5 * total as f64
}

/// Study figures. All values are None when no sheet is scored.
#[derive(Debug, Clone, PartialEq)]
pub struct Study {
    pub n: usize,
    pub mean: Option<f64>,
    pub sd: Option<f64>,
    pub low: Option<f64>,
    pub high: Option<f64>,
}

pub fn study(scores: &[f64]) -> Study {
    if scores.is_empty() {
        return Study { n: 0, mean: None, sd: None, low: None, high: None };
    }
    let (mean, sd, low, high) = mean_sd_ci(scores);
    Study { n: scores.len(), mean: Some(mean), sd, low, high }
}

/// Compare the study mean with the benchmark.
pub fn benchmark_verdict(mean: f64, benchmark: f64) -> &'static str {
    if mean > benchmark {
        "mean above"
    } else if mean < benchmark {
        "mean below"
    } else {
        "CI includes benchmark"
    }
}

/// True when the 95% interval exists and holds the benchmark.
pub fn ci_includes(st: &Study, benchmark: f64) -> bool {
    match (st.low, st.high) {
        (Some(low), Some(high)) => low <= benchmark && benchmark <= high,
        _ => false,
    }
}
