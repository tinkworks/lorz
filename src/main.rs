//! A `LoRA` and DPO trainer in Rust on Rust-native GPU: train, merge and export adapters for small open language models.

use std::process::ExitCode;

use clap::Parser;

#[derive(Parser)]
#[command(name = "lorz", version, about)]
struct Cli {}

fn main() -> ExitCode {
    let Cli {} = Cli::parse();
    ExitCode::SUCCESS
}
