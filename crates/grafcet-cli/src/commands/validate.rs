use clap::Args;

use crate::args::{Input, input_value_parser};
use crate::commands::common::{read_graph, validate_graph};

#[derive(Debug, Clone, Args)]
pub struct ValidateArgs {
    /// Fichier d'entrée GDL. Utilisez `-` pour lire depuis stdin.
    #[arg(value_name = "INPUT", value_parser = input_value_parser(), value_hint = clap::ValueHint::FilePath)]
    pub input: Input,
}

pub fn run(command: ValidateArgs) -> Result<(), Box<dyn std::error::Error>> {
    let grafcet = read_graph(&command.input)?;
    validate_graph(&grafcet)?;
    println!("GRAFCET is valid.");
    Ok(())
}
