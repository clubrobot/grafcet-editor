use std::fmt;
use std::fmt::{Display, Formatter};
use std::path::PathBuf;

use clap::builder::TypedValueParser;
use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "grafcet-cli",
    version,
    about = "Outils pour travailler avec le Grafcet description language (GDL)"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Clone, Subcommand)]
pub enum Command {
    /// Inspecte la structure syntaxique d'un graphique GDL.
    #[command(name = "GDL", about = "Inspect or print a GDL graph")]
    Gdl(GdlCommand),
    /// Compile le GDL en code C++.
    Compile(crate::commands::compile::CompileArgs),
    /// Valide la structure d'un graphique GDL.
    Validate(crate::commands::validate::ValidateArgs),
}

#[derive(Debug, Clone, Args)]
pub struct GdlCommand {
    #[command(subcommand)]
    pub command: GdlSubcommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum GdlSubcommand {
    /// Inspecte la structure syntaxique d'un graphique GDL.
    Inspect(crate::commands::inspect::InspectArgs),
    /// Affiche un graphique GDL sous forme textuelle.
    Print(crate::commands::print::PrintArgs),
}

/// Une entrée est soit un chemin soit - (stdin).
#[derive(Debug, Clone)]
pub enum Input {
    /// Stdin, representé par `-`.
    Stdin,
    /// Un chemin vers un fichier.
    Path(PathBuf),
}

impl Display for Input {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Input::Stdin => f.pad("stdin"),
            Input::Path(path) => path.display().fmt(f),
        }
    }
}

pub(crate) fn input_value_parser() -> impl TypedValueParser<Value = Input> {
    clap::builder::OsStringValueParser::new().try_map(|value| {
        if value.is_empty() {
            Err(clap::Error::new(clap::error::ErrorKind::InvalidValue))
        } else if value == "-" {
            Ok(Input::Stdin)
        } else {
            Ok(Input::Path(value.into()))
        }
    })
}
