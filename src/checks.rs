//! Data checks. Each finding has a rule ID, a severity and a message.

use std::collections::{BTreeSet, HashSet};

use crate::csvio::{SusRow, TaskRow};
use crate::stats::geo_stats;
use crate::tasks::{task_order, ValidRow};
use crate::text::{fmt1, py_repr_opt, py_repr_str};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

impl Severity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub id: String,
    pub severity: Severity,
    pub message: String,
}

impl Finding {
    pub fn new(id: &str, severity: Severity, message: String) -> Finding {
        Finding { id: id.to_string(), severity, message }
    }
}

/// Scored SUS sheets: (participant, 10 answers 1..5).
pub type Scored = Vec<(String, Vec<i64>)>;

fn answer_value(text: &str) -> Option<i64> {
    match text.parse::<i64>() {
        Ok(v) if (1..=5).contains(&v) => Some(v),
        _ => None,
    }
}

fn time_value(text: &str) -> Option<f64> {
    match text.parse::<f64>() {
        Ok(t) if t > 0.0 && t.is_finite() => Some(t),
        _ => None,
    }
}

/// SUS001, SUS002, SUS003, SUS010, SUS011. Returns the scored sheets and the findings.
pub fn check_sus(rows: &[SusRow]) -> (Scored, Vec<Finding>) {
    let mut findings: Vec<Finding> = Vec::new();
    let mut scored: Scored = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for r in rows {
        let who = &r.participant;
        if seen.contains(who) {
            findings.push(Finding::new(
                "SUS003",
                Severity::Error,
                format!("line {}: duplicate participant {} (row left out)", r.line, who),
            ));
            continue;
        }
        seen.insert(who.clone());
        let mut values: Vec<i64> = Vec::new();
        let mut bad = false;
        let mut blanks: Vec<String> = Vec::new();
        for (i, answer) in r.answers.iter().enumerate() {
            match answer {
                None => blanks.push(format!("q{}", i + 1)),
                Some(text) => match answer_value(text) {
                    Some(v) => values.push(v),
                    None => {
                        bad = true;
                        findings.push(Finding::new(
                            "SUS001",
                            Severity::Error,
                            format!(
                                "line {}: {} q{} = {} is not an integer 1..5 (sheet left out)",
                                r.line,
                                who,
                                i + 1,
                                py_repr_str(text)
                            ),
                        ));
                    }
                },
            }
        }
        if !blanks.is_empty() {
            findings.push(Finding::new(
                "SUS002",
                Severity::Error,
                format!(
                    "line {}: {} has blank item(s) {} (sheet not scored)",
                    r.line,
                    who,
                    blanks.join(", ")
                ),
            ));
        }
        if bad || !blanks.is_empty() || values.is_empty() {
            continue;
        }
        let first = values[0];
        if values.iter().all(|v| *v == first) {
            findings.push(Finding::new(
                "SUS010",
                Severity::Warning,
                format!(
                    "line {}: {} gave the same answer {} to all 10 items (items alternate tone)",
                    r.line, who, first
                ),
            ));
        }
        scored.push((who.clone(), values));
    }
    if scored.len() < 5 {
        findings.push(Finding::new(
            "SUS011",
            Severity::Warning,
            format!("only {} scored sheet(s); fewer than 5", scored.len()),
        ));
    }
    (scored, findings)
}

/// TSK001, TSK002, TSK003. Returns the valid rows and the findings.
pub fn check_tasks(rows: &[TaskRow]) -> (Vec<ValidRow>, Vec<Finding>) {
    let mut findings: Vec<Finding> = Vec::new();
    let mut valid: Vec<ValidRow> = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();
    for r in rows {
        let mut ok = true;
        let success = match r.success.as_deref() {
            Some("0") => Some(false),
            Some("1") => Some(true),
            _ => None,
        };
        if success.is_none() {
            findings.push(Finding::new(
                "TSK001",
                Severity::Error,
                format!(
                    "line {}: {} {} success {} is not 0 or 1 (row left out)",
                    r.line,
                    r.participant,
                    r.task,
                    py_repr_opt(&r.success)
                ),
            ));
            ok = false;
        }
        let mut time: Option<f64> = None;
        if let Some(text) = &r.time {
            match time_value(text) {
                Some(t) => time = Some(t),
                None => {
                    findings.push(Finding::new(
                        "TSK002",
                        Severity::Error,
                        format!(
                            "line {}: {} {} time_s {} is not a number > 0 (row left out)",
                            r.line,
                            r.participant,
                            r.task,
                            py_repr_str(text)
                        ),
                    ));
                    ok = false;
                }
            }
        }
        let key = (r.participant.clone(), r.task.clone());
        if seen.contains(&key) {
            findings.push(Finding::new(
                "TSK003",
                Severity::Error,
                format!(
                    "line {}: {} {} appears more than once (row left out)",
                    r.line, r.participant, r.task
                ),
            ));
            ok = false;
        }
        seen.insert(key);
        if let (true, Some(s)) = (ok, success) {
            valid.push(ValidRow {
                participant: r.participant.clone(),
                task: r.task.clone(),
                success: s,
                time,
            });
        }
    }
    (valid, findings)
}

/// TSK010: participants that are in only one of the two files, sorted by ID.
pub fn check_cross(sus_rows: &[SusRow], task_rows: &[TaskRow]) -> Vec<Finding> {
    let in_sus: BTreeSet<String> = sus_rows.iter().map(|r| r.participant.clone()).collect();
    let in_tasks: BTreeSet<String> = task_rows.iter().map(|r| r.participant.clone()).collect();
    let mut out = Vec::new();
    for who in in_tasks.difference(&in_sus) {
        out.push(Finding::new(
            "TSK010",
            Severity::Warning,
            format!("{} is in the tasks file but not in the SUS file", who),
        ));
    }
    for who in in_sus.difference(&in_tasks) {
        out.push(Finding::new(
            "TSK010",
            Severity::Warning,
            format!("{} is in the SUS file but not in the tasks file", who),
        ));
    }
    out
}

/// TSK011: times above 3 x the task geometric mean. The rows stay in the data.
pub fn check_outliers(valid: &[ValidRow]) -> Vec<Finding> {
    let timed: Vec<ValidRow> = valid.iter().filter(|r| r.time.is_some()).cloned().collect();
    let mut out = Vec::new();
    for task in task_order(&timed) {
        let rs: Vec<&ValidRow> = timed.iter().filter(|r| r.task == task).collect();
        let times: Vec<f64> = rs.iter().filter_map(|r| r.time).collect();
        let geo = match geo_stats(&times).geo {
            Some(g) => g,
            None => continue,
        };
        for r in rs.iter() {
            if let Some(t) = r.time {
                if t > 3.0 * geo {
                    out.push(Finding::new(
                        "TSK011",
                        Severity::Info,
                        format!(
                            "{} {} time {} s is more than 3 x the task geometric mean {} s (kept)",
                            r.participant,
                            task,
                            fmt1(t),
                            fmt1(geo)
                        ),
                    ));
                }
            }
        }
    }
    out
}

pub fn has_errors(findings: &[Finding]) -> bool {
    findings.iter().any(|f| f.severity == Severity::Error)
}
