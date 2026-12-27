use std::fs;
use std::io;

use clap::Args;
use grafcet_codegen::generate_grafcet_code_full;

use crate::args::{Input, input_value_parser};
use crate::commands::common::{read_graph, validate_graph};

#[derive(Debug, Clone, Args)]
pub struct CompileArgs {
    /// Fichier d'entrée GDL. Utilisez `-` pour lire depuis stdin.
    #[arg(value_name = "INPUT", value_parser = input_value_parser(), value_hint = clap::ValueHint::FilePath)]
    pub input: Input,
    /// Fichier de sortie pour le code C++. Si non spécifié, le fichier de sortie par défaut est le fichier d'entrée avec l'extension `.cpp`.
    #[arg(short, long, value_name = "OUTPUT", value_hint = clap::ValueHint::FilePath)]
    pub output: Option<std::path::PathBuf>,
}

pub fn run(command: CompileArgs) -> Result<(), Box<dyn std::error::Error>> {
    let output = match command.output {
        Some(output) => output,
        None => match &command.input {
            Input::Path(path) => path.with_extension("cpp"),
            Input::Stdin => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "cannot infer an output path when reading from stdin; pass --output",
                )
                .into());
            }
        },
    };
    let grafcet = read_graph(&command.input)?;
    validate_graph(&grafcet)?;
    fs::write(&output, generate_grafcet_code_full(&grafcet))?;
    println!("Wrote {}", output.display());
    Ok(())
}
