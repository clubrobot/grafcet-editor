#![doc = include_str!("../README.md")]
mod args;
mod commands;

use std::error::Error;
use std::process;

use args::{Cli, Command, GdlSubcommand};
use clap::Parser;

fn main() {
    if let Err(error) = run(Cli::parse()) {
        eprintln!("error: {error}");
        process::exit(1);
    }
}

fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    match cli.command {
        Command::Gdl(command) => match command.command {
            GdlSubcommand::Inspect(command) => commands::inspect::run(command),
            GdlSubcommand::Print(command) => commands::print::run(command),
        },
        Command::Compile(command) => commands::compile::run(command),
        Command::Validate(command) => commands::validate::run(command),
    }
}
