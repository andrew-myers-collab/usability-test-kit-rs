// Helpers shared by the integration tests.
#![allow(dead_code)]

use std::sync::atomic::{AtomicUsize, Ordering};

use usability_test_kit::cli::{run, Outcome};

pub const SUS_HEAD: &str = "participant,q1,q2,q3,q4,q5,q6,q7,q8,q9,q10\n";
pub const TASK_HEAD: &str = "participant,task,success,time_s\n";

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// The project folder.
pub fn root() -> String {
    env!("CARGO_MANIFEST_DIR").to_string()
}

pub fn sample(name: &str) -> String {
    format!("{}/samples/{}", root(), name)
}

/// Write text to a new temp file and return its path.
pub fn write_tmp(text: &str) -> String {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let mut path = std::env::temp_dir();
    path.push(format!("utk-rs-{}-{}.csv", std::process::id(), n));
    std::fs::write(&path, text).expect("write temp file");
    path.to_string_lossy().to_string()
}

/// Run the command line in process.
pub fn run_args(args: &[&str]) -> Outcome {
    let owned: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    run(&owned)
}

/// Read a file as text with LF line ends.
pub fn read_lf(path: &str) -> String {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {}", path, e));
    text.replace("\r\n", "\n")
}

/// Split text into words, numbers and single separator characters.
pub fn tokens(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for c in text.chars() {
        if c.is_whitespace() || ",:\"[]{}()|".contains(c) {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            out.push(c.to_string());
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Compare two texts token by token. Numbers that differ only in the last digits
/// (relative difference 1e-9 or less) count as equal; all other text must match.
pub fn assert_same_numbers(actual: &str, expected: &str, label: &str) {
    let a = tokens(&actual.replace("\r\n", "\n"));
    let e = tokens(&expected.replace("\r\n", "\n"));
    assert_eq!(
        a.len(),
        e.len(),
        "{}: token count differs\n--- actual\n{}\n--- expected\n{}",
        label,
        actual,
        expected
    );
    for (x, y) in a.iter().zip(e.iter()) {
        if x == y {
            continue;
        }
        let close = match (x.parse::<f64>(), y.parse::<f64>()) {
            (Ok(p), Ok(q)) => (p - q).abs() <= 1e-9 * q.abs().max(1.0),
            _ => false,
        };
        assert!(close, "{}: '{}' differs from '{}'\n--- actual\n{}", label, x, y, actual);
    }
}
