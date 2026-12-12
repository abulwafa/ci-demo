use std::process::Command;

const USAGE: &str = "Usage: calc-cli <add|sub|mul|div> <a> <b>\n";

fn assert_cli(args: &[&str], code: i32, stdout: &str, stderr: &str) {
    let output = Command::new(env!("CARGO_BIN_EXE_calc-cli"))
        .args(args)
        .output()
        .expect("failed to run calc-cli");
    assert_eq!(output.status.code(), Some(code));
    assert_eq!(output.stdout, stdout.as_bytes());
    assert_eq!(output.stderr, stderr.as_bytes());
}

#[test]
fn adds() {
    assert_cli(&["add", "2", "3"], 0, "5\n", "");
}

#[test]
fn subtracts() {
    assert_cli(&["sub", "2", "3"], 0, "-1\n", "");
}

#[test]
fn multiplies() {
    assert_cli(&["mul", "-3", "4"], 0, "-12\n", "");
}

#[test]
fn divides() {
    assert_cli(&["div", "7", "2"], 0, "3.5\n", "");
}

#[test]
fn reports_division_by_zero() {
    assert_cli(&["div", "7", "0"], 1, "", "division by zero\n");
}

#[test]
fn rejects_an_unknown_operation() {
    assert_cli(&["pow", "2", "3"], 2, "", USAGE);
}

#[test]
fn rejects_missing_arguments() {
    assert_cli(&["add", "2"], 2, "", USAGE);
}

#[test]
fn rejects_extra_arguments() {
    assert_cli(&["add", "2", "3", "4"], 2, "", USAGE);
}

#[test]
fn rejects_non_numeric_operands() {
    assert_cli(&["add", "two", "3"], 2, "", USAGE);
    assert_cli(&["add", "2", "three"], 2, "", USAGE);
}
