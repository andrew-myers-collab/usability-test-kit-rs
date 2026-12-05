//! Task success and time summaries.

use crate::stats::{adjusted_wald, geo_stats};

/// A task row that passed the checks.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidRow {
    pub participant: String,
    pub task: String,
    pub success: bool,
    pub time: Option<f64>,
}

/// Which attempts give task times: successful ones only (default) or all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Times {
    Success,
    All,
}

impl Times {
    pub fn parse(text: &str) -> Option<Times> {
        match text {
            "success" => Some(Times::Success),
            "all" => Some(Times::All),
            _ => None,
        }
    }
}

/// One summary row per task.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskSummary {
    pub task: String,
    pub x: usize,
    pub n: usize,
    pub rate: f64,
    pub rate_low: f64,
    pub rate_high: f64,
    pub geo: Option<f64>,
    pub geo_low: Option<f64>,
    pub geo_high: Option<f64>,
    pub median: Option<f64>,
    pub n_time: usize,
}

/// Tasks in order of first appearance, from the valid rows.
pub fn task_order(valid: &[ValidRow]) -> Vec<String> {
    let mut order: Vec<String> = Vec::new();
    for r in valid {
        if !order.contains(&r.task) {
            order.push(r.task.clone());
        }
    }
    order
}

/// Summarize success and time per task.
pub fn summarize(valid: &[ValidRow], times: Times) -> Vec<TaskSummary> {
    let mut out = Vec::new();
    for task in task_order(valid) {
        let rs: Vec<&ValidRow> = valid.iter().filter(|r| r.task == task).collect();
        let n = rs.len();
        let x = rs.iter().filter(|r| r.success).count();
        let (rate_low, rate_high) = adjusted_wald(x, n).unwrap_or((0.0, 1.0));
        let use_times: Vec<f64> = rs
            .iter()
            .filter(|r| times == Times::All || r.success)
            .filter_map(|r| r.time)
            .collect();
        let g = geo_stats(&use_times);
        out.push(TaskSummary {
            task,
            x,
            n,
            rate: x as f64 / n as f64,
            rate_low,
            rate_high,
            geo: g.geo,
            geo_low: g.low,
            geo_high: g.high,
            median: g.median,
            n_time: g.k,
        });
    }
    out
}

/// Indexes of the best and the worst task by success rate. A tie keeps the first task.
pub fn best_worst(rows: &[TaskSummary]) -> Option<(usize, usize)> {
    if rows.is_empty() {
        return None;
    }
    let mut best = 0;
    let mut worst = 0;
    for (i, r) in rows.iter().enumerate() {
        if r.rate > rows[best].rate {
            best = i;
        }
        if r.rate < rows[worst].rate {
            worst = i;
        }
    }
    Some((best, worst))
}
