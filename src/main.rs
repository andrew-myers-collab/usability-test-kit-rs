use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let outcome = usability_test_kit::cli::run(&args);
    print!("{}", outcome.stdout);
    eprint!("{}", outcome.stderr);
    // process::exit skips destructors, so flush stdout first.
    let _ = std::io::stdout().flush();
    std::process::exit(outcome.code);
}
