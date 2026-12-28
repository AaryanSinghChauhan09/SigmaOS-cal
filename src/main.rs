//! cal — thin CLI entry point.
//!
//! The library lives in `src/lib.rs`; this binary only wires argv/stdout.

#![forbid(unsafe_code)]

use sigmaos_cal_lib::{current_year_month, parse_num, render_month, render_year, Options};
use std::process::ExitCode;

const USAGE: &str = "Usage: sigmaos-cal [-jmy] [[MONTH] YEAR]\n\
\n\
Display a calendar\n\
\n\
\t-j\tUse julian dates\n\
\t-m\tWeek starts on Monday\n\
\t-y\tDisplay the entire year\n";

fn main() -> ExitCode {
    let mut opts = Options::default();
    let mut args: Vec<String> = Vec::new();
    for a in std::env::args().skip(1) {
        match a.as_str() {
            "-j" => opts.julian = true,
            "-m" => opts.monday_first = true,
            "-y" => opts.whole_year = true,
            "-h" | "--help" => {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("sigmaos-cal 0.1.0");
                return ExitCode::SUCCESS;
            }
            _ if a.starts_with('-') && a.len() > 1 => {
                eprintln!("cal: invalid option -- '{}'", &a[1..]);
                eprint!("{USAGE}");
                return ExitCode::from(1);
            }
            _ => args.push(a),
        }
    }

    match run(&opts, &args) {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("cal: {e}");
            ExitCode::from(1)
        }
    }
}

/// BusyBox cal argument semantics:
/// - no args            → current month
/// - one number         → whole-year grid for that year
/// - two numbers        → MONTH YEAR single month
/// - `-y`               → whole-year grid (current year if no arg)
fn run(opts: &Options, args: &[String]) -> Result<String, String> {
    let year_only = |y: i64| -> Result<String, String> {
        let mut o = *opts;
        o.whole_year = true;
        Ok(render_year(y, &o))
    };

    match args.len() {
        0 => {
            let (y, m) = current_year_month().map_err(|e| e.to_string())?;
            if opts.whole_year {
                year_only(y)
            } else {
                Ok(render_month(y, m, opts))
            }
        }
        1 => {
            let y = parse_num(&args[0])?;
            year_only(y)
        }
        2 => {
            let m = parse_num(&args[0])?;
            if !(1..=12).contains(&m) {
                return Err(format!("number {m} is not in 1..12 range"));
            }
            let y = parse_num(&args[1])?;
            Ok(render_month(y, m as u32, opts))
        }
        _ => Err("too many arguments".to_string()),
    }
}
