mod parse;
mod report;

use parse::{load_entries, parse_args};
use report::{format_summary, summarize};
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

pub fn run(args: Vec<String>) -> Result<(), String> {
    let config = parse_args(args)?;
    let entries = load_entries(&config.path)?;
    let summary = summarize(&entries, &config.address);
    print!("{}", format_summary(&summary));
    Ok(())
}
