// Command-line tests: exit codes, options, the --out file and the demo.

mod common;

use std::process::Command;

use common::{root, run_args, sample, write_tmp, SUS_HEAD};

#[test]
fn exit0_on_samples() {
    let sus = sample("sus.csv");
    let tasks = sample("tasks.csv");
    let out = run_args(&["report", "--sus", sus.as_str(), "--tasks", tasks.as_str()]);
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("mean 75.0  sd 16.3  95% CI 61.4..88.6"));
    assert!(out.stdout.contains(
        "T1  success 7/8 87.5%  95% CI 50.8%..99.9%  time geo 92.6 s  95% CI 69.8..122.8  median 90.0  n_time 7"
    ));
    for h in ["Summary", "SUS", "Tasks", "Data checks", "Method"] {
        assert!(out.stdout.contains(&format!("\n## {}\n", h)), "heading {}", h);
    }
}

#[test]
fn exit1_defects_lists_all_rule_ids() {
    let sus = sample("defects/sus.csv");
    let tasks = sample("defects/tasks.csv");
    let out = run_args(&["check", "--sus", sus.as_str(), "--tasks", tasks.as_str()]);
    assert_eq!(out.code, 1);
    for id in ["SUS001", "SUS002", "SUS003", "TSK001", "TSK002", "TSK003", "TSK010", "TSK011"] {
        assert!(out.stdout.contains(id), "missing {}", id);
    }
}

#[test]
fn exit1_defect_report_still_prints() {
    let sus = sample("defects/sus.csv");
    let tasks = sample("defects/tasks.csv");
    let out = run_args(&["report", "--sus", sus.as_str(), "--tasks", tasks.as_str()]);
    assert_eq!(out.code, 1);
    assert!(out.stdout.contains("## Method"));
}

#[test]
fn exit2_missing_file() {
    let path = sample("nope.csv");
    let out = run_args(&["score", "--sus", path.as_str()]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.starts_with("error: "));
}

#[test]
fn exit2_empty_file() {
    let path = write_tmp("");
    let out = run_args(&["score", "--sus", path.as_str()]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("missing column(s): participant, q1"));
}

#[test]
fn exit2_bad_values() {
    let sus = sample("sus.csv");
    let tasks = sample("tasks.csv");
    assert_eq!(run_args(&["score", "--sus", sus.as_str(), "--benchmark", "abc"]).code, 2);
    assert_eq!(run_args(&["score", "--sus", sus.as_str(), "--format", "xml"]).code, 2);
    assert_eq!(run_args(&["tasks", "--tasks", tasks.as_str(), "--times", "some"]).code, 2);
}

#[test]
fn exit2_usage() {
    assert_eq!(run_args(&[]).code, 2);
    assert_eq!(run_args(&["score"]).code, 2);
    assert_eq!(run_args(&["nope"]).code, 2);
    assert_eq!(run_args(&["score", "--bogus", "x"]).code, 2);
    assert_eq!(run_args(&["score", "--sus"]).code, 2);
    assert_eq!(run_args(&["check", "extra"]).code, 2);
}

#[test]
fn help_exit0() {
    let out = run_args(&["--help"]);
    assert_eq!(out.code, 0);
    assert!(out.stdout.starts_with("usage: "));
}

#[test]
fn score_text_csv_and_equals_form() {
    let sus = sample("sus.csv");
    let out = run_args(&["score", "--sus", sus.as_str()]);
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains(
        "SUS  n 8  mean 75.0  sd 16.3  95% CI 61.4..88.6  benchmark 68.0 (mean above)"
    ));
    let opt = format!("--sus={}", sus);
    let csv = run_args(&["score", opt.as_str(), "--format=csv"]);
    assert_eq!(
        csv.stdout.lines().next(),
        Some("type,id,n,mean,sd,ci_low,ci_high,benchmark,verdict")
    );
}

#[test]
fn score_with_no_scored_sheet_prints_study_line() {
    // The original stops with a format error here; the port prints the planned line.
    let path = write_tmp(SUS_HEAD);
    let out = run_args(&["score", "--sus", path.as_str()]);
    assert_eq!(out.code, 0);
    assert_eq!(out.stdout, "SUS  n 0  mean n/a  sd n/a  95% CI n/a  benchmark 68.0\n");
    assert_eq!(out.stderr, "SUS011 warning: only 0 scored sheet(s); fewer than 5\n");
}

#[test]
fn out_file_gets_the_text() {
    let sus = sample("sus.csv");
    let target = write_tmp("");
    let out = run_args(&["score", "--sus", sus.as_str(), "--out", target.as_str()]);
    assert_eq!((out.code, out.stdout.as_str()), (0, ""));
    let text = std::fs::read_to_string(&target).expect("read out file");
    assert!(text.contains("DEMO-P01  SUS 75.0"));
}

#[test]
fn crlf_input_gives_same_report() {
    let lf = std::fs::read_to_string(sample("sus.csv")).expect("read").replace("\r\n", "\n");
    let crlf = write_tmp(&lf.replace('\n', "\r\n"));
    let a = run_args(&["score", "--sus", crlf.as_str(), "--format", "json"]);
    let b_path = sample("sus.csv");
    let b = run_args(&["score", "--sus", b_path.as_str(), "--format", "json"]);
    assert_eq!(a, b);
}

#[test]
fn demo_binary_exits0_and_prints_summary() {
    let output = Command::new(env!("CARGO_BIN_EXE_usability-test-kit"))
        .arg("demo")
        .current_dir(root())
        .output()
        .expect("run the demo binary");
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
    let golden = common::read_lf(&format!("{}/golden/clean/out_report.md", root()));
    assert_eq!(text, golden);
    assert!(text.contains("- SUS mean 75.0 (95% CI 61.4..88.6), n 8. Benchmark 68.0: mean above."));
}
