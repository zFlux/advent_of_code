use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::ExitCode;

use aoc2026::days::{self, DAYS, Parts};

const USAGE: &str = "\
usage: cargo run --release -- <day|all> [options]

  <day>              1-12
  all                run every day
  -p, --part <1|2>   run only one part
  -s, --sample       use inputs/dayNN.sample.txt (and dayNN.sample2.txt for part 2, if it exists)";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut target = None;
    let mut parts = Parts::Both;
    let mut sample = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-s" | "--sample" => sample = true,
            "-p" | "--part" => {
                parts = match args.next().as_deref() {
                    Some("1") => Parts::One,
                    Some("2") => Parts::Two,
                    _ => return usage_error(),
                }
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            _ if target.is_none() => target = Some(arg),
            _ => return usage_error(),
        }
    }

    let selected: Vec<u8> = match target.as_deref() {
        Some("all") => (1..=DAYS).collect(),
        Some(day) => match day.parse() {
            Ok(n) if (1..=DAYS).contains(&n) => vec![n],
            _ => return usage_error(),
        },
        None => return usage_error(),
    };

    if cfg!(debug_assertions) {
        eprintln!("note: debug build, so times will be slow. Use `cargo run --release`.\n");
    }

    let mut failed = false;
    for day in selected {
        println!("Day {day:02}{}", if sample { " (sample)" } else { "" });
        // A panic (such as an unfinished `todo!()`) has already printed its message;
        // keep going so `all` still runs the remaining days.
        match catch_unwind(AssertUnwindSafe(|| days::run(day, parts, sample))) {
            Ok(Ok(())) => {}
            Ok(Err(message)) => {
                println!("  {message}");
                failed = true;
            }
            Err(_) => failed = true,
        }
        println!();
    }

    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn usage_error() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}
