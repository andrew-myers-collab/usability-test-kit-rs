// Rule, formula and reader tests. Each rule ID has a test where it fires and one where it does not.

mod common;

use common::{sample, write_tmp, SUS_HEAD, TASK_HEAD};
use usability_test_kit::checks::{check_cross, check_outliers, check_sus, check_tasks, Finding};
use usability_test_kit::csvio::{parse_records, read_sus, read_tasks, LoadError};
use usability_test_kit::json::{json_string, to_pretty, Json};
use usability_test_kit::report::{sus_study_line, task_line};
use usability_test_kit::stats::{adjusted_wald, geo_stats, t_crit};
use usability_test_kit::sus::{benchmark_verdict, contribution, score, study};
use usability_test_kit::tasks::{best_worst, summarize, Times, ValidRow};
use usability_test_kit::text::{fmt1, py_float_repr, py_repr_str};

const T1: [(bool, f64); 8] = [
    (true, 60.0),
    (true, 75.0),
    (true, 80.0),
    (true, 90.0),
    (true, 100.0),
    (true, 120.0),
    (true, 150.0),
    (false, 240.0),
];

fn rows(pairs: &[(bool, f64)]) -> Vec<ValidRow> {
    pairs
        .iter()
        .enumerate()
        .map(|(i, (s, t))| ValidRow {
            participant: format!("P{}", i),
            task: "T1".to_string(),
            success: *s,
            time: Some(*t),
        })
        .collect()
}

fn ids(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(|f| f.id.clone()).collect()
}

fn sus_findings(body: &str) -> Vec<String> {
    let path = write_tmp(&format!("{}{}", SUS_HEAD, body));
    let (_, findings) = check_sus(&read_sus(&path).expect("read"));
    ids(&findings)
}

fn task_findings(body: &str) -> Vec<String> {
    let path = write_tmp(&format!("{}{}", TASK_HEAD, body));
    let (_, findings) = check_tasks(&read_tasks(&path).expect("read"));
    ids(&findings)
}

// ---- SUS scoring

#[test]
fn sus_odd_and_even_items() {
    let odd: Vec<i64> = [1, 3, 5, 7, 9].iter().map(|i| contribution(*i, 5)).collect();
    let even: Vec<i64> = [2, 4, 6, 8, 10].iter().map(|i| contribution(*i, 5)).collect();
    assert_eq!(odd, vec![4; 5]);
    assert_eq!(even, vec![0; 5]);
}

#[test]
fn sus_score_limits() {
    assert_eq!(score(&[3; 10]), 50.0);
    assert_eq!(score(&[5, 1, 5, 1, 5, 1, 5, 1, 5, 1]), 100.0);
    assert_eq!(score(&[1, 5, 1, 5, 1, 5, 1, 5, 1, 5]), 0.0);
}

#[test]
fn sus_reference_scores_and_study() {
    let (scored, _) = check_sus(&read_sus(&sample("sus.csv")).expect("read"));
    let scores: Vec<f64> = scored.iter().map(|(_, a)| score(a)).collect();
    assert_eq!(scores, vec![75.0, 100.0, 50.0, 82.5, 67.5, 87.5, 57.5, 80.0]);
    let st = study(&scores);
    let shown: Vec<String> = [st.mean, st.sd, st.low, st.high]
        .iter()
        .map(|v| fmt1(v.expect("value")))
        .collect();
    assert_eq!(shown, vec!["75.0", "16.3", "61.4", "88.6"]);
}

#[test]
fn sus_n1_is_na() {
    let st = study(&[70.0]);
    assert_eq!(st.sd, None);
    assert!(sus_study_line(&st, 68.0).contains("sd n/a  95% CI n/a"));
}

#[test]
fn sus_n0_line() {
    let st = study(&[]);
    assert_eq!(
        sus_study_line(&st, 68.0),
        "SUS  n 0  mean n/a  sd n/a  95% CI n/a  benchmark 68.0"
    );
}

#[test]
fn sus_benchmark_wording() {
    assert_eq!(benchmark_verdict(75.0, 68.0), "mean above");
    assert_eq!(benchmark_verdict(60.0, 68.0), "mean below");
    assert_eq!(benchmark_verdict(68.0, 68.0), "CI includes benchmark");
}

// ---- statistics

#[test]
fn stats_t_table() {
    assert_eq!(t_crit(1), Some(12.706));
    assert_eq!(t_crit(7), Some(2.365));
    assert_eq!(t_crit(30), Some(2.042));
    assert_eq!(t_crit(31), Some(1.960));
    assert_eq!(t_crit(0), None);
}

#[test]
fn stats_wald_7_of_8() {
    let (lo, hi) = adjusted_wald(7, 8).expect("interval");
    assert_eq!((fmt1(100.0 * lo), fmt1(100.0 * hi)), ("50.8".to_string(), "99.9".to_string()));
}

#[test]
fn stats_wald_clipped() {
    assert_eq!(adjusted_wald(0, 5).expect("interval").0, 0.0);
    assert_eq!(adjusted_wald(5, 5).expect("interval").1, 1.0);
    assert_eq!(adjusted_wald(0, 0), None);
}

#[test]
fn stats_geo_single() {
    let g = geo_stats(&[50.0]);
    assert!((g.geo.expect("geo") - 50.0).abs() < 1e-9);
    assert_eq!(g.low, None);
}

// ---- task summaries

#[test]
fn tasks_t1_geo_ci_and_median() {
    let summary = summarize(&rows(&T1), Times::Success);
    let t = &summary[0];
    let shown: Vec<String> = [t.geo, t.geo_low, t.geo_high]
        .iter()
        .map(|v| fmt1(v.expect("value")))
        .collect();
    assert_eq!(shown, vec!["92.6", "69.8", "122.8"]);
    assert_eq!(t.median, Some(90.0));
}

#[test]
fn tasks_times_all_and_small_k() {
    assert_eq!(summarize(&rows(&T1), Times::All)[0].n_time, 8);
    let k1_rows = summarize(&rows(&[(true, 60.0), (false, 100.0)]), Times::Success);
    let k1 = &k1_rows[0];
    assert_eq!((k1.n_time, k1.geo_low), (1, None));
    let mut k0 = rows(&[(true, 1.0), (false, 100.0)]);
    k0[0].time = None;
    let k0_rows = summarize(&k0, Times::Success);
    let t = &k0_rows[0];
    assert_eq!((t.geo, t.geo_low, t.median, t.n_time), (None, None, None, 0));
}

#[test]
fn tasks_rate_is_x_over_n() {
    let summary = summarize(&rows(&T1), Times::Success);
    let t = &summary[0];
    assert_eq!(t.rate, 0.875);
    assert!(task_line(t).contains("87.5%"));
}

#[test]
fn tasks_best_worst_ties_keep_first() {
    let mut all = rows(&[(true, 1.0), (false, 2.0)]);
    let mut more = rows(&[(true, 1.0), (false, 2.0)]);
    for r in more.iter_mut() {
        r.task = "T2".to_string();
    }
    all.append(&mut more);
    let summary = summarize(&all, Times::Success);
    assert_eq!(best_worst(&summary), Some((0, 0)));
    assert_eq!(best_worst(&[]), None);
}

// ---- checks

#[test]
fn sus001_fires_and_not() {
    assert!(sus_findings("A,6,2,4,2,4,2,4,2,4,2\n").contains(&"SUS001".to_string()));
    assert!(sus_findings("A,x,2,4,2,4,2,4,2,4,2\n").contains(&"SUS001".to_string()));
    assert!(!sus_findings("A,5,2,4,2,4,2,4,2,4,2\n").contains(&"SUS001".to_string()));
}

#[test]
fn sus001_message_uses_repr() {
    let path = write_tmp(&format!("{}A,6,2,4,2,4,2,4,2,4,2\n", SUS_HEAD));
    let (_, findings) = check_sus(&read_sus(&path).expect("read"));
    assert_eq!(findings[0].message, "line 2: A q1 = '6' is not an integer 1..5 (sheet left out)");
}

#[test]
fn sus002_fires_and_sheet_left_out() {
    assert!(sus_findings("A,,2,4,2,4,2,4,2,4,2\n").contains(&"SUS002".to_string()));
    let path = write_tmp(&format!("{}A,4,2,4,,4,2,4,2,4,2\nB,4,2,4,2,4,2,4,2,4,2\n", SUS_HEAD));
    let (scored, _) = check_sus(&read_sus(&path).expect("read"));
    let who: Vec<String> = scored.iter().map(|(w, _)| w.clone()).collect();
    assert_eq!(who, vec!["B".to_string()]);
}

#[test]
fn sus003_fires_and_not() {
    let line = "A,4,2,4,2,4,2,4,2,4,2\n";
    assert!(sus_findings(&format!("{}{}", line, line)).contains(&"SUS003".to_string()));
    assert!(!sus_findings(line).contains(&"SUS003".to_string()));
}

#[test]
fn sus010_fires_on_sample_only_for_p03() {
    let (_, findings) = check_sus(&read_sus(&sample("sus.csv")).expect("read"));
    assert_eq!(ids(&findings), vec!["SUS010".to_string()]);
    assert!(findings[0].message.contains("DEMO-P03"));
}

#[test]
fn sus011_fires_below_five() {
    assert!(sus_findings("A,4,2,4,2,4,2,4,2,4,2\n").contains(&"SUS011".to_string()));
    let (_, findings) = check_sus(&read_sus(&sample("sus.csv")).expect("read"));
    assert!(!ids(&findings).contains(&"SUS011".to_string()));
}

#[test]
fn tsk001_fires_and_not() {
    assert_eq!(task_findings("A,T1,Y,5\n"), vec!["TSK001".to_string()]);
    assert_eq!(task_findings("A,T1,,5\n"), vec!["TSK001".to_string()]);
    assert!(task_findings("A,T1,0,5\n").is_empty());
}

#[test]
fn tsk001_blank_message_says_none() {
    let path = write_tmp(&format!("{}A,T1,,5\n", TASK_HEAD));
    let (_, findings) = check_tasks(&read_tasks(&path).expect("read"));
    assert_eq!(findings[0].message, "line 2: A T1 success None is not 0 or 1 (row left out)");
}

#[test]
fn tsk002_fires_and_not() {
    for bad in ["-5", "0", "abc", "nan", "inf"] {
        let found = task_findings(&format!("A,T1,1,{}\n", bad));
        assert_eq!(found, vec!["TSK002".to_string()], "time {}", bad);
    }
    assert!(task_findings("A,T1,1,12.5\nB,T1,1,\n").is_empty());
}

#[test]
fn tsk003_fires_and_not() {
    assert_eq!(task_findings("A,T1,1,5\nA,T1,0,6\n"), vec!["TSK003".to_string()]);
    assert!(task_findings("A,T1,1,5\nA,T2,0,6\n").is_empty());
}

#[test]
fn tsk010_fires_both_ways_sorted() {
    let s = read_sus(&write_tmp(&format!("{}A,4,2,4,2,4,2,4,2,4,2\n", SUS_HEAD))).expect("read");
    let t = read_tasks(&write_tmp(&format!("{}C,T1,1,5\nB,T1,1,5\n", TASK_HEAD))).expect("read");
    let found = check_cross(&s, &t);
    let messages: Vec<String> = found.iter().map(|f| f.message.clone()).collect();
    assert_eq!(
        messages,
        vec![
            "B is in the tasks file but not in the SUS file".to_string(),
            "C is in the tasks file but not in the SUS file".to_string(),
            "A is in the SUS file but not in the tasks file".to_string(),
        ]
    );
    let same = read_tasks(&write_tmp(&format!("{}A,T1,1,5\n", TASK_HEAD))).expect("read");
    assert!(check_cross(&s, &same).is_empty());
}

#[test]
fn tsk011_fires_and_not() {
    let mut pairs = vec![(true, 60.0); 7];
    pairs.push((true, 2000.0));
    let found = check_outliers(&rows(&pairs));
    assert_eq!(ids(&found), vec!["TSK011".to_string()]);
    assert!(check_outliers(&rows(&T1)).is_empty());
}

// ---- reader

#[test]
fn reader_quotes_crlf_and_blank_lines() {
    let recs = parse_records("a,\"b,c\",\"d\"\"e\"\r\n\r\nx,\"multi\nline\",z");
    assert_eq!(recs.len(), 3);
    assert_eq!(recs[0], (1, vec!["a".to_string(), "b,c".to_string(), "d\"e".to_string()]));
    assert_eq!(recs[1], (2, Vec::<String>::new()));
    assert_eq!(recs[2].0, 4);
    assert_eq!(recs[2].1[1], "multi\nline");
}

#[test]
fn reader_bom_blank_and_line_numbers() {
    let path = write_tmp(&format!("\u{feff}{}\nA,4,,4,2,4,2,4,2,4,2\r\n", SUS_HEAD));
    let r = read_sus(&path).expect("read");
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].participant, "A");
    assert_eq!(r[0].line, 3);
    assert_eq!(r[0].answers[1], None);
    assert_eq!(r[0].answers[0], Some("4".to_string()));
}

#[test]
fn reader_raw_time_kept() {
    let path = write_tmp(&format!("{}A,T1,1,abc\n", TASK_HEAD));
    let r = read_tasks(&path).expect("read");
    assert_eq!(r[0].time, Some("abc".to_string()));
}

#[test]
fn reader_missing_column() {
    let path = write_tmp("participant,task,success\nA,T1,1\n");
    match read_tasks(&path) {
        Err(LoadError::Data(msg)) => assert!(msg.ends_with("missing column(s): time_s"), "{}", msg),
        other => panic!("expected a data error, got {:?}", other),
    }
}

// ---- formats

#[test]
fn format_py_float_repr() {
    let cases = [
        (75.0, "75.0"),
        (100.0, "100.0"),
        (0.0, "0.0"),
        (0.5, "0.5"),
        (0.875, "0.875"),
        (16.256866681058632, "16.256866681058632"),
        (30.000000000000004, "30.000000000000004"),
        (0.0001, "0.0001"),
        (0.00001, "1e-05"),
        (1.5e-7, "1.5e-07"),
        (1e16, "1e+16"),
        (123456789012345.6, "123456789012345.6"),
        (-2.5, "-2.5"),
    ];
    for (x, want) in cases {
        assert_eq!(py_float_repr(x), want);
    }
}

#[test]
fn format_one_decimal_rounds_half_even_on_binary_value() {
    assert_eq!(fmt1(0.25), "0.2");
    assert_eq!(fmt1(0.35), "0.3");
    assert_eq!(fmt1(76.25), "76.2");
    assert_eq!(fmt1(2.0 / 3.0), "0.7");
}

#[test]
fn format_repr_and_json_strings() {
    assert_eq!(py_repr_str("6"), "'6'");
    assert_eq!(py_repr_str("it's"), "\"it's\"");
    assert_eq!(json_string("a\"b\u{e9}"), "\"a\\\"b\\u00e9\"");
    let doc = Json::Obj(vec![
        ("a".to_string(), Json::Arr(vec![])),
        ("b".to_string(), Json::Arr(vec![Json::Int(1), Json::Null])),
    ]);
    assert_eq!(to_pretty(&doc), "{\n  \"a\": [],\n  \"b\": [\n    1,\n    null\n  ]\n}");
}
