//! CLI-level tests for sigmaos-cal (AAA).

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_sigmaos-cal")
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(bin()).args(args).output().unwrap()
}

#[test]
fn help_and_version() {
    assert!(run(&["--help"]).status.success());
    assert!(run(&["-V"]).status.success());
}

#[test]
fn single_month_known_layout() {
    // Feb 2024: starts Thursday, 29 days, Sunday-first.
    let out = run(&["2", "2024"]);
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("February 2024"));
    assert!(s.contains("Su Mo Tu We Th Fr Sa"));
    assert!(s.contains("25 26 27 28 29"));
}

#[test]
fn julian_mode() {
    let out = run(&["-j", "12", "2024"]);
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("364 365 366"));
}

#[test]
fn monday_first() {
    let out = run(&["-m", "2", "2024"]);
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("Mo Tu We Th Fr Sa Su"));
}

#[test]
fn year_grid() {
    let out = run(&["-y", "2024"]);
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("January"));
    assert!(s.contains("December"));
    assert_eq!(s.lines().count(), 34);
}

#[test]
fn single_year_arg_is_year_grid() {
    let out = run(&["2024"]);
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("January"));
    assert!(s.contains("December"));
}

#[test]
fn invalid_month_fails() {
    let out = run(&["13", "2024"]);
    assert!(!out.status.success());
    let e = String::from_utf8_lossy(&out.stderr);
    assert!(e.contains("not in 1..12 range"), "got: {e}");
}

#[test]
fn invalid_number_fails() {
    let out = run(&["abc", "2024"]);
    assert!(!out.status.success());
    let e = String::from_utf8_lossy(&out.stderr);
    assert!(e.contains("invalid number"), "got: {e}");
}

#[test]
fn too_many_args_fails() {
    let out = run(&["1", "2", "2024"]);
    assert!(!out.status.success());
}

#[test]
fn unknown_option_fails() {
    let out = run(&["-z"]);
    assert!(!out.status.success());
}
