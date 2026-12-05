//! Text, CSV, JSON and Markdown output.

use crate::checks::{Finding, Scored};
use crate::json::{to_pretty, Json};
use crate::sus::{benchmark_verdict, ci_includes, score, Study};
use crate::tasks::{best_worst, TaskSummary};
use crate::text::{f1, fmt1, pct, py_float_repr};

/// Output format of the `score` and `tasks` commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Text,
    Csv,
    Json,
}

impl Format {
    pub fn parse(text: &str) -> Option<Format> {
        match text {
            "text" => Some(Format::Text),
            "csv" => Some(Format::Csv),
            "json" => Some(Format::Json),
            _ => None,
        }
    }
}

const METHOD: [&str; 6] = [
    "- SUS (Brooke 1996): odd items = response - 1; even items = 5 - response; score = 2.5 x sum, range 0 to 100. Sheets with a blank item are not scored.",
    "- Study SUS: mean, sample SD (n - 1), 95% CI = mean +/- t(0.975, n-1) x SD / sqrt(n). The t value comes from a table (df 1..30; 1.960 above 30).",
    "- Task success: point estimate x/n; 95% adjusted-Wald interval, p_adj = (x + z^2/2) / (n + z^2), z = 1.96, clipped to 0..1.",
    "- Task time: geometric mean = exp(mean of ln times); 95% CI = exp(m +/- t(0.975, k-1) x s / sqrt(k)) on the log times; median also shown.",
    "- Times use successful attempts only. Outliers are reported, not removed.",
    "- This report scores data. It does not make a usability engineering file compliant.",
];

fn range_text(low: Option<f64>, high: Option<f64>) -> String {
    match (low, high) {
        (Some(lo), Some(hi)) => format!("{}..{}", fmt1(lo), fmt1(hi)),
        _ => "n/a".to_string(),
    }
}

fn verdict_of(st: &Study, benchmark: f64) -> Option<&'static str> {
    st.mean.map(|m| benchmark_verdict(m, benchmark))
}

/// The study line of the `score` text output.
pub fn sus_study_line(st: &Study, benchmark: f64) -> String {
    match st.mean {
        None => format!(
            "SUS  n 0  mean n/a  sd n/a  95% CI n/a  benchmark {}",
            fmt1(benchmark)
        ),
        Some(m) => format!(
            "SUS  n {}  mean {}  sd {}  95% CI {}  benchmark {} ({})",
            st.n,
            fmt1(m),
            f1(st.sd),
            range_text(st.low, st.high),
            fmt1(benchmark),
            benchmark_verdict(m, benchmark)
        ),
    }
}

/// One line per task in the text output and the report.
pub fn task_line(t: &TaskSummary) -> String {
    let geo = match t.geo {
        Some(g) => format!("{} s", fmt1(g)),
        None => "n/a".to_string(),
    };
    format!(
        "{}  success {}/{} {}  95% CI {}..{}  time geo {}  95% CI {}  median {}  n_time {}",
        t.task,
        t.x,
        t.n,
        pct(t.rate),
        pct(t.rate_low),
        pct(t.rate_high),
        geo,
        range_text(t.geo_low, t.geo_high),
        f1(t.median),
        t.n_time
    )
}

fn csv_cell(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn csv_table(header: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    let head: Vec<String> = header.iter().map(|h| csv_cell(h)).collect();
    out.push_str(&head.join(","));
    out.push('\n');
    for row in rows {
        let cells: Vec<String> = row.iter().map(|c| csv_cell(c)).collect();
        out.push_str(&cells.join(","));
        out.push('\n');
    }
    out
}

fn opt_cell(x: Option<f64>) -> String {
    match x {
        Some(v) => py_float_repr(v),
        None => String::new(),
    }
}

fn opt_json(x: Option<f64>) -> Json {
    match x {
        Some(v) => Json::Float(v),
        None => Json::Null,
    }
}

fn pair(key: &str, value: Json) -> (String, Json) {
    (key.to_string(), value)
}

/// Output of the `score` command.
pub fn sus_output(scored: &Scored, st: &Study, benchmark: f64, fmt: Format) -> String {
    let verdict = verdict_of(st, benchmark);
    match fmt {
        Format::Json => {
            let participants: Vec<Json> = scored
                .iter()
                .map(|(who, answers)| {
                    Json::Obj(vec![
                        pair("participant", Json::Str(who.clone())),
                        pair("sus", Json::Float(score(answers))),
                    ])
                })
                .collect();
            let study = Json::Obj(vec![
                pair("n", Json::Int(st.n as i64)),
                pair("mean", opt_json(st.mean)),
                pair("sd", opt_json(st.sd)),
                pair("low", opt_json(st.low)),
                pair("high", opt_json(st.high)),
                pair("benchmark", Json::Float(benchmark)),
                pair(
                    "verdict",
                    match verdict {
                        Some(v) => Json::Str(v.to_string()),
                        None => Json::Null,
                    },
                ),
            ]);
            let doc = Json::Obj(vec![
                pair("participants", Json::Arr(participants)),
                pair("study", study),
            ]);
            format!("{}\n", to_pretty(&doc))
        }
        Format::Csv => {
            let mut rows: Vec<Vec<String>> = Vec::new();
            for (who, answers) in scored.iter() {
                let mut row = vec![
                    "participant".to_string(),
                    who.clone(),
                    String::new(),
                    py_float_repr(score(answers)),
                ];
                for _ in 0..5 {
                    row.push(String::new());
                }
                rows.push(row);
            }
            rows.push(vec![
                "study".to_string(),
                String::new(),
                st.n.to_string(),
                opt_cell(st.mean),
                opt_cell(st.sd),
                opt_cell(st.low),
                opt_cell(st.high),
                py_float_repr(benchmark),
                verdict.unwrap_or("").to_string(),
            ]);
            let header = ["type", "id", "n", "mean", "sd", "ci_low", "ci_high", "benchmark", "verdict"];
            csv_table(&header, &rows)
        }
        Format::Text => {
            let mut lines: Vec<String> = scored
                .iter()
                .map(|(who, answers)| format!("{}  SUS {}", who, fmt1(score(answers))))
                .collect();
            lines.push(sus_study_line(st, benchmark));
            format!("{}\n", lines.join("\n"))
        }
    }
}

/// Output of the `tasks` command.
pub fn tasks_output(rows: &[TaskSummary], fmt: Format) -> String {
    match fmt {
        Format::Json => {
            let items: Vec<Json> = rows
                .iter()
                .map(|t| {
                    Json::Obj(vec![
                        pair("task", Json::Str(t.task.clone())),
                        pair("x", Json::Int(t.x as i64)),
                        pair("n", Json::Int(t.n as i64)),
                        pair("rate", Json::Float(t.rate)),
                        pair("rate_low", Json::Float(t.rate_low)),
                        pair("rate_high", Json::Float(t.rate_high)),
                        pair("geo", opt_json(t.geo)),
                        pair("geo_low", opt_json(t.geo_low)),
                        pair("geo_high", opt_json(t.geo_high)),
                        pair("median", opt_json(t.median)),
                        pair("n_time", Json::Int(t.n_time as i64)),
                    ])
                })
                .collect();
            format!("{}\n", to_pretty(&Json::Arr(items)))
        }
        Format::Csv => {
            let header = [
                "task", "x", "n", "rate", "rate_low", "rate_high", "geo", "geo_low", "geo_high",
                "median", "n_time",
            ];
            let table: Vec<Vec<String>> = rows
                .iter()
                .map(|t| {
                    vec![
                        t.task.clone(),
                        t.x.to_string(),
                        t.n.to_string(),
                        py_float_repr(t.rate),
                        py_float_repr(t.rate_low),
                        py_float_repr(t.rate_high),
                        opt_cell(t.geo),
                        opt_cell(t.geo_low),
                        opt_cell(t.geo_high),
                        opt_cell(t.median),
                        t.n_time.to_string(),
                    ]
                })
                .collect();
            csv_table(&header, &table)
        }
        Format::Text => rows.iter().map(|t| format!("{}\n", task_line(t))).collect(),
    }
}

/// One line per finding: "ID severity: message".
pub fn findings_text(findings: &[Finding]) -> String {
    findings
        .iter()
        .map(|f| format!("{} {}: {}\n", f.id, f.severity.as_str(), f.message))
        .collect()
}

/// The Markdown report of the `report` command.
pub fn markdown(
    title: &str,
    scored: &Scored,
    st: &Study,
    benchmark: f64,
    trows: &[TaskSummary],
    findings: &[Finding],
) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("# {}", title));
    lines.push(String::new());
    lines.push("## Summary".to_string());
    lines.push(String::new());
    match st.mean {
        Some(m) => {
            lines.push(format!(
                "- SUS mean {} (95% CI {}), n {}. Benchmark {}: {}.",
                fmt1(m),
                range_text(st.low, st.high),
                st.n,
                fmt1(benchmark),
                benchmark_verdict(m, benchmark)
            ));
            if ci_includes(st, benchmark) {
                lines.push(
                    "- The 95% CI includes the benchmark, so the data do not separate the mean from it."
                        .to_string(),
                );
            }
        }
        None => lines.push("- No scored SUS sheets.".to_string()),
    }
    if let Some((b, w)) = best_worst(trows) {
        let best = &trows[b];
        let worst = &trows[w];
        lines.push(format!(
            "- Best task by success: {} ({}/{}, {}).",
            best.task,
            best.x,
            best.n,
            pct(best.rate)
        ));
        lines.push(format!(
            "- Worst task by success: {} ({}/{}, {}).",
            worst.task,
            worst.x,
            worst.n,
            pct(worst.rate)
        ));
    }
    for s in ["", "## SUS", "", "| Participant | SUS |", "|---|---|"] {
        lines.push(s.to_string());
    }
    for (who, answers) in scored.iter() {
        lines.push(format!("| {} | {} |", who, fmt1(score(answers))));
    }
    lines.push(String::new());
    if let Some(m) = st.mean {
        lines.push(format!("Study (n {}):", st.n));
        lines.push(String::new());
        lines.push("```".to_string());
        lines.push(format!(
            "mean {}  sd {}  95% CI {}",
            fmt1(m),
            f1(st.sd),
            range_text(st.low, st.high)
        ));
        lines.push("```".to_string());
    }
    for s in ["", "## Tasks", "", "```"] {
        lines.push(s.to_string());
    }
    for t in trows {
        lines.push(task_line(t));
    }
    for s in ["```", "", "## Data checks", ""] {
        lines.push(s.to_string());
    }
    if findings.is_empty() {
        lines.push("- No findings.".to_string());
    }
    for f in findings {
        lines.push(format!("- {} {}: {}", f.id, f.severity.as_str(), f.message));
    }
    for s in ["", "## Method", ""] {
        lines.push(s.to_string());
    }
    for s in METHOD {
        lines.push(s.to_string());
    }
    lines.push(String::new());
    lines.join("\n")
}
