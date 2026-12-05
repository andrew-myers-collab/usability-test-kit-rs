// Golden tests: the port output must equal the output of the original on the same inputs.
// golden/exit_codes.txt lists each output file and the exit code of the original.

mod common;

use common::{assert_same_numbers, read_lf, root, run_args};

fn args_for(sus: &str, tasks: &str, name: &str) -> Vec<String> {
    let list: Vec<&str> = match name {
        "out_report.md" => vec!["report", "--sus", sus, "--tasks", tasks],
        "out_check.txt" => vec!["check", "--sus", sus, "--tasks", tasks],
        "out_score.txt" => vec!["score", "--sus", sus],
        "out_score.csv" => vec!["score", "--sus", sus, "--format", "csv"],
        "out_score.json" => vec!["score", "--sus", sus, "--format", "json"],
        "out_score_b75.txt" => vec!["score", "--sus", sus, "--benchmark", "75"],
        "out_tasks.txt" => vec!["tasks", "--tasks", tasks],
        "out_tasks.csv" => vec!["tasks", "--tasks", tasks, "--format", "csv"],
        "out_tasks.json" => vec!["tasks", "--tasks", tasks, "--format", "json"],
        "out_tasks_all.json" => vec!["tasks", "--tasks", tasks, "--times", "all", "--format", "json"],
        _ => panic!("unknown golden output {}", name),
    };
    list.iter().map(|s| s.to_string()).collect()
}

fn check_case(case: &str) {
    let dir = format!("{}/golden/{}", root(), case);
    let sus = format!("{}/sus.csv", dir);
    let tasks = format!("{}/tasks.csv", dir);
    let codes = read_lf(&format!("{}/golden/exit_codes.txt", root()));
    let mut count = 0;
    for line in codes.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() != 3 || parts[0] != case {
            continue;
        }
        let name = parts[1];
        let code: i32 = parts[2].parse().expect("exit code");
        let args = args_for(&sus, &tasks, name);
        let outcome = usability_test_kit::cli::run(&args);
        let label = format!("{}/{}", case, name);
        assert_eq!(outcome.code, code, "{}: exit code; stderr: {}", label, outcome.stderr);
        let expected = read_lf(&format!("{}/{}", dir, name));
        if name.ends_with(".json") || name.ends_with(".csv") {
            assert_same_numbers(&outcome.stdout, &expected, &label);
        } else {
            assert_eq!(outcome.stdout, expected, "{}: text differs", label);
        }
        count += 1;
    }
    assert!(count >= 8, "{}: only {} golden outputs", case, count);

    // Findings of score and tasks go to stderr.
    let err_score = format!("{}/err_score.txt", dir);
    if std::path::Path::new(&err_score).exists() {
        let outcome = run_args(&["score", "--sus", sus.as_str()]);
        assert_eq!(outcome.stderr, read_lf(&err_score), "{}: score stderr", case);
    }
    let outcome = run_args(&["tasks", "--tasks", tasks.as_str()]);
    assert_eq!(outcome.stderr, read_lf(&format!("{}/err_tasks.txt", dir)), "{}: tasks stderr", case);
}

#[test]
fn golden_clean() {
    check_case("clean");
}

#[test]
fn golden_defects() {
    check_case("defects");
}

#[test]
fn golden_edge() {
    check_case("edge");
}

#[test]
fn golden_empty() {
    check_case("empty");
}
