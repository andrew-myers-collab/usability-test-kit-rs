//! Command line: score, tasks, report, check, demo.
//!
//! Exit codes: 0 no error findings, 1 one or more error findings (output is still printed),
//! 2 usage or file error.

use std::collections::HashMap;
use std::fs;

use crate::checks::{check_cross, check_outliers, check_sus, check_tasks, has_errors, Finding, Scored};
use crate::csvio::{read_sus, read_tasks, LoadError, SusRow, TaskRow};
use crate::report::{findings_text, markdown, sus_output, tasks_output, Format};
use crate::sus::{score, study, Study};
use crate::tasks::{summarize, Times, ValidRow};

/// What a command gives back: the exit code and the text for stdout and stderr.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

pub const USAGE: &str = "usage: usability-test-kit {score,tasks,report,check,demo} [options]

  score  --sus FILE [--benchmark 68] [--format text|csv|json] [--out FILE]
  tasks  --tasks FILE [--times success|all] [--format text|csv|json] [--out FILE]
  report --sus FILE --tasks FILE [--title TEXT] [--benchmark 68] [--out FILE]
  check  --sus FILE [--tasks FILE]
  demo   (the report on samples/sus.csv and samples/tasks.csv)

Exit codes: 0 no error findings, 1 error findings, 2 usage or file error.
";

/// The default report title.
pub const TITLE: &str = "Usability test report";
/// The sample files of the demo, relative to the project folder.
pub const DEMO_SUS: &str = "samples/sus.csv";
pub const DEMO_TASKS: &str = "samples/tasks.csv";

enum CliError {
    Usage(String),
    Load(LoadError),
}

impl From<LoadError> for CliError {
    fn from(e: LoadError) -> CliError {
        CliError::Load(e)
    }
}

struct Opts {
    values: HashMap<String, String>,
}

impl Opts {
    fn get(&self, name: &str) -> Option<String> {
        self.values.get(name).cloned()
    }

    fn required(&self, name: &str) -> Result<String, CliError> {
        self.get(name).ok_or_else(|| {
            CliError::Usage(format!("the following arguments are required: --{}", name))
        })
    }

    fn benchmark(&self) -> Result<f64, CliError> {
        match self.get("benchmark") {
            None => Ok(68.0),
            Some(text) => text.trim().parse::<f64>().map_err(|_| {
                CliError::Usage(format!("argument --benchmark: invalid float value: '{}'", text))
            }),
        }
    }

    fn format(&self) -> Result<Format, CliError> {
        match self.get("format") {
            None => Ok(Format::Text),
            Some(text) => Format::parse(&text).ok_or_else(|| {
                CliError::Usage(format!(
                    "argument --format: invalid choice: '{}' (choose from text, csv, json)",
                    text
                ))
            }),
        }
    }

    fn times(&self) -> Result<Times, CliError> {
        match self.get("times") {
            None => Ok(Times::Success),
            Some(text) => Times::parse(&text).ok_or_else(|| {
                CliError::Usage(format!(
                    "argument --times: invalid choice: '{}' (choose from success, all)",
                    text
                ))
            }),
        }
    }
}

/// Read "--name value" and "--name=value" pairs. Each option takes one value; the last one wins.
fn parse_opts(args: &[String], allowed: &[&str]) -> Result<Opts, CliError> {
    let mut values: HashMap<String, String> = HashMap::new();
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].clone();
        if !arg.starts_with("--") {
            return Err(CliError::Usage(format!("unrecognized arguments: {}", arg)));
        }
        let (name, inline) = match arg.split_once('=') {
            Some((n, v)) => (n.to_string(), Some(v.to_string())),
            None => (arg.clone(), None),
        };
        let key = name.trim_start_matches("--").to_string();
        if !allowed.contains(&key.as_str()) {
            return Err(CliError::Usage(format!("unrecognized arguments: {}", name)));
        }
        let value = match inline {
            Some(v) => v,
            None => {
                i += 1;
                match args.get(i) {
                    Some(v) => v.clone(),
                    None => {
                        return Err(CliError::Usage(format!(
                            "argument {}: expected one argument",
                            name
                        )))
                    }
                }
            }
        };
        values.insert(key, value);
        i += 1;
    }
    Ok(Opts { values })
}

/// Run one command line (without the program name).
pub fn run(args: &[String]) -> Outcome {
    let cmd = match args.first() {
        Some(c) => c.clone(),
        None => return usage_error("a command is required"),
    };
    if args.iter().any(|a| a == "-h" || a == "--help") {
        return Outcome { code: 0, stdout: USAGE.to_string(), stderr: String::new() };
    }
    let rest = &args[1..];
    let result = match cmd.as_str() {
        "score" => parse_opts(rest, &["sus", "benchmark", "format", "out"]).and_then(|o| cmd_score(&o)),
        "tasks" => parse_opts(rest, &["tasks", "times", "format", "out"]).and_then(|o| cmd_tasks(&o)),
        "report" => parse_opts(rest, &["sus", "tasks", "title", "benchmark", "out"])
            .and_then(|o| cmd_report(&o)),
        "check" => parse_opts(rest, &["sus", "tasks"]).and_then(|o| cmd_check(&o)),
        "demo" => match rest.first() {
            None => report_outcome(DEMO_SUS, DEMO_TASKS, TITLE, 68.0, None),
            Some(extra) => Err(CliError::Usage(format!("unrecognized arguments: {}", extra))),
        },
        other => Err(CliError::Usage(format!(
            "argument command: invalid choice: '{}' (choose from score, tasks, report, check, demo)",
            other
        ))),
    };
    match result {
        Ok(outcome) => outcome,
        Err(CliError::Usage(msg)) => usage_error(&msg),
        Err(CliError::Load(e)) => Outcome {
            code: 2,
            stdout: String::new(),
            stderr: format!("error: {}\n", e.message()),
        },
    }
}

fn usage_error(msg: &str) -> Outcome {
    Outcome { code: 2, stdout: String::new(), stderr: format!("{}error: {}\n", USAGE, msg) }
}

fn exit_code(findings: &[Finding]) -> i32 {
    if has_errors(findings) {
        1
    } else {
        0
    }
}

/// Write the text to the --out file and return "", or return the text for stdout.
fn emit(text: String, out: Option<String>) -> Result<String, CliError> {
    match out {
        Some(path) => {
            fs::write(&path, text.as_bytes())
                .map_err(|e| CliError::Load(LoadError::Io(format!("{}: {}", path, e))))?;
            Ok(String::new())
        }
        None => Ok(text),
    }
}

fn load_sus(path: &str) -> Result<(Vec<SusRow>, Scored, Vec<Finding>), CliError> {
    let rows = read_sus(path)?;
    let (scored, findings) = check_sus(&rows);
    Ok((rows, scored, findings))
}

fn load_tasks(path: &str) -> Result<(Vec<TaskRow>, Vec<ValidRow>, Vec<Finding>), CliError> {
    let rows = read_tasks(path)?;
    let (valid, mut findings) = check_tasks(&rows);
    findings.extend(check_outliers(&valid));
    Ok((rows, valid, findings))
}

fn study_of(scored: &Scored) -> Study {
    let scores: Vec<f64> = scored.iter().map(|(_, answers)| score(answers)).collect();
    study(&scores)
}

fn cmd_score(o: &Opts) -> Result<Outcome, CliError> {
    let path = o.required("sus")?;
    let benchmark = o.benchmark()?;
    let fmt = o.format()?;
    let (_, scored, findings) = load_sus(&path)?;
    let st = study_of(&scored);
    let stdout = emit(sus_output(&scored, &st, benchmark, fmt), o.get("out"))?;
    Ok(Outcome { code: exit_code(&findings), stdout, stderr: findings_text(&findings) })
}

fn cmd_tasks(o: &Opts) -> Result<Outcome, CliError> {
    let path = o.required("tasks")?;
    let times = o.times()?;
    let fmt = o.format()?;
    let (_, valid, findings) = load_tasks(&path)?;
    let stdout = emit(tasks_output(&summarize(&valid, times), fmt), o.get("out"))?;
    Ok(Outcome { code: exit_code(&findings), stdout, stderr: findings_text(&findings) })
}

fn cmd_report(o: &Opts) -> Result<Outcome, CliError> {
    let sus_path = o.required("sus")?;
    let tasks_path = o.required("tasks")?;
    let benchmark = o.benchmark()?;
    let title = o.get("title").unwrap_or_else(|| TITLE.to_string());
    report_outcome(&sus_path, &tasks_path, &title, benchmark, o.get("out"))
}

fn report_outcome(
    sus_path: &str,
    tasks_path: &str,
    title: &str,
    benchmark: f64,
    out: Option<String>,
) -> Result<Outcome, CliError> {
    let (srows, scored, sus_findings) = load_sus(sus_path)?;
    let (trows, valid, task_findings) = load_tasks(tasks_path)?;
    let mut findings = sus_findings;
    findings.extend(task_findings);
    findings.extend(check_cross(&srows, &trows));
    let st = study_of(&scored);
    let text = markdown(title, &scored, &st, benchmark, &summarize(&valid, Times::Success), &findings);
    let stdout = emit(text, out)?;
    Ok(Outcome { code: exit_code(&findings), stdout, stderr: String::new() })
}

fn cmd_check(o: &Opts) -> Result<Outcome, CliError> {
    let sus_path = o.required("sus")?;
    let (srows, _, mut findings) = load_sus(&sus_path)?;
    if let Some(tasks_path) = o.get("tasks") {
        let (trows, _, task_findings) = load_tasks(&tasks_path)?;
        findings.extend(task_findings);
        findings.extend(check_cross(&srows, &trows));
    }
    Ok(Outcome { code: exit_code(&findings), stdout: findings_text(&findings), stderr: String::new() })
}
