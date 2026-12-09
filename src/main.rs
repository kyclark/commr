use clap::Parser;
use commr::{run, Args};
use std::process::ExitCode;

// --------------------------------------------------
fn main() -> ExitCode {
    run(Args::parse())
}
